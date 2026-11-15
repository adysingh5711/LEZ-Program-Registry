//! `register` and `update`: build the transaction, simulate, send, then read the entry back (ADR-17).
//!
//! The wallet library is the only send path. It declares every mentioned actor, picks nonces,
//! simulates, measures the fee, signs, and co-signs the payer. A returned hash proves nothing
//! (spike T5), so `Receipt::effect` says what the chain shows afterwards.

use crate::chain::{Chain, TxHash};
use crate::config::{Config, Id};
use crate::error::{SdkError, tx_reason};
use lee_core::program::PdaSeed;
use registry_core::seeds::{root_seed, tp_seed};
use registry_core::{
    AccountId, Entry, EntryFields, Kind, Msg, Patch, State, decode_record, entry_addr,
};
use sequencer_service_rpc::{SequencerClient, SequencerClientBuilder};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use wallet::{AccountIdentity, AccountMention, DryRunReport, ExecutionFailureKind, WalletCore};

/// How long to look for the entry after a send. Blocks are 2 s locally and about 15 s on a live net.
const POLL: Duration = Duration::from_secs(90);

#[derive(Debug, PartialEq, Eq)]
pub struct RegisterArgs {
    pub kind: Kind,
    pub program: Id,
    pub fields: EntryFields,
}

pub struct UpdateArgs {
    pub kind: Kind,
    pub program: Id,
    pub patch: Patch,
}

/// An actor of the registry program that the transaction declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mention {
    /// `(account, REG)`, account signs.
    Signed(Id),
    /// `(account, REG)`, declared only.
    Unsigned(Id),
    /// PDA of the registry program for this seed (seed grant, no signature).
    Pda([u8; 32]),
}

