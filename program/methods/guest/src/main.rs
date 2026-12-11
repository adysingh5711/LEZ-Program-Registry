//! Guest wrapper. Maps the LEZ receive input to `registry_core::Ctx`, runs `handle`, maps `Effects`
//! to a `Response`. No rules here. `Msg` is decoded at the transaction root only and `Internal` only
//! when the sender is an actor of this program (ADR-16). Anything else panics.

use lee_core::{
    account::{AccountId as LeeId, Actor},
    program::{PdaSeed, ProgramEvent, ReceiveInput, Response, SyncMessage},
};
use registry_core::{
    AccountId, Ctx, Input, Internal, Msg,
    seeds::{root_seed, tp_seed},
    Kind, handle,
};

lee_core::actor_entrypoint!(raw run);

fn id(a: LeeId) -> AccountId {
    AccountId(a.into_value())
}

fn run(input: &ReceiveInput) -> Response {
    let spk = input.receiver.program_account_id;
    let ctx = Ctx {
        receiver: id(input.receiver.account_id),
        from: input.from.map(|f| id(f.account_id)),
        from_own_program: input.from_own_program(),
        is_authorized: input.is_authorized(),
        pre_state: &input.pre_state,
        self_program: id(spk),
    };

    // Seed of the target of an `Update` hop (a third-party PDA). Effects do not carry seeds.
    let mut apply_seed = None;
    let msg = match (input.from, input.from_own_program()) {
        (None, _) => {
            let m: Msg = borsh::from_slice(&input.message).expect("public message must decode from borsh");
            if let Msg::Update { kind: Kind::ThirdParty, program, .. } = &m {
                apply_seed = Some(tp_seed(program, &ctx.receiver));
            }
            Input::Public(m)
        }
        (Some(_), true) => {
            Input::Internal(borsh::from_slice(&input.message).expect("internal message must decode from borsh"))
        }
        (Some(_), false) => panic!("NestedCall: registry messages are accepted at the transaction root only"),
    };

    let fx = handle(&ctx, msg).unwrap_or_else(|e| panic!("{e}"));

    let mut resp = if fx.new_state.as_slice() == &*input.pre_state {
        Response::keep_state()
    } else {
        Response::set_state(fx.new_state)
    };
    if let Some((to, internal)) = fx.forward {
        let seed = match &internal {
            Internal::Append { .. } => Some(root_seed()),
            Internal::Store { entry } => Some(tp_seed(&entry.program, &entry.author)),
            Internal::Apply { .. } => apply_seed,
            Internal::Place { .. } => None,
        };
        // LEZ v0.4.1 passes authority only as explicit grants. Hand on every grant this hop holds
        // (the transaction signers), so a deployer entry's Place hop still sees the program account's.
        let sm = SyncMessage::new(Actor::new(LeeId::new(to.0), spk), &internal)
            .with_pda_seeds(seed.map(PdaSeed::new))
            .with_grants(input.grants.iter().copied());
        resp = resp.send(sm);
    }
    if let Some((from, to)) = fx.window {
        resp = resp.try_timestamp_window(from..to).expect("timestamp window is empty");
    }
    if let Some(e) = fx.event {
        resp = resp.event(ProgramEvent { selector: e.selector, data: e.data });
    }
    resp
}
