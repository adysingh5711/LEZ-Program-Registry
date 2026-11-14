//! In-memory hop runner. Feeds each `Effects.forward` into the next `handle` call, like the chain
//! does. `is_authorized` for a hop is "the receiver is in the signer set". State is committed per
//! hop and rolled back as a whole when any hop fails.
#![allow(dead_code)]

use registry_core::*;
use std::collections::{HashMap, HashSet};

pub fn id(n: u8) -> AccountId {
    AccountId([n; 32])
}

pub struct Chain {
    pub program: AccountId,
    pub state: HashMap<AccountId, Vec<u8>>,
    pub signers: HashSet<AccountId>,
}

#[derive(Debug)]
pub struct Outcome {
    /// Intersection of all windows set by the hops.
    pub window: Option<(u64, u64)>,
    pub hops: usize,
}

impl Chain {
    pub fn new(signers: &[AccountId]) -> Self {
        Self {
            program: id(0xEE),
            state: HashMap::new(),
            signers: signers.iter().copied().collect(),
        }
    }

    /// One hop, no commit.
    pub fn hop(
        &self,
        receiver: AccountId,
        from: Option<AccountId>,
        input: Input,
    ) -> Result<Effects, RegError> {
        let ctx = Ctx {
            receiver,
            from,
            from_own_program: from.is_some(), // the runner only sends hops between our own actors
            is_authorized: self.signers.contains(&receiver),
            pre_state: self.state.get(&receiver).map_or(&[][..], |v| &v[..]),
            self_program: self.program,
        };
        handle(&ctx, input)
    }

    /// Root call `msg` to `(receiver, REG)`, then follow the forwards.
    pub fn send(&mut self, receiver: AccountId, input: Input) -> Result<Outcome, RegError> {
        let saved = self.state.clone();
        let r = self.run(receiver, input);
        if r.is_err() {
            self.state = saved;
        }
        r
    }

    fn run(&mut self, receiver: AccountId, input: Input) -> Result<Outcome, RegError> {
        let (mut at, mut from, mut input) = (receiver, None, input);
        let (mut window, mut hops) = (None::<(u64, u64)>, 0);
        loop {
            let fx = self.hop(at, from, input)?;
            hops += 1;
            self.state.insert(at, fx.new_state);
            if let Some((a, b)) = fx.window {
                window = Some(window.map_or((a, b), |(x, y)| (x.max(a), y.min(b))));
            }
            let Some((to, m)) = fx.forward else {
                return Ok(Outcome { window, hops });
            };
            (from, at, input) = (Some(at), to, Input::Internal(m));
        }
    }

    pub fn account(&self, a: AccountId) -> Option<AccountRecord> {
        match decode_record(self.state.get(&a)?).unwrap() {
            State::Account(r) => Some(r),
            _ => panic!("not an account record"),
        }
    }

    pub fn root(&self) -> Option<Root> {
        match decode_record(self.state.get(&root_addr(&self.program))?).unwrap() {
            State::Root(r) => Some(r),
            _ => panic!("not a root record"),
        }
    }
}
