//! Runs artifacts/registry.bin through the real LEZ executor (`WholeExecution`) and meters every hop
//! with the risc0 executor, the way LEZ `tools/cycle_bench` does. Prints docs/cycles.md to stdout.
//! Regenerate: `cargo run -p registry_bench --release > docs/cycles.md`

use std::collections::HashMap;

use anyhow::{Result, anyhow};
use lee::{AccountId as Id, program::Program};
use lee_core::{
    RootCall,
    account::{Actor, ActorState},
    execution_state::{ExecutionEnvironment, PublicExecutionContext, TransactionEntry, TransitionView, WholeExecution},
    from_frame,
    program::{ReceiveInput, Transition},
};
use registry_core::{
    AccountId as RId, BuildConfig, EntryFields, Kind, Msg, Patch,
    handler::{entry_addr, root_addr},
};
use risc0_zkvm::{ExecutorEnv, default_executor};

// Base fee floor (T7: fee = cycles * 8 + wire_bytes * 8 at the floor) and the wire envelope seen in T7.
const BASE_FEE: u64 = 8;
const ENVELOPE: u64 = 1_200; // ponytail: T7 envelope (2 signatures); a one-signature tx is a little smaller

struct Meter<'a> {
    program: &'a Program,
    states: HashMap<Actor, ActorState>,
    rows: Vec<(Id, u64, u32)>, // account, user_cycles, max segment po2
}

impl ExecutionEnvironment for Meter<'_> {
    type Error = anyhow::Error;
    fn handle_message(&mut self, input: &ReceiveInput, _: &TransitionView<'_>) -> Result<Transition> {
        let mut b = ExecutorEnv::builder();
        Program::write_receive_input(input, &mut b)?;
        let info = default_executor().execute(b.build()?, self.program.elf())?;
        let po2 = info.segments.iter().map(|s| s.po2).max().unwrap_or(0);
        self.rows.push((input.receiver.account_id, info.cycles(), po2));
        let payload = from_frame(&info.journal.bytes).ok_or_else(|| anyhow!("bad journal frame"))?;
        Ok(borsh::from_slice(payload)?)
    }
    fn public_actor_state(&mut self, a: Actor) -> Result<ActorState> {
        Ok(self.states.get(&a).cloned().unwrap_or_default())
    }
    fn admits(&mut self, _: Id) -> Result<bool> {
        Ok(true)
    }
}

struct Bench {
    program: Program,
    spk: Id,
    states: HashMap<Actor, ActorState>,
    out: String,
}

fn rid(a: Id) -> RId {
    RId(*a.value())
}
fn lid(a: RId) -> Id {
    Id::new(a.0)
}

fn fields(name: &str, full: bool) -> EntryFields {
    let s = |n: usize| "x".repeat(n);
    if full {
        EntryFields {
            name: s(64), version: s(32), author_label: s(64), description: s(512),
            tags: vec![s(24); 8], idl_cid: s(128), idl_sha256: [4; 32], image_id: [2; 32],
            source_url: s(200), source_commit: s(64), source_cid: Some(s(128)), source_sha256: Some([5; 32]),
            build: BuildConfig { builder: s(96), manifest_path: s(128), bin: s(64), features: s(128), locked: true },
        }
    } else {
        EntryFields {
            name: name.into(), version: "0.1.0".into(), author_label: "Ada".into(),
            description: "A counter program for the demo.".into(), tags: vec!["demo".into(), "counter".into()],
            idl_cid: "zDvZRwzm3eJ2Rr3kXq5c8Fh1".into(), idl_sha256: [4; 32], image_id: [2; 32],
            source_url: "https://example.org/ada/counter".into(), source_commit: "ab".repeat(20),
            source_cid: None, source_sha256: None,
            build: BuildConfig { builder: "r0.1.91.1".into(), manifest_path: "guest/Cargo.toml".into(), bin: "counter".into(), features: String::new(), locked: true },
        }
    }
}

