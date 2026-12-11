//! Chain access: read an actor state, send a transaction, wait for it to land.
//!
//! Reads and the raw send go straight to the sequencer JSON-RPC (the same
//! `sequencer_service_rpc` client the LEZ wallet uses). A returned hash proves
//! nothing: the sequencer accepts a transaction outside its validity window and
//! never applies it (spike T5, measured on rc3, not re-measured on v0.4.1).
//! `wait` therefore reports `NotSeen` on timeout, and the
//! caller confirms a write by reading the state back (ADR-17).

use crate::config::Id;
use sequencer_service_protocol::{AccountId, Actor, BlockId, HashType, LeeTransaction};
use sequencer_service_rpc::{RpcClient as _, SequencerClient, SequencerClientBuilder};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct ChainError(pub String);

impl std::fmt::Display for ChainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "chain: {}", self.0)
    }
}
impl std::error::Error for ChainError {}

pub type Result<T> = std::result::Result<T, ChainError>;
pub type TxHash = [u8; 32];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxStatus {
    /// The sequencer has the transaction in a block.
    Included(BlockId),
    /// Not found before the timeout: still pending, or rejected without a trace.
    NotSeen,
}

pub trait Chain {
    /// Bytes of the actor state of `(account, program)`, `None` when empty or absent.
    fn get_actor_state(&self, account: Id, program: Id) -> Result<Option<Vec<u8>>>;
    fn send(&self, tx: &LeeTransaction) -> Result<TxHash>;
    fn wait(&self, hash: TxHash, timeout: Duration) -> Result<TxStatus>;
    /// Timestamp (ms since the Unix epoch) of the newest block, `None` when the chain cannot say.
    fn latest_block_time_ms(&self) -> Result<Option<u64>> {
        Ok(None)
    }
}

pub struct RpcChain {
    client: SequencerClient,
    rt: tokio::runtime::Runtime,
}

impl RpcChain {
    pub fn new(sequencer_url: &str) -> Result<Self> {
        let err = |e: &dyn std::fmt::Display| ChainError(format!("{sequencer_url}: {e}"));
        // The testnet profile ships with no URL; say so instead of the URL parser's "relative URL without a base".
        if sequencer_url.trim().is_empty() {
            return Err(ChainError(
                "no sequencer URL is set: set sequencer_url (Settings in the app, `lez-registry config` in the CLI)".into(),
            ));
        }
        let client = SequencerClientBuilder::default()
            .build(sequencer_url)
            .map_err(|e| err(&e))?;
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| err(&e))?;
        Ok(Self { client, rt })
    }

    pub fn check_health(&self) -> Result<()> {
        self.rt
            .block_on(self.client.check_health())
            .map_err(rpc_err)
    }
}

fn rpc_err(e: impl std::fmt::Display) -> ChainError {
    ChainError(e.to_string())
}

impl Chain for RpcChain {
    fn get_actor_state(&self, account: Id, program: Id) -> Result<Option<Vec<u8>>> {
        let (acc, prog) = (AccountId::new(account), AccountId::new(program));
        let view = self
            .rt
            .block_on(self.client.get_account_view(Actor::new(acc, prog)))
            .map_err(rpc_err)?;
        Ok(view
            .map(|a| a.data.actor_state(prog).clone().into_inner())
            .filter(|b| !b.is_empty()))
    }

    fn send(&self, tx: &LeeTransaction) -> Result<TxHash> {
        let h = self
            .rt
            .block_on(self.client.send_transaction(tx.clone()))
            .map_err(rpc_err)?;
        Ok(h.0)
    }

    fn wait(&self, hash: TxHash, timeout: Duration) -> Result<TxStatus> {
        let end = Instant::now() + timeout;
        loop {
            let found = self
                .rt
                .block_on(self.client.get_transaction(HashType(hash)))
                .map_err(rpc_err)?;
            if let Some((_, block)) = found {
                return Ok(TxStatus::Included(block));
            }
            if Instant::now() >= end {
                return Ok(TxStatus::NotSeen);
            }
            // ponytail: fixed 500 ms poll; blocks are 2 s locally and about 15 s on a live net.
            std::thread::sleep(Duration::from_millis(500));
        }
    }

    fn latest_block_time_ms(&self) -> Result<Option<u64>> {
        let id = self
            .rt
            .block_on(self.client.get_last_block_id())
            .map_err(rpc_err)?;
        let b = self
            .rt
            .block_on(self.client.get_block(id))
            .map_err(rpc_err)?;
        Ok(b.map(|b| b.header.timestamp))
    }
}

