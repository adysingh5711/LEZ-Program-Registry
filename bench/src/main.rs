//! Runs artifacts/registry.bin through the real LEZ executor (`WholeExecution`) and meters every hop
//! with the risc0 executor, the way LEZ `tools/cycle_bench` does. Prints docs/cycles.md to stdout.
//! Regenerate: `cargo run -p registry_bench --release > docs/cycles.md`

use anyhow::Result;
use registry_core::{
    AccountId as RId, BuildConfig, EntryFields, Kind, Msg, Patch,
    handler::{entry_addr, root_addr},
};
use registry_program_tests::{Runner, rid};

// Base fee floor (T7: fee = cycles * 8 + wire_bytes * 8 at the floor) and the wire envelope seen in T7.
const BASE_FEE: u64 = 8;
const ENVELOPE: u64 = 1_200; // ponytail: T7 envelope (2 signatures); a one-signature tx is a little smaller

struct Bench {
    runner: Runner,
    out: String,
}

fn fields(name: &str, full: bool) -> EntryFields {
    let s = |n: usize| "x".repeat(n);
    if full {
        EntryFields {
            name: s(64),
            version: s(32),
            author_label: s(64),
            description: s(512),
            tags: vec![s(24); 8],
            idl_cid: s(128),
            idl_sha256: [4; 32],
            listing_cid: s(128),
            listing_sha256: [6; 32],
            image_id: [2; 32],
            source_url: s(200),
            source_commit: s(64),
            source_cid: Some(s(128)),
            source_sha256: Some([5; 32]),
            build: BuildConfig {
                builder: s(96),
                manifest_path: s(128),
                bin: s(64),
                features: s(128),
                locked: true,
            },
        }
    } else {
        EntryFields {
            name: name.into(),
            version: "0.1.0".into(),
            author_label: "Ada".into(),
            description: "A counter program for the demo.".into(),
            tags: vec!["demo".into(), "counter".into()],
            idl_cid: "zDvZRwzm3eJ2Rr3kXq5c8Fh1".into(),
            idl_sha256: [4; 32],
            listing_cid: String::new(),
            listing_sha256: [0; 32],
            image_id: [2; 32],
            source_url: "https://example.org/ada/counter".into(),
            source_commit: "ab".repeat(20),
            source_cid: None,
            source_sha256: None,
            build: BuildConfig {
                builder: "r0.1.91.1".into(),
                manifest_path: "guest/Cargo.toml".into(),
                bin: "counter".into(),
                features: String::new(),
                locked: true,
            },
        }
    }
}

impl Bench {
    /// One transaction: `signer` is the author actor, `extra_auth` are further signers (P for a deployer entry).
    fn tx(
        &mut self,
        op: &str,
        msg: &Msg,
        signer: RId,
        extra_auth: &[RId],
        actors: &[RId],
        hop_names: &[&str],
    ) -> Result<()> {
        let bytes = borsh::to_vec(msg)?;
        let hops = self.runner.tx(msg, signer, extra_auth, actors)?;
        anyhow::ensure!(
            hops.len() == hop_names.len(),
            "{op}: {} hops, expected {}",
            hops.len(),
            hop_names.len()
        );
        let total: u64 = hops.iter().map(|h| h.cycles).sum();
        let wire = bytes.len() as u64 + ENVELOPE;
        for (i, (c, po2)) in hops.iter().map(|h| (h.cycles, h.po2)).enumerate() {
            self.out += &format!(
                "| {op} | {} {} | {c} | 2^{} | 2^{po2} |  |\n",
                i + 1,
                hop_names[i],
                c.next_power_of_two().ilog2()
            );
        }
        self.out += &format!(
            "| {op} | **total** | **{total}** | 2^{} |  | {} |\n",
            total.next_power_of_two().ilog2(),
            total * BASE_FEE + wire * BASE_FEE
        );
        Ok(())
    }
}

