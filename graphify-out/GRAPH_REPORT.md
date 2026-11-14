# Graph Report - lez-program-registry  (2026-11-14)

## Corpus Check
- Corpus is ~17,625 words - fits in a single context window. You may not need a graph.

## Summary
- 380 nodes · 842 edges · 19 communities (17 shown, 2 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 50 edges (avg confidence: 0.81)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Community 0
- Community 1
- Community 2
- Community 3
- Community 4
- Community 5
- Community 6
- Community 7
- Community 8
- Community 9
- Community 10
- Community 11
- Community 12
- Community 13
- Community 14
- Community 15
- Community 16
- Community 17
- Community 18

## God Nodes (most connected - your core abstractions)
1. `AccountId` - 46 edges
2. `RegError` - 30 edges
3. `entry()` - 26 edges
4. `Input` - 22 edges
5. `LimitError` - 19 edges
6. `Kind` - 19 edges
7. `Chain` - 19 edges
8. `EntryFields` - 16 edges
9. `Patch` - 16 edges
10. `encode_record()` - 15 edges

## Surprising Connections (you probably didn't know these)
- `main()` --calls--> `entry_addr()`  [INFERRED]
  bench/src/main.rs → program/registry_core/src/handler.rs
- `main()` --calls--> `root_addr()`  [INFERRED]
  bench/src/main.rs → program/registry_core/src/handler.rs
- `fields()` --references--> `EntryFields`  [EXTRACTED]
  bench/src/main.rs → program/registry_core/src/msg.rs
- `registry_bench` --depends_on--> `registry_core`  [EXTRACTED]
  bench/Cargo.toml → program/registry_core/Cargo.toml
- `run()` --calls--> `handle()`  [INFERRED]
  program/methods/guest/src/main.rs → program/registry_core/src/handler.rs

## Import Cycles
- None detected.

## Communities (19 total, 2 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.10
Nodes (38): Ctx, Effects, Event, append(), apply(), blank_account(), entry_addr(), handle() (+30 more)

### Community 1 - "Community 1"
Cohesion: 0.09
Nodes (34): A, account(), branch_append_bad_target(), branch_append_sender_is_not_the_author(), branch_apply_bad_patch_even_when_forwarded_unchecked(), branch_apply_bad_target_wrong_receiver(), branch_apply_not_author(), branch_handle_forged_internal_from_a_foreign_program_for_every_variant() (+26 more)

### Community 2 - "Community 2"
Cohesion: 0.10
Nodes (27): AccountId, AccountRecord, Entry, LAYOUT, Root, State, Account, Root (+19 more)

### Community 3 - "Community 3"
Cohesion: 0.11
Nodes (33): AUTHOR_LABEL, BIN, BUILDER, check_author_label(), check_build(), check_description(), check_idl_cid(), check_name() (+25 more)

### Community 4 - "Community 4"
Cohesion: 0.11
Nodes (9): BASE_FEE, Bench, ENVELOPE, fields(), lid(), main(), Meter, rid() (+1 more)

### Community 5 - "Community 5"
Cohesion: 0.12
Nodes (19): build-guest.sh script, chain_image_id(), deploy(), deploy(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, new(), deploy-fixture.sh script (+11 more)

### Community 6 - "Community 6"
Cohesion: 0.15
Nodes (20): Input, Internal, Public, apply_input(), events(), events_deployer_register_emits_registered_on_the_slot_hop_only(), events_third_party_register_emits_registered_on_the_pda_hop_only(), events_update_emits_updated_with_the_new_revision_on_the_apply_hop_only() (+12 more)

### Community 7 - "Community 7"
Cohesion: 0.12
Nodes (12): id(), run(), entry(), expect_edge(), id(), patch_empty_changes_nothing(), patch_limit_boundaries(), patch_sets_only_given_fields() (+4 more)

### Community 8 - "Community 8"
Cohesion: 0.13
Nodes (12): EntryFields, Internal, Append, Apply, Place, Store, edge(), fields() (+4 more)

### Community 9 - "Community 9"
Cohesion: 0.15
Nodes (10): NAMESPACE, Registered, .NAME, RegistryEvent, .NAME, selector(), Updated, .NAME (+2 more)

### Community 10 - "Community 10"
Cohesion: 0.31
Nodes (15): A, apply_needs_an_existing_entry_and_a_registry_sender(), author_updates_deployer_entry(), author_updates_third_party_entry(), B, bad_patch_is_refused_at_the_author_hop_and_changes_nothing(), bump(), entry_at() (+7 more)

### Community 11 - "Community 11"
Cohesion: 0.20
Nodes (8): A, fields(), happy_path(), internal_from_wrong_actor_is_forged(), P, register(), root_call_with_internal_is_forged(), second_deployer_entry_is_slot_taken()

### Community 12 - "Community 12"
Cohesion: 0.23
Nodes (7): decode_record(), DecodeError, Empty, Malformed, UnsupportedLayout, WrongTag, VARIANTS

### Community 13 - "Community 13"
Cohesion: 0.42
Nodes (5): aid(), build(), entry(), kind(), state()

### Community 14 - "Community 14"
Cohesion: 0.25
Nodes (10): encode_record(), root_blob(), all(), entry(), id(), round_trip_and_tags_are_variant_indexes(), short_and_truncated(), trailing_byte_refused() (+2 more)

### Community 15 - "Community 15"
Cohesion: 0.67
Nodes (5): call(), LOGOSCTL_CONFIG_DIR, running(), storage-local.sh script, up()

### Community 16 - "Community 16"
Cohesion: 0.67
Nodes (3): registry, registry_bench, registry_core

## Knowledge Gaps
- **71 isolated node(s):** `registry_bench`, `BASE_FEE`, `ENVELOPE`, `hello`, `registry` (+66 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 117 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AccountId` connect `Community 2` to `Community 0`, `Community 1`, `Community 6`, `Community 7`, `Community 9`, `Community 10`, `Community 11`, `Community 13`, `Community 14`?**
  _High betweenness centrality (0.155) - this node is a cross-community bridge._
- **What connects `registry_bench`, `BASE_FEE`, `ENVELOPE` to the rest of the system?**
  _71 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.10303030303030303 - nodes in this community are weakly interconnected._
- **Why does `EntryFields` connect `Community 8` to `Community 0`, `Community 1`, `Community 2`, `Community 3`, `Community 4`, `Community 6`, `Community 10`, `Community 11`?**
  _High betweenness centrality (0.104) - this node is a cross-community bridge._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.08773784355179703 - nodes in this community are weakly interconnected._
- **Why does `RegError` connect `Community 0` to `Community 1`, `Community 2`, `Community 12`?**
  _High betweenness centrality (0.079) - this node is a cross-community bridge._
- **Should `Community 2` be split into smaller, more focused modules?**
  _Cohesion score 0.10256410256410256 - nodes in this community are weakly interconnected._