impl Bench {
    /// One transaction: `signer` is the author actor, `extra_auth` are further signers (P for a deployer entry).
    fn tx(&mut self, op: &str, msg: &Msg, signer: RId, extra_auth: &[RId], actors: &[RId], hop_names: &[&str]) -> Result<()> {
        let spk = self.spk;
        let acts: Vec<Actor> = actors.iter().map(|a| Actor::new(lid(*a), spk)).collect();
        let mut auth = vec![lid(signer)];
        auth.extend(extra_auth.iter().map(|a| lid(*a)));
        let ctx = PublicExecutionContext::new(acts.clone(), auth);
        let bytes = borsh::to_vec(msg)?;
        let mut m = Meter { program: &self.program, states: self.states.clone(), rows: vec![] };
        let root = RootCall { to: Actor::new(lid(signer), spk), message: bytes.clone() };
        let outcome = WholeExecution::new(ctx, TransactionEntry::Sync(root), Vec::new(), None, &[])?.execute(&mut m)?;
        // keep post-states for the next transaction (update needs the entry the register wrote)
        for (acc, data) in outcome.public.accounts {
            if let Some(s) = data.actor_states.get(&spk) {
                self.states.insert(Actor::new(acc, spk), s.clone());
            }
        }
        anyhow::ensure!(m.rows.len() == hop_names.len(), "{op}: {} hops, expected {}", m.rows.len(), hop_names.len());
        let total: u64 = m.rows.iter().map(|r| r.1).sum();
        let wire = bytes.len() as u64 + ENVELOPE;
        for (i, (_, c, po2)) in m.rows.iter().enumerate() {
            self.out += &format!("| {op} | {} {} | {c} | 2^{} | 2^{po2} |  |\n", i + 1, hop_names[i], c.next_power_of_two().ilog2());
        }
        self.out += &format!("| {op} | **total** | **{total}** | 2^{} |  | {} |\n", total.next_power_of_two().ilog2(), total * BASE_FEE + wire * BASE_FEE);
        Ok(())
    }
}

fn main() -> Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let program = Program::new(std::fs::read(root.join("artifacts/registry.bin"))?.into())?;
    let image_id = std::fs::read_to_string(root.join("artifacts/image_id.txt"))?;
    let pins = std::fs::read_to_string(root.join("pins.env"))?;
    let tag = pins.lines().find_map(|l| l.strip_prefix("LEZ_TAG=")).unwrap_or("?");
    let spk = Id::from_builtin_program(program.id());
    let mut b = Bench { program, spk, states: HashMap::new(), out: String::new() };

    let (a, p, c) = (RId([1; 32]), RId([2; 32]), RId([3; 32]));
    let spk_r = rid(spk);
    let root_pda = root_addr(&spk_r);
    let tp = entry_addr(&spk_r, Kind::ThirdParty, &p, &c);

    let reg = |kind, program, name: &str, full| Msg::Register { kind, program, fields: fields(name, full), now_ms: 1_000 };
    let upd = |kind, program| Msg::Update { kind, program, patch: Patch { version: Some("0.2.0".into()), description: Some("Updated.".into()), ..Patch::default() }, now_ms: 2_000 };
    let author = "author actor (A, REG)";
    let rootn = "Root PDA";
    let slot = "slot (P, REG)";
    let tpn = "third-party PDA";

    b.tx("register deployer", &reg(Kind::Deployer, p, "counter", false), a, &[p], &[a, root_pda, p], &[author, rootn, slot])?;
    b.tx("update deployer", &upd(Kind::Deployer, p), a, &[], &[a, p], &[author, slot])?;
    b.tx("register third party", &reg(Kind::ThirdParty, p, "counter", false), c, &[], &[c, root_pda, p, tp], &[author, rootn, slot, tpn])?;
    b.tx("update third party", &upd(Kind::ThirdParty, p), c, &[], &[c, tp], &[author, tpn])?;
    // every field at its limit: the most a register or update can cost
    let (a2, p2, c2) = (RId([6; 32]), RId([7; 32]), RId([8; 32]));
    let tp2 = entry_addr(&spk_r, Kind::ThirdParty, &p2, &c2);
    b.tx("register deployer, max fields", &reg(Kind::Deployer, p2, "", true), a2, &[p2], &[a2, root_pda, p2], &[author, rootn, slot])?;
    b.tx("register third party, max fields", &reg(Kind::ThirdParty, p2, "", true), c2, &[], &[c2, root_pda, p2, tp2], &[author, rootn, slot, tpn])?;

    println!("# Cycle counts\n");
    println!("Generated by `cargo run -p registry_bench --release > docs/cycles.md`. Do not edit by hand.\n");
    println!("- LEZ tag: `{tag}`\n- Registry image ID: `{}`\n- Source: `artifacts/registry.bin`, run hop by hop through the LEZ `WholeExecution` and the risc0 executor (the `tools/cycle_bench` method).\n", image_id.trim());
    println!("Columns: `cycles` is risc0 `user_cycles` of the hop. `bucket` is the smallest power of two that holds the cycles. `segment` is the largest proving segment (`po2`) the executor reported for that hop.");
    println!("The fee estimate is `(total cycles + wire bytes) * {BASE_FEE}` base units at the fee floor (T7), with wire bytes = Borsh message + {ENVELOPE} B envelope. Fees rise with congestion. The per-transaction cap is 10,000,000 cycles.\n");
    println!("| operation | hop | cycles | bucket | segment | fee estimate |\n|---|---|---:|---|---|---:|");
    print!("{}", b.out);
    Ok(())
}
