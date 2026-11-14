//! What a hop sees and what it returns. The guest fills `Ctx` from the LEZ receive input and applies
//! `Effects`; tests fill it by hand. No LEZ types here.

use crate::events::Event;
use crate::msg::Internal;
use crate::records::AccountId;

pub struct Ctx<'a> {
    /// The account whose actor this hop runs on.
    pub receiver: AccountId,
    /// Sender actor's account. `None` only for a call at the transaction root.
    pub from: Option<AccountId>,
    /// The sender is an actor of this same program.
    pub from_own_program: bool,
    /// The receiver account signed the transaction, or a grant says so.
    pub is_authorized: bool,
    /// Borsh bytes of the receiver actor's state. Empty when it has none.
    pub pre_state: &'a [u8],
    /// Address of this program. Seeds derive PDAs from it.
    pub self_program: AccountId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effects {
    /// Bytes to store as the receiver actor's state.
    pub new_state: Vec<u8>,
    /// Next hop: target account and message. `None` ends the chain.
    pub forward: Option<(AccountId, Internal)>,
    /// Timestamp window `[from, to)` in ms. Windows of all hops intersect (ADR-05).
    pub window: Option<(u64, u64)>,
    /// Event of the final hop of a flow. `None` on every other hop.
    pub event: Option<Event>,
}
