# Graph Report - lez-program-registry  (2026-11-14)

## Corpus Check
- Corpus is ~49,168 words - fits in a single context window. You may not need a graph.

## Summary
- 1252 nodes · 3105 edges · 60 communities (56 shown, 4 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 206 edges (avg confidence: 0.84)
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
- Community 19
- Community 20
- Community 21
- Community 22
- Community 23
- Community 24
- Community 25
- Community 26
- Community 27
- Community 28
- Community 29
- Community 30
- Community 31
- Community 32
- Community 33
- Community 34
- Community 35
- Community 36
- Community 37
- Community 38
- Community 39
- Community 40
- Community 41
- Community 42
- Community 43
- Community 44
- Community 45
- Community 46
- Community 47
- Community 48
- Community 49
- Community 50
- Community 51
- Community 52
- Community 53
- Community 54
- Community 55
- Community 56
- Community 57
- Community 58
- Community 59

## God Nodes (most connected - your core abstractions)
1. `AccountId` - 74 edges
2. `Kind` - 40 edges
3. `Entry` - 39 edges
4. `Network` - 37 edges
5. `RegError` - 30 edges
6. `Command` - 28 edges
7. `encode_record()` - 26 edges
8. `entry()` - 26 edges
9. `MemChain` - 24 edges
10. `verify_with()` - 23 edges

## Surprising Connections (you probably didn't know these)
- `main()` --calls--> `entry_addr()`  [INFERRED]
  bench/src/main.rs → program/registry_core/src/handler.rs
- `main()` --calls--> `root_addr()`  [INFERRED]
  bench/src/main.rs → program/registry_core/src/handler.rs
- `run()` --calls--> `read_header()`  [INFERRED]
  cli/src/cmd/apply.rs → sdk/src/loader.rs
- `run()` --calls--> `plan()`  [INFERRED]
  cli/src/cmd/apply.rs → sdk/src/manifest.rs
- `run()` --calls--> `idl_sha256()`  [INFERRED]
  cli/src/cmd/apply.rs → sdk/src/storage.rs

## Import Cycles
- 1-file cycle: `sdk/src/write.rs -> sdk/src/write.rs`

## Hyperedges (group relationships)
- **CLAUDE.md orchestration and git rules** — claude_orchestrator_rule, claude_sequential_workers, claude_no_ai_attribution, claude_secrets_rule [INFERRED 0.75]
- **Image ID determinism chain** — artifacts_image_id, docs_cycles_registry_image_id, deployments_image_id_rule, builder_pins_env, docs_decisions_adr25 [INFERRED 0.85]
- **Ideas credited to jefdiesel prior art** — docs_decisions_jefdiesel_registry, docs_decisions_adr16, docs_decisions_adr17, docs_decisions_adr18, docs_decisions_adr19, docs_decisions_adr20, docs_decisions_adr21, docs_decisions_adr22, docs_decisions_adr23, docs_decisions_adr24 [INFERRED 0.85]

## Communities (60 total, 4 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.06
Nodes (69): ArchiveFlags, BuildFlags, effect_name(), EXIT_KEY, EXIT_NOT_APPLIED, fee_line(), IdlSource, kind_name() (+61 more)

### Community 1 - "Community 1"
Cohesion: 0.07
Nodes (40): ChainError, SdkError, Build, Config, Decode, Offline, Rpc, Storage (+32 more)

### Community 2 - "Community 2"
Cohesion: 0.08
Nodes (37): cached(), cfg(), Flaky, from_index(), list(), list_at(), now(), offline_does_not_hide_decode_errors() (+29 more)

### Community 3 - "Community 3"
Cohesion: 0.07
Nodes (27): BASE_FEE, Bench, ENVELOPE, fields(), main(), handle_message(), Env, Hop (+19 more)

### Community 4 - "Community 4"
Cohesion: 0.08
Nodes (35): id_arg(), Config, config_path(), config_path_from(), defaults_deny_everything(), deserialize(), id_text(), local_profile_reads_registry_id() (+27 more)

### Community 5 - "Community 5"
Cohesion: 0.10
Nodes (28): ADVERTISE, BlobError, NotConfigured, Unresolvable, Blobs, canonical_json(), CHUNK, CtlBlobs (+20 more)

### Community 6 - "Community 6"
Cohesion: 0.08
Nodes (36): A, account(), branch_append_bad_target(), branch_append_sender_is_not_the_author(), branch_apply_bad_patch_even_when_forwarded_unchecked(), branch_apply_bad_target_wrong_receiver(), branch_apply_not_author(), branch_handle_forged_internal_from_a_foreign_program_for_every_variant() (+28 more)

### Community 7 - "Community 7"
Cohesion: 0.06
Nodes (22): Registry image ID file (artifacts/image_id.txt), Builder Dockerfile template, lez-registry build command, BUILDER_TAG in pins.env, Builder README, CLAUDE.md standing instructions, Local standalone sequencer LEZ v0.4.0-rc3, Per-machine program account ID file (.lez/local/registry_id) (+14 more)

### Community 8 - "Community 8"
Cohesion: 0.10
Nodes (33): word(), builder_tag(), built_in(), BUILT_IN_IMAGE_ID, by(), chain_checks(), Check, checks() (+25 more)

### Community 9 - "Community 9"
Cohesion: 0.12
Nodes (30): AUTHOR_LABEL, BIN, BUILDER, check_author_label(), check_build(), check_description(), check_idl_cid(), check_name() (+22 more)

### Community 10 - "Community 10"
Cohesion: 0.10
Nodes (24): build-guest.sh script, chain_image_id(), deploy(), deploy(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, new(), deploy-fixture.sh script (+16 more)

### Community 11 - "Community 11"
Cohesion: 0.12
Nodes (23): blob_cache_dir(), depth_ok(), entry(), fetch_idl(), fetch_idl_at(), idl_available_and_cached_only_after_hash_matches(), idl_cached_copy_needs_no_storage(), idl_invalid_json_with_right_hash_is_a_parse_error() (+15 more)

### Community 12 - "Community 12"
Cohesion: 0.15
Nodes (15): A, Action, Register, Update, UpToDate, Build, entry(), IMG (+7 more)

### Community 13 - "Community 13"
Cohesion: 0.22
Nodes (20): print_hits(), account(), acct(), AUTH, author_and_tag_filters(), by_author(), by_author_walks_prev_by_author(), cfg() (+12 more)

### Community 14 - "Community 14"
Cohesion: 0.21
Nodes (18): cfg(), entry(), good_build(), MATCH_MEANS, Opts, P, plant(), REG (+10 more)

### Community 15 - "Community 15"
Cohesion: 0.14
Nodes (14): Internal, Append, Apply, Place, Store, apply_patch(), Patch, entry() (+6 more)

### Community 16 - "Community 16"
Cohesion: 0.16
Nodes (8): changed(), Cmd, run(), Cmd, run(), Cmd, run(), error_tx_reason_maps_guest_panics()

### Community 17 - "Community 17"
Cohesion: 0.10
Nodes (18): Command, About, Apply, Build, Config, Doctor, Idl, List (+10 more)

### Community 18 - "Community 18"
Cohesion: 0.14
Nodes (6): mem_chain_state_send_wait(), reads_loader_header_from_local_stack(), rpc_chain_rejects_bad_url_and_reports_dead_node(), rpc_err(), RpcChain, tx()

### Community 19 - "Community 19"
Cohesion: 0.25
Nodes (16): BuildConfig, archive(), archive_rebuilds_offline(), cfg(), cfg_for_registry(), collect(), deterministic_and_adds_vendor_config(), err() (+8 more)

### Community 20 - "Community 20"
Cohesion: 0.17
Nodes (9): Cmd, paths(), print(), rerun(), run(), Cli, main(), net_flags_opt_in_then_offline_wins() (+1 more)

### Community 21 - "Community 21"
Cohesion: 0.32
Nodes (15): Ctx, Effects, append(), apply(), entry_addr(), handle(), place(), register() (+7 more)

### Community 22 - "Community 22"
Cohesion: 0.13
Nodes (15): limit_err(), read_root(), RegError, BadName, BadState, BadTarget, FieldEmpty, FieldTooLong (+7 more)

### Community 23 - "Community 23"
Cohesion: 0.19
Nodes (5): Chain, MemChain, TxStatus, Included, NotSeen

### Community 24 - "Community 24"
Cohesion: 0.20
Nodes (14): origin(), entry(), fetch_source(), MAX_ARCHIVE, SourceOrigin, Git, Storage, tar_of() (+6 more)

### Community 25 - "Community 25"
Cohesion: 0.28
Nodes (15): A, apply_needs_an_existing_entry_and_a_registry_sender(), author_updates_deployer_entry(), author_updates_third_party_entry(), B, bad_patch_is_refused_at_the_author_hop_and_changes_nothing(), bump(), entry_at() (+7 more)

### Community 26 - "Community 26"
Cohesion: 0.22
Nodes (7): AccountId, ROOT_SEED, TP_SEED, Chain, id(), Outcome, write_declared_actors_per_kind()

### Community 27 - "Community 27"
Cohesion: 0.22
Nodes (13): A, B, entry_at(), fields(), P, pointers_chain_across_mixed_kinds(), Q, reg() (+5 more)

### Community 28 - "Community 28"
Cohesion: 0.34
Nodes (10): builder_tag(), check_lock(), docker_ok(), err(), find_docker(), locked_needs_current_lock_and_out_must_be_empty(), rebuild(), rebuild_with() (+2 more)

### Community 29 - "Community 29"
Cohesion: 0.25
Nodes (9): run(), run(), load_config(), refresh(), Cmd, run(), Network, Local (+1 more)

### Community 30 - "Community 30"
Cohesion: 0.18
Nodes (12): arch(), fail(), j(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, LOGOSCTL, LOGOSCTL_CONFIG_DIR, cli-smoke.sh script (+4 more)

### Community 31 - "Community 31"
Cohesion: 0.23
Nodes (11): Input, Internal, Public, apply_input(), events(), events_deployer_register_emits_registered_on_the_slot_hop_only(), events_third_party_register_emits_registered_on_the_pda_hop_only(), events_update_emits_updated_with_the_new_revision_on_the_apply_hop_only() (+3 more)

### Community 32 - "Community 32"
Cohesion: 0.16
Nodes (5): id(), run(), cases(), id(), pda_equals_lez_for_public_pda()

### Community 33 - "Community 33"
Cohesion: 0.20
Nodes (8): A, fields(), happy_path(), internal_from_wrong_actor_is_forged(), P, register(), root_call_with_internal_is_forged(), second_deployer_entry_is_slot_taken()

### Community 34 - "Community 34"
Cohesion: 0.21
Nodes (7): decode_record(), DecodeError, Empty, Malformed, UnsupportedLayout, WrongTag, VARIANTS

### Community 35 - "Community 35"
Cohesion: 0.21
Nodes (9): Event, NAMESPACE, Registered, .NAME, RegistryEvent, .NAME, selector(), Updated (+1 more)

### Community 36 - "Community 36"
Cohesion: 0.24
Nodes (11): Action, Set, Show, Trust, Untrust, id_arg(), KEYS, print_show() (+3 more)

### Community 37 - "Community 37"
Cohesion: 0.24
Nodes (4): NO_ANALYTICS, run(), Cmd, run()

### Community 38 - "Community 38"
Cohesion: 0.42
Nodes (5): aid(), build(), entry(), kind(), state()

### Community 39 - "Community 39"
Cohesion: 0.25
Nodes (10): encode_record(), root_blob(), entry(), id(), round_trip_and_tags_are_variant_indexes(), short_and_truncated(), trailing_byte_refused(), unknown_layout() (+2 more)

### Community 40 - "Community 40"
Cohesion: 0.24
Nodes (10): blank_account(), read_account(), AccountRecord, LAYOUT, Root, State, Account, Root (+2 more)

### Community 41 - "Community 41"
Cohesion: 0.33
Nodes (9): fields(), NOW, outcome_window_equals_first_hop_window(), register(), register_sets_window_on_first_hop_only(), stored_timestamps_are_the_signed_now_ms(), update_sets_window_on_first_hop_only(), window_does_not_overflow_near_u64_max() (+1 more)

### Community 42 - "Community 42"
Cohesion: 0.31
Nodes (7): artifacts(), deployed_elf_equals_the_artifact(), image_id(), image_id_of_the_committed_artifact(), user_elf(), artifacts(), good_id()

### Community 43 - "Community 43"
Cohesion: 0.31
Nodes (6): Action, Check, Get, Push, read(), run()

### Community 44 - "Community 44"
Cohesion: 0.36
Nodes (6): edge(), fields(), limits_limit_is_bytes_not_chars(), limits_required_fields(), limits_string_boundaries(), limits_tags()

### Community 45 - "Community 45"
Cohesion: 0.36
Nodes (3): Cmd, row(), run()

### Community 47 - "Community 47"
Cohesion: 0.39
Nodes (5): run(), set_trust_untrust_persist(), show(), show_json_has_config_trusted_and_disclosures(), verify_needs_a_valid_program_id()

### Community 48 - "Community 48"
Cohesion: 0.36
Nodes (5): bad_id_and_missing_wallet_are_plain_errors(), code(), REG, run(), update_help_lists_dry_run()

### Community 49 - "Community 49"
Cohesion: 0.29
Nodes (7): rebuild_error(), Verdict, BuildFailed, Match, Mismatch, SourceUnavailable, Stale

### Community 50 - "Community 50"
Cohesion: 0.43
Nodes (4): source_text(), Cmd, idl_status(), run()

### Community 51 - "Community 51"
Cohesion: 0.38
Nodes (3): deployer_third_party_register_update_and_not_author(), entry_revision(), fields()

### Community 52 - "Community 52"
Cohesion: 0.33
Nodes (4): announce(), DISCLOSURES, host_of(), git_checkout()

### Community 53 - "Community 53"
Cohesion: 0.62
Nodes (5): finds_build_scripts_and_proc_macros(), manifest(), put(), Scan, walk()

### Community 54 - "Community 54"
Cohesion: 0.47
Nodes (6): lez-registry, registry, registry_bench, registry_core, registry_program_tests, registry_sdk

### Community 55 - "Community 55"
Cohesion: 0.67
Nodes (5): call(), LOGOSCTL_CONFIG_DIR, running(), storage-local.sh script, up()

### Community 56 - "Community 56"
Cohesion: 0.40
Nodes (3): VerifyError, SourceMismatch, SourceUnavailable

## Knowledge Gaps
- **171 isolated node(s):** `BASE_FEE`, `ENVELOPE`, `NO_ANALYTICS`, `Show`, `Set` (+166 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 304 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **4 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AccountId` connect `Community 26` to `Community 0`, `Community 1`, `Community 2`, `Community 4`, `Community 5`, `Community 6`, `Community 11`, `Community 12`, `Community 13`, `Community 14`, `Community 15`, `Community 21`, `Community 24`, `Community 25`, `Community 27`, `Community 31`, `Community 32`, `Community 33`, `Community 35`, `Community 38`, `Community 39`, `Community 40`, `Community 41`?**
  _High betweenness centrality (0.088) - this node is a cross-community bridge._
- **Are the 10 inferred relationships involving `AccountId` (e.g. with `entry()` and `entry()`) actually correct?**
  _`AccountId` has 10 INFERRED edges - model-reasoned connections that need verification._
- **What connects `BASE_FEE`, `ENVELOPE`, `NO_ANALYTICS` to the rest of the system?**
  _171 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.05539691604797259 - nodes in this community are weakly interconnected._
- **Why does `Entry` connect `Community 21` to `Community 0`, `Community 1`, `Community 2`, `Community 4`, `Community 5`, `Community 40`, `Community 11`, `Community 12`, `Community 13`, `Community 14`, `Community 15`, `Community 19`, `Community 24`, `Community 25`, `Community 26`, `Community 27`?**
  _High betweenness centrality (0.069) - this node is a cross-community bridge._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.07168458781362007 - nodes in this community are weakly interconnected._
- **Why does `Command` connect `Community 17` to `Community 5`, `Community 47`, `Community 48`, `Community 19`, `Community 20`, `Community 51`, `Community 24`, `Community 28`?**
  _High betweenness centrality (0.063) - this node is a cross-community bridge._