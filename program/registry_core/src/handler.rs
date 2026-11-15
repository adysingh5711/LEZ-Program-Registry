//! The registry rules as one pure function. The guest decodes the message by sender (`Msg` at the
//! root only, `Internal` from our own program only, ADR-16) and calls `handle`.

use crate::codec::{DecodeError, decode_record, encode_record};
use crate::ctx::{Ctx, Effects};
use crate::events::{Registered, RegistryEvent, Updated};
use crate::limits::{self, LimitError};
use crate::msg::{EntryFields, Internal, Msg};
use crate::patch::{Patch, apply_patch, check_patch};
use crate::records::*;
use crate::seeds::{pda, root_seed, tp_seed};

/// Window length for the first hop (ADR-05): `[now_ms, now_ms + 600_000)`.
pub const WINDOW_MS: u64 = 600_000;

pub enum Input {
    Public(Msg),
    Internal(Internal),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegError {
    /// A public message arrived as a nested call (ADR-16).
    NestedCall,
    /// An internal message came from outside the registry or the wrong actor.
    ForgedInternal,
    Unauthorized,
    /// `Apply` came from an account other than the entry's author.
    NotAuthor,
    /// No entry at the target of an `Update`.
    NotFound,
    /// The slot already holds a deployer entry.
    SlotTaken,
    /// The message reached the wrong account.
    BadTarget,
    BadName,
    FieldTooLong(&'static str),
    FieldEmpty(&'static str),
    /// Stored state does not decode as the expected record.
    BadState(String),
}

impl core::fmt::Display for RegError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for RegError {}

impl From<DecodeError> for RegError {
    fn from(e: DecodeError) -> Self {
        Self::BadState(e.to_string())
    }
}

fn limit_err(e: LimitError) -> RegError {
    match e {
        LimitError::BadName => RegError::BadName,
        LimitError::Empty(w) => RegError::FieldEmpty(w),
        LimitError::TooLong(w) => RegError::FieldTooLong(w),
    }
}

/// Where the entry for `(kind, program, author)` lives.
pub fn entry_addr(
    self_program: &AccountId,
    kind: Kind,
    program: &AccountId,
    author: &AccountId,
) -> AccountId {
    match kind {
        Kind::Deployer => *program,
        Kind::ThirdParty => pda(self_program, &tp_seed(program, author)),
    }
}

pub fn root_addr(self_program: &AccountId) -> AccountId {
    pda(self_program, &root_seed())
}

fn registered(e: &Entry) -> Registered {
    Registered {
        program: e.program,
        author: e.author,
        kind: e.kind,
        seq: e.seq,
    }
}

fn blank_account() -> AccountRecord {
    AccountRecord {
        layout: LAYOUT,
        canonical: None,
        tp_head: None,
        tp_count: 0,
        author_head: None,
        author_count: 0,
    }
}

fn read_account(b: &[u8]) -> Result<AccountRecord, RegError> {
    if b.is_empty() {
        return Ok(blank_account());
    }
    match decode_record(b)? {
        State::Account(a) => Ok(a),
        _ => Err(RegError::BadState("expected an account record".into())),
    }
}

fn read_root(b: &[u8]) -> Result<Root, RegError> {
    if b.is_empty() {
        return Ok(Root {
            layout: LAYOUT,
            head: None,
            count: 0,
        });
    }
    match decode_record(b)? {
        State::Root(r) => Ok(r),
        _ => Err(RegError::BadState("expected the root record".into())),
    }
}

pub fn handle(ctx: &Ctx, input: Input) -> Result<Effects, RegError> {
    match input {
        Input::Public(m) => {
            if ctx.from.is_some() {
                return Err(RegError::NestedCall);
            }
            match m {
                Msg::Register {
                    kind,
                    program,
                    fields,
                    now_ms,
                } => register(ctx, kind, program, fields, now_ms),
                Msg::Update {
                    kind,
                    program,
                    patch,
                    now_ms,
                } => update(ctx, kind, program, patch, now_ms),
            }
        }
        Input::Internal(m) => {
            if ctx.from.is_none() || !ctx.from_own_program {
                return Err(RegError::ForgedInternal);
            }
            match m {
                Internal::Append { entry } => append(ctx, entry),
                Internal::Place { entry } => place(ctx, entry),
                Internal::Store { entry } => store(ctx, entry),
                Internal::Apply { patch, now_ms } => apply(ctx, patch, now_ms),
            }
        }
    }
}

/// Hop 1, at the author actor `(A, REG)`.
fn register(
    ctx: &Ctx,
    kind: Kind,
    program: AccountId,
    f: EntryFields,
    now_ms: u64,
) -> Result<Effects, RegError> {
    if !ctx.is_authorized {
        return Err(RegError::Unauthorized);
    }
    // check_name reports a too-long name as BadName; say what is wrong.
    if f.name.len() > limits::NAME {
        return Err(RegError::FieldTooLong("name"));
    }
    limits::validate_fields(&f).map_err(limit_err)?;

    let author = ctx.receiver;
    let mut acct = read_account(ctx.pre_state)?;
    let entry = Entry {
        layout: LAYOUT,
        kind,
        program,
        image_id: f.image_id,
        author,
        name: f.name,
        version: f.version,
        author_label: f.author_label,
        description: f.description,
        tags: f.tags,
        idl_cid: f.idl_cid,
        idl_sha256: f.idl_sha256,
        source_url: f.source_url,
        source_commit: f.source_commit,
        source_cid: f.source_cid,
        source_sha256: f.source_sha256,
        build: f.build,
        listing_cid: f.listing_cid,
        listing_sha256: f.listing_sha256,
        registered_at_ms: now_ms,
        updated_at_ms: now_ms,
        revision: 0,
        seq: 0, // Root assigns
        prev_global: None,
        prev_by_author: acct.author_head,
        prev_third_party: None,
    };
    acct.author_head = Some(entry_addr(&ctx.self_program, kind, &program, &author));
    acct.author_count += 1;
    Ok(Effects {
        new_state: encode_record(&State::Account(acct)),
        forward: Some((root_addr(&ctx.self_program), Internal::Append { entry })),
        window: Some((now_ms, now_ms.saturating_add(WINDOW_MS))),
        event: None,
    })
}

/// Hop 2, at Root. The sender is the author actor of `entry.author`.
fn append(ctx: &Ctx, mut entry: Entry) -> Result<Effects, RegError> {
    if ctx.receiver != root_addr(&ctx.self_program) {
        return Err(RegError::BadTarget);
    }
    if ctx.from != Some(entry.author) {
        return Err(RegError::ForgedInternal);
    }
    let mut root = read_root(ctx.pre_state)?;
    entry.seq = root.count;
    entry.prev_global = root.head;
    root.head = Some(entry_addr(
        &ctx.self_program,
        entry.kind,
        &entry.program,
        &entry.author,
    ));
    root.count += 1;
    Ok(Effects {
        new_state: encode_record(&State::Root(root)),
        forward: Some((entry.program, Internal::Place { entry })),
        window: None,
        event: None,
    })
}

/// Hop 3, at the slot `(P, REG)`. Sent by Root only.
fn place(ctx: &Ctx, mut entry: Entry) -> Result<Effects, RegError> {
    if ctx.receiver != entry.program {
        return Err(RegError::BadTarget);
    }
    if ctx.from != Some(root_addr(&ctx.self_program)) {
        return Err(RegError::ForgedInternal);
    }
    match entry.kind {
        Kind::Deployer => {
            // Only the holder of P's key (or P's owner program) makes this true.
            if !ctx.is_authorized {
                return Err(RegError::Unauthorized);
            }
            let mut acct = read_account(ctx.pre_state)?;
            if acct.canonical.is_some() {
                return Err(RegError::SlotTaken);
            }
            let event = Some(registered(&entry).to_event());
            acct.canonical = Some(entry);
            Ok(Effects {
                new_state: encode_record(&State::Account(acct)),
                forward: None,
                window: None,
                event,
            })
        }
        Kind::ThirdParty => {
            // No authorisation on P: a third party writes about a program it does not own (A3).
            let mut acct = read_account(ctx.pre_state)?;
            entry.prev_third_party = acct.tp_head;
            let pda_addr = entry_addr(
                &ctx.self_program,
                Kind::ThirdParty,
                &entry.program,
                &entry.author,
            );
            acct.tp_head = Some(pda_addr);
            acct.tp_count += 1;
            Ok(Effects {
                new_state: encode_record(&State::Account(acct)),
                forward: Some((pda_addr, Internal::Store { entry })),
                window: None,
                event: None,
            })
        }
    }
}

/// Hop 4, at the third-party PDA. Sent by the slot `(P, REG)` only.
fn store(ctx: &Ctx, entry: Entry) -> Result<Effects, RegError> {
    if entry.kind != Kind::ThirdParty
        || ctx.receiver != entry_addr(&ctx.self_program, entry.kind, &entry.program, &entry.author)
    {
        return Err(RegError::BadTarget);
    }
    if ctx.from != Some(entry.program) {
        return Err(RegError::ForgedInternal);
    }
    // One entry per (program, author): a used PDA means the author already wrote about P.
    if !ctx.pre_state.is_empty() {
        return Err(RegError::SlotTaken);
    }
    let event = Some(registered(&entry).to_event());
    Ok(Effects {
        new_state: encode_record(&State::ThirdParty(entry)),
        forward: None,
        window: None,
        event,
    })
}

/// Hop 1 of an update, at the author actor `(A, REG)`. Its own state does not change.
fn update(
    ctx: &Ctx,
    kind: Kind,
    program: AccountId,
    patch: Patch,
    now_ms: u64,
) -> Result<Effects, RegError> {
    if !ctx.is_authorized {
        return Err(RegError::Unauthorized);
    }
    check_patch(&patch).map_err(limit_err)?;
    let target = entry_addr(&ctx.self_program, kind, &program, &ctx.receiver);
    Ok(Effects {
        new_state: ctx.pre_state.to_vec(),
        forward: Some((target, Internal::Apply { patch, now_ms })),
        window: Some((now_ms, now_ms.saturating_add(WINDOW_MS))),
        event: None,
    })
}

/// Hop 2 of an update, at the slot or the third-party PDA. Sent by the author actor only.
fn apply(ctx: &Ctx, patch: Patch, now_ms: u64) -> Result<Effects, RegError> {
    let from = ctx.from.ok_or(RegError::ForgedInternal)?;
    let patch_entry = |e: &mut Entry| -> Result<Updated, RegError> {
        if ctx.receiver != entry_addr(&ctx.self_program, e.kind, &e.program, &e.author) {
            return Err(RegError::BadTarget);
        }
        if from != e.author {
            return Err(RegError::NotAuthor);
        }
        apply_patch(e, patch.clone()).map_err(limit_err)?;
        e.revision += 1;
        e.updated_at_ms = now_ms;
        Ok(Updated {
            program: e.program,
            author: e.author,
            kind: e.kind,
            revision: e.revision,
        })
    };
    if ctx.pre_state.is_empty() {
        return Err(RegError::NotFound);
    }
    let (new_state, updated) = match decode_record(ctx.pre_state)? {
        State::Account(mut a) => {
            let u = patch_entry(a.canonical.as_mut().ok_or(RegError::NotFound)?)?;
            (State::Account(a), u)
        }
        State::ThirdParty(mut e) => {
            let u = patch_entry(&mut e)?;
            (State::ThirdParty(e), u)
        }
        State::Root(_) => return Err(RegError::BadTarget),
    };
    Ok(Effects {
        new_state: encode_record(&new_state),
        forward: None,
        window: None,
        event: Some(updated.to_event()),
    })
}
