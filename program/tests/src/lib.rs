//! Host runner for the registry guest: every transaction goes through the LEZ `WholeExecution`, every hop
//! through the risc0 executor on the real ELF. No sequencer. Post-states are kept between transactions;
//! a transaction that fails changes nothing.

use std::collections::HashMap;

use anyhow::{Result, anyhow};
use lee::{AccountId as Id, program::Program};
use lee_core::{
    RootCall,
    account::{Actor, ActorState},
    execution_state::{
        Authority, ExecutionEnvironment, PublicExecutionContext, TransactionEntry, TransitionView,
        WholeExecution,
    },
    from_frame,
    program::{ReceiveInput, Transition},
};
use registry_core::{AccountId as RId, Msg, State, decode_record};
use risc0_zkvm::{ExecutorEnv, default_executor};

/// One executed hop: receiver account, risc0 `user_cycles`, largest segment `po2`.
pub struct Hop {
    pub account: Id,
    pub cycles: u64,
    pub po2: u32,
}

pub struct Runner {
    program: Program,
    pub spk: Id,
    states: HashMap<Actor, ActorState>,
}

pub fn rid(a: Id) -> RId {
    RId(*a.value())
}
pub fn lid(a: RId) -> Id {
    Id::new(a.0)
}

struct Env<'a> {
    program: &'a Program,
    states: &'a HashMap<Actor, ActorState>,
    hops: Vec<Hop>,
}

impl ExecutionEnvironment for Env<'_> {
    type Error = anyhow::Error;
    fn handle_message(
        &mut self,
        input: &ReceiveInput,
        _: &TransitionView<'_>,
    ) -> Result<Transition> {
        let mut b = ExecutorEnv::builder();
        Program::write_receive_input(input, &mut b)?;
        let info = default_executor().execute(b.build()?, self.program.elf())?;
        let po2 = info.segments.iter().map(|s| s.po2).max().unwrap_or(0);
        self.hops.push(Hop {
            account: input.receiver.account_id,
            cycles: info.cycles(),
            po2,
        });
        let payload =
            from_frame(&info.journal.bytes).ok_or_else(|| anyhow!("bad journal frame"))?;
        Ok(borsh::from_slice(payload)?)
    }
    fn public_actor_state(&mut self, a: Actor) -> Result<ActorState> {
        Ok(self.states.get(&a).cloned().unwrap_or_default())
    }
    fn admits(&mut self, _: Id) -> Result<bool> {
        Ok(true)
    }
}

impl Runner {
    /// `elf` is `artifacts/registry.bin`.
    pub fn new(elf: Vec<u8>) -> Result<Self> {
        let program = Program::new(elf.into())?;
        let spk = Id::from_builtin_program(program.id());
        Ok(Self {
            program,
            spk,
            states: HashMap::new(),
        })
    }

    /// The repo's built artifact, whatever the caller's working directory.
    pub fn from_artifact() -> Result<Self> {
        Self::new(std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../artifacts/registry.bin"),
        )?)
    }

    /// One transaction. `signer` is the author actor that receives the root call, `extra_auth` are further
    /// signers (the program account for a deployer entry), `actors` are the accounts the transaction touches.
    /// Returns the hops, or the executor error. State is kept only on success.
    pub fn tx(
        &mut self,
        msg: &Msg,
        signer: RId,
        extra_auth: &[RId],
        actors: &[RId],
    ) -> Result<Vec<Hop>> {
        let spk = self.spk;
        let mut auth = vec![lid(signer)];
        auth.extend(extra_auth.iter().map(|a| lid(*a)));
        // v0.4.1: an actor declares its authority; only a declared Signer whose account is authorized
        // holds a grant at the root.
        let acts: Vec<(Actor, Authority)> = actors
            .iter()
            .map(|a| {
                let id = lid(*a);
                let authority = if auth.contains(&id) {
                    Authority::Signer
                } else {
                    Authority::None
                };
                (Actor::new(id, spk), authority)
            })
            .collect();
        let ctx = PublicExecutionContext::new(acts, auth);
        let root = RootCall {
            to: Actor::new(lid(signer), spk),
            message: borsh::to_vec(msg)?,
        };
        let mut env = Env {
            program: &self.program,
            states: &self.states,
            hops: vec![],
        };
        let outcome =
            WholeExecution::new(ctx, TransactionEntry::Sync(root), Vec::new(), None, &[])?
                .execute(&mut env)?;
        let hops = env.hops;
        for (acc, data) in outcome.public.accounts {
            if let Some(s) = data.actor_states.get(&spk) {
                self.states.insert(Actor::new(acc, spk), s.clone());
            }
        }
        Ok(hops)
    }

    /// Decoded registry record of the actor `(account, registry)`, `None` if it has no state.
    pub fn record(&self, account: RId) -> Option<State> {
        let s = self.states.get(&Actor::new(lid(account), self.spk))?;
        Some(decode_record(s).expect("registry state must decode with registry_core"))
    }
}