fn main() -> Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let runner = Runner::from_artifact()?;
    let image_id = std::fs::read_to_string(root.join("artifacts/image_id.txt"))?;
    let pins = std::fs::read_to_string(root.join("pins.conf"))?;
    let tag = pins
        .lines()
        .find_map(|l| l.strip_prefix("LEZ_TAG="))
        .unwrap_or("?");
    let spk = runner.spk;
    let mut b = Bench {
        runner,
        out: String::new(),
    };

    let (a, p, c) = (RId([1; 32]), RId([2; 32]), RId([3; 32]));
    let spk_r = rid(spk);
    let root_pda = root_addr(&spk_r);
    let tp = entry_addr(&spk_r, Kind::ThirdParty, &p, &c);

    let reg = |kind, program, name: &str, full| Msg::Register {
        kind,
        program,
        fields: fields(name, full),
        now_ms: 1_000,
    };
    let upd = |kind, program| Msg::Update {
        kind,
        program,
        patch: Patch {
            version: Some("0.2.0".into()),
            description: Some("Updated.".into()),
            ..Patch::default()
        },
        now_ms: 2_000,
    };
    let author = "author actor (A, REG)";
    let rootn = "Root PDA";
    let slot = "slot (P, REG)";
    let tpn = "third-party PDA";

    b.tx(
        "register deployer",
        &reg(Kind::Deployer, p, "counter", false),
        a,
        &[p],
        &[a, root_pda, p],
        &[author, rootn, slot],
    )?;
    b.tx(
        "update deployer",
        &upd(Kind::Deployer, p),
        a,
        &[],
        &[a, p],
        &[author, slot],
    )?;
    b.tx(
        "register third party",
        &reg(Kind::ThirdParty, p, "counter", false),
        c,
        &[],
        &[c, root_pda, p, tp],
        &[author, rootn, slot, tpn],
    )?;
    b.tx(
        "update third party",
        &upd(Kind::ThirdParty, p),
        c,
        &[],
        &[c, tp],
        &[author, tpn],
    )?;
    // every field at its limit: the most a register or update can cost
    let (a2, p2, c2) = (RId([6; 32]), RId([7; 32]), RId([8; 32]));
    let tp2 = entry_addr(&spk_r, Kind::ThirdParty, &p2, &c2);
    b.tx(
        "register deployer, max fields",
        &reg(Kind::Deployer, p2, "", true),
        a2,
        &[p2],
        &[a2, root_pda, p2],
        &[author, rootn, slot],
    )?;
    b.tx(
        "register third party, max fields",
        &reg(Kind::ThirdParty, p2, "", true),
        c2,
        &[],
        &[c2, root_pda, p2, tp2],
        &[author, rootn, slot, tpn],
    )?;

    println!("# Cycle counts\n");
    println!(
        "Generated by `cargo run -p registry_bench --release > docs/cycles.md`. Do not edit by hand.\n"
    );
    println!(
        "- LEZ tag: `{tag}`\n- Registry image ID: `{}`\n- Source: `artifacts/registry.bin`, run hop by hop through the LEZ `WholeExecution` and the risc0 executor (the `tools/cycle_bench` method).\n",
        image_id.trim()
    );
    println!(
        "Columns: `cycles` is risc0 `user_cycles` of the hop. `bucket` is the smallest power of two that holds the cycles. `segment` is the largest proving segment (`po2`) the executor reported for that hop."
    );
    println!(
        "The fee estimate is `(total cycles + wire bytes) * {BASE_FEE}` base units at the fee floor (T7), with wire bytes = Borsh message + {ENVELOPE} B envelope. Fees rise with congestion. The per-transaction cap is 10,000,000 cycles.\n"
    );
    println!(
        "| operation | hop | cycles | bucket | segment | fee estimate |\n|---|---|---:|---|---|---:|"
    );
    print!("{}", b.out);
    Ok(())
}