/// In-memory chain for unit tests. `set_state` plants an actor state; `send`
/// records the transaction as included in block 1.
#[cfg(any(test, feature = "test-util"))]
#[derive(Default)]
pub struct MemChain {
    states: std::cell::RefCell<std::collections::HashMap<(Id, Id), Vec<u8>>>,
    sent: std::cell::RefCell<std::collections::HashSet<TxHash>>,
    block_time_ms: std::cell::Cell<Option<u64>>,
}

#[cfg(any(test, feature = "test-util"))]
impl MemChain {
    pub fn set_state(&self, account: Id, program: Id, bytes: Vec<u8>) {
        self.states.borrow_mut().insert((account, program), bytes);
    }
    pub fn set_block_time_ms(&self, t: Option<u64>) {
        self.block_time_ms.set(t);
    }
}

#[cfg(any(test, feature = "test-util"))]
impl Chain for MemChain {
    fn get_actor_state(&self, account: Id, program: Id) -> Result<Option<Vec<u8>>> {
        Ok(self
            .states
            .borrow()
            .get(&(account, program))
            .filter(|b| !b.is_empty())
            .cloned())
    }
    fn send(&self, tx: &LeeTransaction) -> Result<TxHash> {
        let h = tx.hash().0;
        self.sent.borrow_mut().insert(h);
        Ok(h)
    }
    fn wait(&self, hash: TxHash, _timeout: Duration) -> Result<TxStatus> {
        Ok(if self.sent.borrow().contains(&hash) {
            TxStatus::Included(1)
        } else {
            TxStatus::NotSeen
        })
    }
    fn latest_block_time_ms(&self) -> Result<Option<u64>> {
        Ok(self.block_time_ms.get())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lee::public_transaction::{Message, PublicTransaction, WitnessSet};
    use std::collections::BTreeMap;

    fn tx() -> LeeTransaction {
        let to = Actor::new(AccountId::new([1; 32]), AccountId::new([2; 32]));
        let m = Message::try_new(to, [], BTreeMap::new(), 7u8).unwrap();
        let w = WitnessSet::sign(&m, &[0; 32], &[]);
        LeeTransaction::Public(PublicTransaction::new(m, w))
    }

    #[test]
    fn mem_chain_state_send_wait() {
        let c = MemChain::default();
        assert_eq!(c.get_actor_state([1; 32], [2; 32]).unwrap(), None);
        c.set_state([1; 32], [2; 32], vec![9, 9]);
        assert_eq!(
            c.get_actor_state([1; 32], [2; 32]).unwrap(),
            Some(vec![9, 9])
        );
        assert_eq!(c.get_actor_state([1; 32], [3; 32]).unwrap(), None);
        let h = c.send(&tx()).unwrap();
        assert_eq!(c.wait(h, Duration::ZERO).unwrap(), TxStatus::Included(1));
        assert_eq!(c.wait([0; 32], Duration::ZERO).unwrap(), TxStatus::NotSeen);
    }

    #[test]
    fn rpc_chain_rejects_bad_url_and_reports_dead_node() {
        assert!(RpcChain::new("not a url").is_err());
        let empty = RpcChain::new(" ").err().unwrap().to_string();
        assert!(empty.contains("no sequencer URL is set"), "{empty}");
        // port 1: nothing listens
        let c = RpcChain::new("http://127.0.0.1:1").unwrap();
        assert!(c.get_actor_state([1; 32], [2; 32]).is_err());
    }

    /// Needs the local stack (scripts/lez-local.sh start) and a deployed fixture:
    /// HELLO_PROGRAM_ID=<base58 header account> cargo test -p registry_sdk chain -- --ignored
    /// Reads the loader header: tag 00, image_id 32 B, first_segment 32 B, immutable 1 B.
    #[test]
    #[ignore]
    fn reads_loader_header_from_local_stack() {
        let c = RpcChain::new(crate::config::LOCAL_SEQUENCER).unwrap();
        c.check_health().unwrap();
        let hello: AccountId = std::env::var("HELLO_PROGRAM_ID")
            .expect("HELLO_PROGRAM_ID")
            .parse()
            .unwrap();
        let loader = [0xFE; 32];
        let s = c
            .get_actor_state(*hello.value(), loader)
            .unwrap()
            .expect("header present");
        assert_eq!(s.len(), 1 + 32 + 32 + 1);
        assert_eq!(s[0], 0);
    }
}