/// Everything one send needs. Built fresh per attempt because `msg` carries `now_ms`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// First entry is the root call: the author actor.
    pub mentions: Vec<Mention>,
    /// Borsh bytes of `registry_core::Msg`.
    pub msg: Vec<u8>,
    pub payer: Id,
    pub registry: Id,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quote {
    pub cycles: u64,
    pub gas_limit: u64,
    pub fee: u128,
    pub reserve: u128,
    pub wire_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    /// The entry on chain matches what was sent.
    Applied,
    /// The poll ended with no change: the chain dropped or never ran the transaction.
    NotApplied,
    /// The chain could not be read, so nothing is known.
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub tx: TxHash,
    pub effect: Effect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeysAvailable {
    pub author: bool,
    pub program: bool,
}

/// The wallet side of a send. `Wallet` is the real one, tests plug in a fake.
pub trait Submit {
    /// The account that signs, pays and authors.
    fn author(&self) -> Id;
    /// Dry run: sends nothing. A simulated refusal is `Err(Tx)`.
    fn quote(&mut self, plan: &Plan) -> Result<Quote, SdkError>;
    fn send(&mut self, plan: &Plan) -> Result<TxHash, SdkError>;
}

/// Actors a transaction declares. Deployer register: author, Root, program (P signs). Third party
/// register: also the entry PDA, P is only declared. Update: author and the entry actor.
pub fn mentions(kind: Kind, register: bool, author: Id, program: Id) -> Vec<Mention> {
    use Mention::*;
    match (register, kind) {
        (true, Kind::Deployer) => vec![Signed(author), Pda(root_seed()), Signed(program)],
        (true, Kind::ThirdParty) => {
            vec![
                Signed(author),
                Pda(root_seed()),
                Unsigned(program),
                Pda(tp_seed(&AccountId(program), &AccountId(author))),
            ]
        }
        (false, Kind::Deployer) => vec![Signed(author), Unsigned(program)],
        (false, Kind::ThirdParty) => vec![
            Signed(author),
            Pda(tp_seed(&AccountId(program), &AccountId(author))),
        ],
    }
}

fn plan(cfg: &Config, kind: Kind, register: bool, author: Id, program: Id, msg: &Msg) -> Plan {
    Plan {
        mentions: mentions(kind, register, author, program),
        msg: borsh::to_vec(msg).expect("Borsh to a Vec cannot fail"),
        payer: author,
        registry: cfg.registry_id,
    }
}

fn register_msg(args: &RegisterArgs, now_ms: u64) -> Msg {
    Msg::Register {
        kind: args.kind,
        program: AccountId(args.program),
        fields: args.fields.clone(),
        now_ms,
    }
}

fn update_msg(args: &UpdateArgs, now_ms: u64) -> Msg {
    Msg::Update {
        kind: args.kind,
        program: AccountId(args.program),
        patch: args.patch.clone(),
        now_ms,
    }
}

fn clock() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// Sends nothing. Returns the wallet's dry-run numbers.
pub fn quote(cfg: &Config, sub: &mut impl Submit, args: &RegisterArgs) -> Result<Quote, SdkError> {
    let p = plan(
        cfg,
        args.kind,
        true,
        sub.author(),
        args.program,
        &register_msg(args, clock()),
    );
    sub.quote(&p)
}

/// Same as `quote` for an update. Sends nothing.
pub fn quote_update(
    cfg: &Config,
    sub: &mut impl Submit,
    args: &UpdateArgs,
) -> Result<Quote, SdkError> {
    let p = plan(
        cfg,
        args.kind,
        false,
        sub.author(),
        args.program,
        &update_msg(args, clock()),
    );
    sub.quote(&p)
}

pub fn register(
    chain: &impl Chain,
    cfg: &Config,
    sub: &mut impl Submit,
    args: &RegisterArgs,
) -> Result<Receipt, SdkError> {
    register_with(chain, cfg, sub, args, POLL, clock)
}

pub fn update(
    chain: &impl Chain,
    cfg: &Config,
    sub: &mut impl Submit,
    args: &UpdateArgs,
) -> Result<Receipt, SdkError> {
    update_with(chain, cfg, sub, args, POLL, clock)
}

fn register_with(
    chain: &impl Chain,
    cfg: &Config,
    sub: &mut impl Submit,
    args: &RegisterArgs,
    poll: Duration,
    mut now: impl FnMut() -> u64,
) -> Result<Receipt, SdkError> {
    let a = sub.author();
    send_twice(
        chain,
        cfg,
        sub,
        args.kind,
        args.program,
        poll,
        |now_ms| {
            (
                plan(
                    cfg,
                    args.kind,
                    true,
                    a,
                    args.program,
                    &register_msg(args, now_ms),
                ),
                now_ms,
            )
        },
        |e, now_ms| e.registered_at_ms == now_ms && e.author.0 == a,
        &mut now,
    )
}

fn update_with(
    chain: &impl Chain,
    cfg: &Config,
    sub: &mut impl Submit,
    args: &UpdateArgs,
    poll: Duration,
    mut now: impl FnMut() -> u64,
) -> Result<Receipt, SdkError> {
    let a = sub.author();
    let base = find_entry(chain, cfg, args.kind, args.program, a)?
        .ok_or_else(|| SdkError::Tx(tx_reason("NotFound").into()))?
        .revision;
    send_twice(
        chain,
        cfg,
        sub,
        args.kind,
        args.program,
        poll,
        |now_ms| {
            (
                plan(
                    cfg,
                    args.kind,
                    false,
                    a,
                    args.program,
                    &update_msg(args, now_ms),
                ),
                now_ms,
            )
        },
        |e, _| e.revision == base + 1,
        &mut now,
    )
}

/// Send, poll for the effect, and on `NotApplied` try once more with a fresh `now_ms`.
#[allow(clippy::too_many_arguments)]
fn send_twice(
    chain: &impl Chain,
    cfg: &Config,
    sub: &mut impl Submit,
    kind: Kind,
    program: Id,
    poll: Duration,
    build: impl Fn(u64) -> (Plan, u64),
    applied: impl Fn(&Entry, u64) -> bool,
    now: &mut impl FnMut() -> u64,
) -> Result<Receipt, SdkError> {
    let a = sub.author();
    let mut last = Receipt {
        tx: [0; 32],
        effect: Effect::NotApplied,
    };
    for _ in 0..2 {
        let (p, now_ms) = build(now());
        last = Receipt {
            tx: sub.send(&p)?,
            effect: Effect::NotApplied,
        };
        last.effect = confirm(chain, cfg, kind, program, a, poll, |e| applied(e, now_ms));
        if last.effect != Effect::NotApplied {
            break;
        }
    }
    Ok(last)
}

fn confirm(
    chain: &impl Chain,
    cfg: &Config,
    kind: Kind,
    program: Id,
    author: Id,
    poll: Duration,
    applied: impl Fn(&Entry) -> bool,
) -> Effect {
    let end = Instant::now() + poll;
    loop {
        match find_entry(chain, cfg, kind, program, author) {
            Err(_) => return Effect::Unknown,
            Ok(Some(e)) if applied(&e) => return Effect::Applied,
            Ok(_) => {}
        }
        if Instant::now() >= end {
            return Effect::NotApplied;
        }
        // ponytail: fixed 500 ms poll, same as Chain::wait.
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// The entry for `(kind, program, author)`, `None` when there is none yet.
pub fn find_entry(
    chain: &impl Chain,
    cfg: &Config,
    kind: Kind,
    program: Id,
    author: Id,
) -> Result<Option<Entry>, SdkError> {
    let reg = AccountId(cfg.registry_id);
    let addr = entry_addr(&reg, kind, &AccountId(program), &AccountId(author));
    let Some(b) = chain.get_actor_state(addr.0, cfg.registry_id)? else {
        return Ok(None);
    };
    Ok(match decode_record(&b)? {
        State::Account(a) => a.canonical,
        State::ThirdParty(e) => Some(e),
        State::Root(_) => return Err(SdkError::Decode("entry address holds the root".into())),
    })
}

/// Which of the two keys the wallet holds. Deployer register needs both (R9).
pub fn keys_available(wallet: &Wallet, author: Id, program: Id) -> KeysAvailable {
    let has = |id: Id| {
        wallet
            .core
            .get_account_public_signing_key(lee_core::account::AccountId::new(id))
            .is_some()
    };
    KeysAvailable {
        author: has(author),
        program: has(program),
    }
}

/// The LEZ wallet in `LEE_WALLET_HOME_DIR`, bound to the account that authors and pays.
pub struct Wallet {
    core: WalletCore<SequencerClient>,
    rt: tokio::runtime::Runtime,
    author: Id,
    force: bool,
}

impl Wallet {
    pub fn open(cfg: &Config, author: Id) -> Result<Self, SdkError> {
        // The wallet falls back to the user's home when this is unset: refuse instead.
        if std::env::var_os(wallet::HOME_DIR_ENV_VAR).is_none() {
            return Err(SdkError::Config(format!(
                "set {} to the wallet folder",
                wallet::HOME_DIR_ENV_VAR
            )));
        }
        let client = SequencerClientBuilder::default()
            .build(&cfg.sequencer_url)
            .map_err(|e| SdkError::Rpc(format!("{}: {e}", cfg.sequencer_url)))?;
        let core = WalletCore::from_env_with_client(client)
            .map_err(|e| SdkError::Config(format!("wallet: {e:#}")))?;
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| SdkError::Config(e.to_string()))?;
        Ok(Self {
            core,
            rt,
            author,
            force: false,
        })
    }

    /// TEST ONLY (hidden `--force-send`): declare accounts whose key the wallet lacks without signing
    /// them, and send even when the simulation reverts (the wallet's `allow_revert`, it still prices
    /// and sends the transaction). The chain then runs the refusal itself, which costs the sender a fee.
    pub fn force_send(&mut self) {
        self.force = true;
    }

    /// A fresh public account whose key the wallet now holds (for tests and first-time setup).
    pub fn new_account(&mut self) -> Result<Id, SdkError> {
        let id = self.core.create_new_account_public(None).0;
        self.core
            .store_persistent_data()
            .map_err(|e| SdkError::Config(format!("wallet: {e:#}")))?;
        Ok(*id.value())
    }

    fn call(
        &mut self,
        plan: &Plan,
        dry: bool,
    ) -> Result<sequencer_service_protocol::HashType, ExecutionFailureKind> {
        let reg = lee_core::account::AccountId::new(plan.registry);
        let force = self.force;
        let accounts: Vec<AccountMention> = plan
            .mentions
            .iter()
            .map(|m| match m {
                Mention::Signed(i) if force && *i != plan.payer => {
                    mention(&Mention::Unsigned(*i), reg)
                }
                _ => mention(m, reg),
            })
            .collect();
        let payer = lee_core::account::AccountId::new(plan.payer);
        let _quiet = QuietStderr::new();
        self.core.set_dry_run(dry);
        self.core.set_allow_revert(force);
        let r = self.rt.block_on(self.core.send_pub_tx_paid_by(
            accounts,
            0,
            plan.msg.clone(),
            Some(payer),
        ));
        self.core.set_dry_run(false);
        r
    }
}

/// The registry refuses by panicking in the guest, and the simulator prints that panic to the process
/// stderr. The refusal comes back typed (`SdkError::Tx`), so keep the raw panic text off the terminal
/// while a send or simulation runs. ponytail: fd 2 is process-wide, so other stderr writes during the
/// call are lost too (wallet log lines); capture and filter only if those are ever needed.
struct QuietStderr(Option<std::os::fd::OwnedFd>);

impl QuietStderr {
    fn new() -> Self {
        use std::os::fd::{AsFd, AsRawFd};
        let saved = std::io::stderr().as_fd().try_clone_to_owned().ok();
        if let (Some(_), Ok(null)) = (
            &saved,
            std::fs::OpenOptions::new().write(true).open("/dev/null"),
        ) {
            // SAFETY: both descriptors are open; fd 2 is restored in Drop.
            unsafe { libc::dup2(null.as_raw_fd(), 2) };
        }
        Self(saved)
    }
}

impl Drop for QuietStderr {
    fn drop(&mut self) {
        use std::os::fd::AsRawFd;
        if let Some(fd) = &self.0 {
            // SAFETY: `fd` is the saved copy of the original stderr.
            unsafe { libc::dup2(fd.as_raw_fd(), 2) };
        }
    }
}

fn mention(m: &Mention, reg: lee_core::account::AccountId) -> AccountMention {
    use lee_core::account::AccountId as Id32;
    match m {
        Mention::Signed(i) => AccountIdentity::Public(Id32::new(*i)),
        Mention::Unsigned(i) => AccountIdentity::PublicNoSign(Id32::new(*i)),
        Mention::Pda(seed) => AccountIdentity::PublicPda {
            program: reg,
            seed: PdaSeed::new(*seed),
        },
    }
    .select_program_actor_state(reg)
}

fn failure(e: ExecutionFailureKind) -> SdkError {
    match e {
        // Simulated refusal: nothing was sent and no fee is due.
        ExecutionFailureKind::SimulatedRevert(t) => SdkError::Tx(tx_reason(&t).into()),
        ExecutionFailureKind::KeyNotFoundError => SdkError::Config(
            "the wallet does not hold a key this transaction needs (see keys_available)".into(),
        ),
        e => SdkError::Rpc(e.to_string()),
    }
}

impl Submit for Wallet {
    fn author(&self) -> Id {
        self.author
    }

    fn quote(&mut self, plan: &Plan) -> Result<Quote, SdkError> {
        match self.call(plan, true) {
            Err(ExecutionFailureKind::DryRun(r)) => match *r {
                DryRunReport::Public {
                    fee,
                    cycles,
                    wire_bytes,
                    fee_at_head,
                    reserve_at_head,
                    revert_reason,
                    ..
                } => {
                    if let Some(t) = revert_reason {
                        return Err(SdkError::Tx(tx_reason(&t).into()));
                    }
                    Ok(Quote {
                        cycles,
                        gas_limit: fee.gas_limit,
                        fee: fee_at_head,
                        reserve: reserve_at_head,
                        wire_bytes,
                    })
                }
                DryRunReport::Private { .. } => {
                    Err(SdkError::Rpc("wallet returned a private dry run".into()))
                }
            },
            Err(e) => Err(failure(e)),
            Ok(_) => Err(SdkError::Rpc("dry run sent a transaction".into())),
        }
    }

    fn send(&mut self, plan: &Plan) -> Result<TxHash, SdkError> {
        self.call(plan, false).map(|h| h.0).map_err(failure)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::MemChain;
    use registry_core::{AccountRecord, BuildConfig, LAYOUT, encode_record};
    use std::cell::{Cell, RefCell};

    const A: Id = [1; 32];
    const P: Id = [2; 32];
    const REG: Id = [9; 32];

    fn cfg() -> Config {
        Config {
            registry_id: REG,
            ..Config::default()
        }
    }

    fn build() -> BuildConfig {
        BuildConfig {
            builder: "b".into(),
            manifest_path: "m".into(),
            bin: "x".into(),
            features: String::new(),
            locked: true,
        }
    }

    fn fields() -> EntryFields {
        EntryFields {
            name: "demo".into(),
            version: "1.0.0".into(),
            author_label: "me".into(),
            description: "d".into(),
            tags: vec![],
            idl_cid: "cid".into(),
            idl_sha256: [3; 32],
            listing_cid: String::new(),
            listing_sha256: [0; 32],
            image_id: [4; 32],
            source_url: String::new(),
            source_commit: String::new(),
            source_cid: None,
            source_sha256: None,
            build: build(),
        }
    }

    #[test]
    fn write_declared_actors_per_kind() {
        use Mention::*;
        let tp = tp_seed(&AccountId(P), &AccountId(A));
        assert_eq!(
            mentions(Kind::Deployer, true, A, P),
            vec![Signed(A), Pda(root_seed()), Signed(P)]
        );
        assert_eq!(
            mentions(Kind::ThirdParty, true, A, P),
            vec![Signed(A), Pda(root_seed()), Unsigned(P), Pda(tp)]
        );
        assert_eq!(
            mentions(Kind::Deployer, false, A, P),
            vec![Signed(A), Unsigned(P)]
        );
        assert_eq!(
            mentions(Kind::ThirdParty, false, A, P),
            vec![Signed(A), Pda(tp)]
        );
    }

    /// Fake wallet: records plans; `lands` says whether the Nth send changes the chain.
    struct Fake<'a> {
        chain: &'a MemChain,
        lands: Vec<bool>,
        sent: RefCell<Vec<Plan>>,
        refuse: Option<&'static str>,
    }

    impl Submit for Fake<'_> {
        fn author(&self) -> Id {
            A
        }
        fn quote(&mut self, _: &Plan) -> Result<Quote, SdkError> {
            Ok(Quote {
                cycles: 1,
                gas_limit: 2,
                fee: 3,
                reserve: 4,
                wire_bytes: 5,
            })
        }
        fn send(&mut self, p: &Plan) -> Result<TxHash, SdkError> {
            if let Some(r) = self.refuse {
                return Err(SdkError::Tx(r.into()));
            }
            let n = self.sent.borrow().len();
            self.sent.borrow_mut().push(p.clone());
            if self.lands[n] {
                let m: Msg = borsh::from_slice(&p.msg).unwrap();
                let (now_ms, program, kind) = match &m {
                    Msg::Register {
                        now_ms,
                        program,
                        kind,
                        ..
                    }
                    | Msg::Update {
                        now_ms,
                        program,
                        kind,
                        ..
                    } => (*now_ms, program.0, *kind),
                };
                // The tests plant revision 0 first, so an update lands as revision 1.
                plant(
                    self.chain,
                    kind,
                    program,
                    now_ms,
                    u32::from(matches!(m, Msg::Update { .. })),
                );
            }
            Ok([n as u8; 32])
        }
    }

    fn entry(kind: Kind, program: Id, now_ms: u64, revision: u32) -> Entry {
        Entry {
            layout: LAYOUT,
            kind,
            program: AccountId(program),
            image_id: [4; 32],
            author: AccountId(A),
            name: "demo".into(),
            version: "1.0.0".into(),
            author_label: "me".into(),
            description: "d".into(),
            tags: vec![],
            idl_cid: "cid".into(),
            idl_sha256: [3; 32],
            listing_cid: String::new(),
            listing_sha256: [0; 32],
            source_url: String::new(),
            source_commit: String::new(),
            source_cid: None,
            source_sha256: None,
            build: build(),
            registered_at_ms: now_ms,
            updated_at_ms: now_ms,
            revision,
            seq: 0,
            prev_global: None,
            prev_by_author: None,
            prev_third_party: None,
        }
    }

    fn plant(c: &MemChain, kind: Kind, program: Id, now_ms: u64, revision: u32) {
        let e = entry(kind, program, now_ms, revision);
        let addr = entry_addr(&AccountId(REG), kind, &AccountId(program), &AccountId(A));
        let rec = match kind {
            Kind::Deployer => State::Account(AccountRecord {
                layout: LAYOUT,
                canonical: Some(e),
                tp_head: None,
                tp_count: 0,
                author_head: None,
                author_count: 0,
            }),
            Kind::ThirdParty => State::ThirdParty(e),
        };
        c.set_state(addr.0, REG, encode_record(&rec));
    }

    fn fake(chain: &MemChain, lands: Vec<bool>) -> Fake<'_> {
        Fake {
            chain,
            lands,
            sent: RefCell::new(vec![]),
            refuse: None,
        }
    }

    fn reg_args(kind: Kind) -> RegisterArgs {
        RegisterArgs {
            kind,
            program: P,
            fields: fields(),
        }
    }

    fn ticking() -> impl FnMut() -> u64 {
        let t = Cell::new(1000);
        move || {
            t.set(t.get() + 1);
            t.get()
        }
    }

    #[test]
    fn write_register_applied_for_both_kinds() {
        for kind in [Kind::Deployer, Kind::ThirdParty] {
            let c = MemChain::default();
            let mut f = fake(&c, vec![true]);
            let r = register_with(
                &c,
                &cfg(),
                &mut f,
                &reg_args(kind),
                Duration::ZERO,
                ticking(),
            )
            .unwrap();
            assert_eq!(r.effect, Effect::Applied);
            assert_eq!(f.sent.borrow().len(), 1);
            assert_eq!(f.sent.borrow()[0].payer, A);
        }
    }

    #[test]
    fn write_not_applied_retries_once_with_fresh_now_ms() {
        let c = MemChain::default();
        let mut f = fake(&c, vec![false, true]);
        let r = register_with(
            &c,
            &cfg(),
            &mut f,
            &reg_args(Kind::Deployer),
            Duration::ZERO,
            ticking(),
        )
        .unwrap();
        assert_eq!(r.effect, Effect::Applied);
        let ms: Vec<u64> = f
            .sent
            .borrow()
            .iter()
            .map(|p| match borsh::from_slice::<Msg>(&p.msg).unwrap() {
                Msg::Register { now_ms, .. } => now_ms,
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(ms.len(), 2);
        assert_ne!(ms[0], ms[1]);

        let c = MemChain::default();
        let mut f = fake(&c, vec![false, false]);
        let r = register_with(
            &c,
            &cfg(),
            &mut f,
            &reg_args(Kind::Deployer),
            Duration::ZERO,
            ticking(),
        )
        .unwrap();
        assert_eq!(r.effect, Effect::NotApplied);
        assert_eq!(f.sent.borrow().len(), 2, "one retry only");
    }

    #[test]
    fn write_refusal_is_an_error_and_unreadable_chain_is_unknown() {
        let c = MemChain::default();
        let mut f = fake(&c, vec![]);
        f.refuse = Some("SlotTaken");
        assert_eq!(
            register_with(
                &c,
                &cfg(),
                &mut f,
                &reg_args(Kind::Deployer),
                Duration::ZERO,
                ticking()
            ),
            Err(SdkError::Tx("SlotTaken".into()))
        );
        // garbage state at the entry address: cannot decode, so effect is Unknown
        let c = MemChain::default();
        c.set_state(P, REG, vec![0xFF; 4]);
        let mut f = fake(&c, vec![false]);
        let r = register_with(
            &c,
            &cfg(),
            &mut f,
            &reg_args(Kind::Deployer),
            Duration::ZERO,
            ticking(),
        )
        .unwrap();
        assert_eq!(r.effect, Effect::Unknown);
    }

    #[test]
    fn write_update_applied_when_revision_moves_by_one() {
        let c = MemChain::default();
        plant(&c, Kind::Deployer, P, 5, 0);
        let mut f = fake(&c, vec![true]);
        let args = UpdateArgs {
            kind: Kind::Deployer,
            program: P,
            patch: Patch::default(),
        };
        let r = update_with(&c, &cfg(), &mut f, &args, Duration::ZERO, ticking()).unwrap();
        assert_eq!(r.effect, Effect::Applied);
        assert_eq!(
            f.sent.borrow()[0].mentions,
            vec![Mention::Signed(A), Mention::Unsigned(P)]
        );
    }

    #[test]
    fn write_update_without_entry_is_not_sent() {
        let c = MemChain::default();
        let mut f = fake(&c, vec![true]);
        let args = UpdateArgs {
            kind: Kind::ThirdParty,
            program: P,
            patch: Patch::default(),
        };
        assert!(matches!(
            update_with(&c, &cfg(), &mut f, &args, Duration::ZERO, ticking()),
            Err(SdkError::Tx(_))
        ));
        assert!(f.sent.borrow().is_empty());
    }

    #[test]
    fn write_listing_pair_reaches_the_message_for_set_and_clear() {
        let c = MemChain::default();
        let mut f = fake(&c, vec![true]);
        let mut args = reg_args(Kind::Deployer);
        args.fields.listing_cid = "lcid".into();
        args.fields.listing_sha256 = [6; 32];
        register_with(&c, &cfg(), &mut f, &args, Duration::ZERO, ticking()).unwrap();
        let Msg::Register { fields, .. } = borsh::from_slice(&f.sent.borrow()[0].msg).unwrap()
        else {
            panic!()
        };
        assert_eq!(
            (fields.listing_cid.as_str(), fields.listing_sha256),
            ("lcid", [6; 32])
        );
        // An update that clears: the pair is in the patch, the rest is not.
        let mut f = fake(&c, vec![true]);
        let mut patch = Patch::default();
        crate::ListingChange::Clear.on_patch(&mut patch);
        let upd = UpdateArgs {
            kind: Kind::Deployer,
            program: P,
            patch,
        };
        update_with(&c, &cfg(), &mut f, &upd, Duration::ZERO, ticking()).unwrap();
        let Msg::Update { patch, .. } = borsh::from_slice(&f.sent.borrow()[0].msg).unwrap() else {
            panic!()
        };
        assert_eq!(
            (patch.listing_cid.as_deref(), patch.version),
            (Some(""), None)
        );
    }
}
