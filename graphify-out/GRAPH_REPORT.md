# Graph Report - lez-program-registry  (2026-11-14)

## Corpus Check
- Corpus is ~31,286 words - fits in a single context window. You may not need a graph.

## Summary
- 840 nodes · 2090 edges · 33 communities (30 shown, 3 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 108 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- write.rs
- storage.rs
- offline.rs
- branches.rs
- Input
- src/limits.rs
- config.rs
- index.rs
- MemChain
- resolve.rs
- deploy.sh
- Entry
- idl.rs
- tests/src/lib.rs
- flows.rs
- search.rs
- registry_core
- Decision log
- Patch
- RegError
- handler.rs
- third_party.rs
- register.rs
- decode_record()
- AccountId
- src/events.rs
- encode_record()
- State
- storage-local.sh
- registry_core
- check-idl.sh
- disclosure.rs
- hello

## God Nodes (most connected - your core abstractions)
1. `AccountId` - 69 edges
2. `Kind` - 34 edges
3. `Entry` - 34 edges
4. `RegError` - 30 edges
5. `entry()` - 26 edges
6. `encode_record()` - 24 edges
7. `Input` - 22 edges
8. `decode_record()` - 20 edges
9. `EntryFields` - 20 edges
10. `MemChain` - 20 edges

## Surprising Connections (you probably didn't know these)
- `main()` --calls--> `entry_addr()`  [INFERRED]
  bench/src/main.rs → program/registry_core/src/handler.rs
- `main()` --calls--> `root_addr()`  [INFERRED]
  bench/src/main.rs → program/registry_core/src/handler.rs
- `main()` --calls--> `rid()`  [INFERRED]
  bench/src/main.rs → program/tests/src/lib.rs
- `chain_reset_rebuilds_the_index()` --calls--> `encode_record()`  [INFERRED]
  sdk/src/index.rs → program/registry_core/src/codec.rs
- `longer_chain_with_broken_link_is_an_error()` --calls--> `encode_record()`  [INFERRED]
  sdk/src/index.rs → program/registry_core/src/codec.rs

## Import Cycles
- None detected.

## Communities (33 total, 3 thin omitted)

### Community 0 - "write.rs"
Cohesion: 0.08
Nodes (52): Msg, Register, Update, Kind, Deployer, ThirdParty, tx_reason(), A (+44 more)

### Community 1 - "storage.rs"
Cohesion: 0.08
Nodes (25): ADVERTISE, BlobError, NotConfigured, Unresolvable, canonical_json(), CHUNK, CtlBlobs, MemBlobs (+17 more)

### Community 2 - "offline.rs"
Cohesion: 0.08
Nodes (32): ChainError, rpc_err(), SdkError, Config, Decode, Offline, Rpc, Storage (+24 more)

### Community 3 - "branches.rs"
Cohesion: 0.08
Nodes (36): A, account(), branch_append_bad_target(), branch_append_sender_is_not_the_author(), branch_apply_bad_patch_even_when_forwarded_unchecked(), branch_apply_bad_target_wrong_receiver(), branch_apply_not_author(), branch_handle_forged_internal_from_a_foreign_program_for_every_variant() (+28 more)

### Community 4 - "Input"
Cohesion: 0.09
Nodes (36): Input, Internal, Public, apply_input(), events(), events_deployer_register_emits_registered_on_the_slot_hop_only(), events_third_party_register_emits_registered_on_the_pda_hop_only(), events_update_emits_updated_with_the_new_revision_on_the_apply_hop_only() (+28 more)

### Community 5 - "src/limits.rs"
Cohesion: 0.09
Nodes (38): AUTHOR_LABEL, BIN, BUILDER, check_author_label(), check_build(), check_description(), check_idl_cid(), check_name() (+30 more)

### Community 6 - "config.rs"
Cohesion: 0.09
Nodes (14): Config, config_path(), config_path_from(), defaults_deny_everything(), deserialize(), id_text(), local_profile_reads_registry_id(), LOCAL_SEQUENCER (+6 more)

### Community 7 - "index.rs"
Cohesion: 0.16
Nodes (23): cache_path(), cfg(), chain_reset_rebuilds_the_index(), corrupt_cache_is_deleted_and_rebuilt(), Counting, entry(), File, finish() (+15 more)

### Community 8 - "MemChain"
Cohesion: 0.12
Nodes (10): Chain, mem_chain_state_send_wait(), MemChain, reads_loader_header_from_local_stack(), rpc_chain_rejects_bad_url_and_reports_dead_node(), RpcChain, tx(), TxStatus (+2 more)

### Community 9 - "resolve.rs"
Cohesion: 0.14
Nodes (24): decode_header(), encode_header(), Header, header_round_trip_and_rejects(), LOADER_ID, read_header(), cfg(), entry() (+16 more)

### Community 10 - "deploy.sh"
Cohesion: 0.10
Nodes (24): build-guest.sh script, chain_image_id(), deploy(), deploy(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, new(), deploy-fixture.sh script (+16 more)

### Community 11 - "Entry"
Cohesion: 0.17
Nodes (26): Internal, Append, Apply, Place, Store, Entry, cfg(), claim() (+18 more)

### Community 12 - "idl.rs"
Cohesion: 0.11
Nodes (21): depth_ok(), entry(), fetch_idl_at(), idl_available_and_cached_only_after_hash_matches(), idl_cached_copy_needs_no_storage(), idl_invalid_json_with_right_hash_is_a_parse_error(), idl_reformatted_content_matches_by_canonical_hash(), IdlStatus (+13 more)

### Community 13 - "tests/src/lib.rs"
Cohesion: 0.12
Nodes (6): handle_message(), Env, Hop, lid(), rid(), Runner

### Community 14 - "flows.rs"
Cohesion: 0.16
Nodes (21): BASE_FEE, Bench, ENVELOPE, fields(), main(), A, account(), B (+13 more)

### Community 15 - "search.rs"
Cohesion: 0.22
Nodes (19): account(), acct(), AUTH, author_and_tag_filters(), by_author(), by_author_walks_prev_by_author(), cfg(), entry() (+11 more)

### Community 16 - "registry_core"
Cohesion: 0.13
Nodes (10): id(), run(), aid(), build(), entry(), kind(), state(), cases() (+2 more)

### Community 17 - "Decision log"
Cohesion: 0.13
Nodes (19): ADR-01 Framework and IDL, ADR-15 Logos Storage access, ADR-16 Public messages at tx root, ADR-17 Simulate-quote-send-check writes, ADR-18 Project manifest and idempotent apply, ADR-19 Local verification marks, ADR-20 Look-alike defence, ADR-21 Client cache discipline (+11 more)

### Community 18 - "Patch"
Cohesion: 0.19
Nodes (9): apply_patch(), Patch, entry(), expect_edge(), id(), patch_empty_changes_nothing(), patch_limit_boundaries(), patch_sets_only_given_fields() (+1 more)

### Community 19 - "RegError"
Cohesion: 0.13
Nodes (15): limit_err(), read_root(), RegError, BadName, BadState, BadTarget, FieldEmpty, FieldTooLong (+7 more)

### Community 20 - "handler.rs"
Cohesion: 0.33
Nodes (14): Ctx, Effects, append(), apply(), entry_addr(), handle(), place(), register() (+6 more)

### Community 21 - "third_party.rs"
Cohesion: 0.22
Nodes (13): A, B, entry_at(), fields(), P, pointers_chain_across_mixed_kinds(), Q, reg() (+5 more)

### Community 22 - "register.rs"
Cohesion: 0.20
Nodes (8): A, fields(), happy_path(), internal_from_wrong_actor_is_forged(), P, register(), root_call_with_internal_is_forged(), second_deployer_entry_is_slot_taken()

### Community 23 - "decode_record()"
Cohesion: 0.21
Nodes (7): decode_record(), DecodeError, Empty, Malformed, UnsupportedLayout, WrongTag, VARIANTS

### Community 24 - "AccountId"
Cohesion: 0.27
Nodes (6): AccountId, ROOT_SEED, TP_SEED, Chain, Outcome, write_declared_actors_per_kind()

### Community 25 - "src/events.rs"
Cohesion: 0.23
Nodes (9): Event, NAMESPACE, Registered, .NAME, RegistryEvent, .NAME, selector(), Updated (+1 more)

### Community 26 - "encode_record()"
Cohesion: 0.23
Nodes (11): encode_record(), root_blob(), all(), entry(), id(), round_trip_and_tags_are_variant_indexes(), short_and_truncated(), trailing_byte_refused() (+3 more)

### Community 27 - "State"
Cohesion: 0.27
Nodes (9): blank_account(), read_account(), AccountRecord, LAYOUT, Root, State, Account, Root (+1 more)

### Community 28 - "storage-local.sh"
Cohesion: 0.67
Nodes (5): call(), LOGOSCTL_CONFIG_DIR, running(), storage-local.sh script, up()

### Community 29 - "registry_core"
Cohesion: 0.50
Nodes (5): registry, registry_bench, registry_core, registry_program_tests, registry_sdk

## Knowledge Gaps
- **110 isolated node(s):** `BASE_FEE`, `ENVELOPE`, `hello`, `registry`, `VARIANTS` (+105 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 199 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AccountId` connect `AccountId` to `write.rs`, `offline.rs`, `branches.rs`, `Input`, `index.rs`, `resolve.rs`, `Entry`, `idl.rs`, `search.rs`, `registry_core`, `Patch`, `handler.rs`, `third_party.rs`, `register.rs`, `src/events.rs`, `encode_record()`, `State`?**
  _High betweenness centrality (0.117) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `AccountId` (e.g. with `entry()` and `entry()`) actually correct?**
  _`AccountId` has 5 INFERRED edges - model-reasoned connections that need verification._
- **What connects `BASE_FEE`, `ENVELOPE`, `hello` to the rest of the system?**
  _110 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `write.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07530022719896137 - nodes in this community are weakly interconnected._
- **Why does `Entry` connect `Entry` to `write.rs`, `offline.rs`, `Input`, `src/limits.rs`, `index.rs`, `resolve.rs`, `idl.rs`, `search.rs`, `Patch`, `handler.rs`, `third_party.rs`, `AccountId`, `State`?**
  _High betweenness centrality (0.079) - this node is a cross-community bridge._
- **Should `storage.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.08385744234800839 - nodes in this community are weakly interconnected._
- **Why does `EntryFields` connect `src/limits.rs` to `write.rs`, `storage.rs`, `branches.rs`, `Input`, `flows.rs`, `Patch`, `handler.rs`, `third_party.rs`, `register.rs`?**
  _High betweenness centrality (0.041) - this node is a cross-community bridge._