# Graph Report - lez-program-registry  (2026-11-15)

## Corpus Check
- 37 files · ~97,209 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1518 nodes · 3552 edges · 73 communities (52 shown, 21 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 217 edges (avg confidence: 0.84)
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
- Community 54
- Community 55
- Community 56
- Community 57
- Community 59
- Community 60
- Community 61
- Community 63
- Community 64
- Community 65
- Community 66
- Community 67
- Community 68
- Community 69
- Community 70

## God Nodes (most connected - your core abstractions)
1. `AccountId` - 73 edges
2. `Kind` - 39 edges
3. `Entry` - 38 edges
4. `Network` - 37 edges
5. `RegError` - 30 edges
6. `Command` - 28 edges
7. `entry()` - 26 edges
8. `encode_record()` - 24 edges
9. `verify_with()` - 23 edges
10. `Input` - 22 edges

## Surprising Connections (you probably didn't know these)
- `kind_name()` --references--> `Kind`  [EXTRACTED]
  cli/src/cmd/mod.rs → program/registry_core/src/records.rs
- `fee_line()` --references--> `Quote`  [EXTRACTED]
  cli/src/cmd/mod.rs → sdk/src/write.rs
- `entry()` --references--> `AccountId`  [INFERRED]
  sdk/src/idl.rs → program/registry_core/src/records.rs
- `entry()` --references--> `AccountId`  [INFERRED]
  sdk/src/manifest.rs → program/registry_core/src/records.rs
- `entry()` --references--> `AccountId`  [INFERRED]
  sdk/src/marks.rs → program/registry_core/src/records.rs

## Import Cycles
- 1-file cycle: `sdk/src/write.rs -> sdk/src/write.rs`

## Hyperedges (group relationships)
- **lez_registry method surface (resolve, IDL, local mark)** — modules_lez_registry_readme, modules_lez_registry_readme_resolveprogram, modules_lez_registry_readme_getidl, modules_lez_registry_readme_localmark, modules_lez_registry_readme_setlocalmark [EXTRACTED 1.00]
- **Trust label chain from ADR-24 through resolveProgram to TrustLabel** — docs_decisions_adr_24, modules_lez_registry_readme_resolveprogram, modules_lez_registry_ui_design_trustlabel [EXTRACTED 1.00]
- **CLAUDE.md orchestration and git rules** — claude_orchestrator_rule, claude_sequential_workers, claude_no_ai_attribution, claude_secrets_rule [INFERRED 0.75]
- **Linux and macOS portable build verified in CI** — docs_platforms_linux, docs_platforms_macos, github_workflows_modules_lgx, docs_decisions_adr_22 [INFERRED 0.75]
- **Entry detail states for the counter program** — docs_screenshots_02_entry_idl_available, docs_screenshots_03_entry_idl_unavailable, docs_screenshots_04_entry_verified [INFERRED 0.85]
- **Verification surfaces: match, CLI command and about-page meaning** — docs_screenshots_04_entry_verified_verified_match, docs_screenshots_04_entry_verified_lez_registry_verify_cli, docs_screenshots_06_about [INFERRED 0.85]
- **Royal gold decorative asset family (shared #CBA860 stroke)** — modules_lez_registry_ui_qml_assets_chevrons, modules_lez_registry_ui_qml_assets_guilloche, modules_lez_registry_ui_qml_assets_lozenge_lattice, modules_lez_registry_ui_qml_assets_seal, modules_lez_registry_ui_src_icons_registry [INFERRED 0.95]

## Communities (73 total, 21 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.08
Nodes (50): Kind, Deployer, ThirdParty, tx_reason(), A, build(), cfg(), clock() (+42 more)

### Community 1 - "Community 1"
Cohesion: 0.05
Nodes (54): Command, About, Apply, Build, Config, Doctor, Idl, List (+46 more)

### Community 2 - "Community 2"
Cohesion: 0.06
Nodes (25): a_failed_start_is_held_and_not_retried_at_once(), a_node_that_is_down_is_started_once(), CALL, down(), Events, get_refuses_content_over_the_cap(), get_returns_the_downloaded_bytes(), get_without_the_done_event_is_unresolvable_timeout() (+17 more)

### Community 3 - "Community 3"
Cohesion: 0.07
Nodes (42): cached(), cfg(), Flaky, from_index(), list(), list_at(), now(), offline_does_not_hide_decode_errors() (+34 more)

### Community 4 - "Community 4"
Cohesion: 0.07
Nodes (48): decode_header(), decode_segment(), deployed_elf_walks_the_chain(), encode_header(), Header, header_round_trip_and_rejects(), LOADER_ID, MAX_PROGRAM_SEGMENTS (+40 more)

### Community 5 - "Community 5"
Cohesion: 0.07
Nodes (37): Config, config_path(), config_path_from(), defaults_deny_everything(), deserialize(), id_text(), local_profile_reads_registry_id(), LOCAL_SEQUENCER (+29 more)

### Community 6 - "Community 6"
Cohesion: 0.05
Nodes (21): Chain, ChainError, mem_chain_state_send_wait(), MemChain, reads_loader_header_from_local_stack(), rpc_chain_rejects_bad_url_and_reports_dead_node(), rpc_err(), RpcChain (+13 more)

### Community 7 - "Community 7"
Cohesion: 0.08
Nodes (39): A, bad_arguments_are_errors_not_panics(), bad_method_and_bad_json(), call(), call_with(), cfg(), config_round_trips_and_refuses_unknown_keys(), dispatch() (+31 more)

### Community 8 - "Community 8"
Cohesion: 0.09
Nodes (28): row(), ADVERTISE, BlobError, NotConfigured, Unresolvable, canonical_json(), CHUNK, CtlBlobs (+20 more)

### Community 9 - "Community 9"
Cohesion: 0.08
Nodes (36): A, account(), branch_append_bad_target(), branch_append_sender_is_not_the_author(), branch_apply_bad_patch_even_when_forwarded_unchecked(), branch_apply_bad_target_wrong_receiver(), branch_apply_not_author(), branch_handle_forged_internal_from_a_foreign_program_for_every_variant() (+28 more)

### Community 10 - "Community 10"
Cohesion: 0.12
Nodes (30): cache_path(), cfg(), chain_reset_rebuilds_the_index(), corrupt_cache_is_deleted_and_rebuilt(), Counting, entry(), File, finish() (+22 more)

### Community 11 - "Community 11"
Cohesion: 0.09
Nodes (31): word(), fields(), NOW, outcome_window_equals_first_hop_window(), register(), register_sets_window_on_first_hop_only(), stored_timestamps_are_the_signed_now_ms(), update_sets_window_on_first_hop_only() (+23 more)

### Community 12 - "Community 12"
Cohesion: 0.13
Nodes (30): Ctx, Effects, Event, append(), apply(), entry_addr(), handle(), limit_err() (+22 more)

### Community 13 - "Community 13"
Cohesion: 0.12
Nodes (30): AUTHOR_LABEL, BIN, BUILDER, check_author_label(), check_build(), check_description(), check_idl_cid(), check_name() (+22 more)

### Community 14 - "Community 14"
Cohesion: 0.11
Nodes (23): blob_cache_dir(), depth_ok(), entry(), fetch_idl(), fetch_idl_at(), idl_available_and_cached_only_after_hash_matches(), idl_cached_copy_needs_no_storage(), idl_invalid_json_with_right_hash_is_a_parse_error() (+15 more)

### Community 15 - "Community 15"
Cohesion: 0.10
Nodes (24): build-guest.sh script, chain_image_id(), deploy(), deploy(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, new(), deploy-fixture.sh script (+16 more)

### Community 16 - "Community 16"
Cohesion: 0.13
Nodes (18): ArchiveFlags, BuildFlags, effect_name(), EXIT_KEY, EXIT_NOT_APPLIED, fee_line(), id_arg(), IdlSource (+10 more)

### Community 17 - "Community 17"
Cohesion: 0.10
Nodes (18): Decision log, Platform support, Linux x86_64 platform state, macOS Apple silicon platform state, Windows platform state (not built), modules CI workflow, lgx build job (linux-amd64, macos-arm64), lez_registry CMakeLists (+10 more)

### Community 18 - "Community 18"
Cohesion: 0.15
Nodes (15): A, Action, Register, Update, UpToDate, Build, entry(), IMG (+7 more)

### Community 19 - "Community 19"
Cohesion: 0.11
Nodes (21): origin(), announce(), DISCLOSURES, host_of(), VerifyError, SourceMismatch, SourceUnavailable, entry() (+13 more)

### Community 20 - "Community 20"
Cohesion: 0.08
Nodes (27): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, codegen, lidl, rust (+19 more)

### Community 21 - "Community 21"
Cohesion: 0.12
Nodes (17): Internal, Append, Apply, Place, Store, Msg, Register, Update (+9 more)

### Community 22 - "Community 22"
Cohesion: 0.22
Nodes (20): print_hits(), account(), acct(), AUTH, author_and_tag_filters(), by_author(), by_author_walks_prev_by_author(), cfg() (+12 more)

### Community 23 - "Community 23"
Cohesion: 0.16
Nodes (12): Cmd, paths(), print(), rerun(), run(), Cli, main(), net_flags_opt_in_then_offline_wins() (+4 more)

### Community 24 - "Community 24"
Cohesion: 0.09
Nodes (21): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, dependencies, description, display_name (+13 more)

### Community 25 - "Community 25"
Cohesion: 0.13
Nodes (19): encode_record(), blank_account(), read_account(), AccountRecord, LAYOUT, Root, State, Account (+11 more)

### Community 26 - "Community 26"
Cohesion: 0.30
Nodes (16): A, account(), B, C, deployer_register_ok(), deployer_register_without_program_key_fails(), fields(), P (+8 more)

### Community 27 - "Community 27"
Cohesion: 0.21
Nodes (14): Entry, A, B, entry_at(), fields(), P, pointers_chain_across_mixed_kinds(), Q (+6 more)

### Community 28 - "Community 28"
Cohesion: 0.28
Nodes (15): A, apply_needs_an_existing_entry_and_a_registry_sender(), author_updates_deployer_entry(), author_updates_third_party_entry(), B, bad_patch_is_refused_at_the_author_hop_and_changes_nothing(), bump(), entry_at() (+7 more)

### Community 29 - "Community 29"
Cohesion: 0.22
Nodes (7): AccountId, ROOT_SEED, TP_SEED, Chain, id(), Outcome, write_declared_actors_per_kind()

### Community 31 - "Community 31"
Cohesion: 0.18
Nodes (5): Cmd, run(), Cmd, run(), error_tx_reason_maps_guest_panics()

### Community 33 - "Community 33"
Cohesion: 0.18
Nodes (12): arch(), fail(), j(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, LOGOSCTL, LOGOSCTL_CONFIG_DIR, cli-smoke.sh script (+4 more)

### Community 34 - "Community 34"
Cohesion: 0.23
Nodes (11): Input, Internal, Public, apply_input(), events(), events_deployer_register_emits_registered_on_the_slot_hop_only(), events_third_party_register_emits_registered_on_the_pda_hop_only(), events_update_emits_updated_with_the_new_revision_on_the_apply_hop_only() (+3 more)

### Community 35 - "Community 35"
Cohesion: 0.29
Nodes (4): Hop, lid(), rid(), Runner

### Community 36 - "Community 36"
Cohesion: 0.18
Nodes (11): Registry image ID file (artifacts/image_id.txt), Builder Dockerfile template, lez-registry build command, BUILDER_TAG in pins.env, Builder README, Local standalone sequencer LEZ v0.4.0-rc3, Per-machine program account ID file (.lez/local/registry_id), Cycle counts report (+3 more)

### Community 37 - "Community 37"
Cohesion: 0.20
Nodes (4): Cmd, run(), run(), run()

### Community 38 - "Community 38"
Cohesion: 0.16
Nodes (5): id(), run(), cases(), id(), pda_equals_lez_for_public_pda()

### Community 39 - "Community 39"
Cohesion: 0.20
Nodes (8): A, fields(), happy_path(), internal_from_wrong_actor_is_forged(), P, register(), root_call_with_internal_is_forged(), second_deployer_entry_is_slot_taken()

### Community 40 - "Community 40"
Cohesion: 0.21
Nodes (7): decode_record(), DecodeError, Empty, Malformed, UnsupportedLayout, WrongTag, VARIANTS

### Community 41 - "Community 41"
Cohesion: 0.24
Nodes (11): Action, Set, Show, Trust, Untrust, id_arg(), KEYS, print_show() (+3 more)

### Community 42 - "Community 42"
Cohesion: 0.26
Nodes (4): Cmd, run(), main(), read_manifest()

### Community 43 - "Community 43"
Cohesion: 0.18
Nodes (9): Entry detail: IDL available, IDL interface view, Entry detail: IDL unavailable, IDL unavailable state, Entry detail: verified match, lez-registry verify CLI, Settings screen, Trusted publishers list (+1 more)

### Community 44 - "Community 44"
Cohesion: 0.24
Nodes (6): BASE_FEE, Bench, ENVELOPE, fields(), main(), EntryFields

### Community 45 - "Community 45"
Cohesion: 0.24
Nodes (8): NAMESPACE, Registered, .NAME, RegistryEvent, .NAME, selector(), Updated, .NAME

### Community 46 - "Community 46"
Cohesion: 0.42
Nodes (5): aid(), build(), entry(), kind(), state()

### Community 47 - "Community 47"
Cohesion: 0.27
Nodes (6): quote_json(), source_json(), source_text(), Cmd, idl_status(), run()

### Community 48 - "Community 48"
Cohesion: 0.31
Nodes (6): Action, Check, Get, Push, read(), run()

### Community 49 - "Community 49"
Cohesion: 0.36
Nodes (6): edge(), fields(), limits_limit_is_bytes_not_chars(), limits_required_fields(), limits_string_boundaries(), limits_tags()

### Community 51 - "Community 51"
Cohesion: 0.33
Nodes (5): check(), HOME, load.sh script, XDG_CACHE_HOME, XDG_CONFIG_HOME

### Community 52 - "Community 52"
Cohesion: 0.48
Nodes (7): lez-registry, registry, registry_bench, registry_core, registry_ffi, registry_program_tests, registry_sdk

### Community 54 - "Community 54"
Cohesion: 0.67
Nodes (5): call(), LOGOSCTL_CONFIG_DIR, running(), storage-local.sh script, up()

### Community 56 - "Community 56"
Cohesion: 0.70
Nodes (3): changed(), Cmd, run()

## Knowledge Gaps
- **222 isolated node(s):** `EXIT_KEY`, `EXIT_NOT_APPLIED`, `Register`, `Update`, `Deployer` (+217 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 400 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **21 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AccountId` connect `Community 29` to `Community 0`, `Community 3`, `Community 4`, `Community 5`, `Community 8`, `Community 9`, `Community 10`, `Community 11`, `Community 12`, `Community 14`, `Community 18`, `Community 19`, `Community 21`, `Community 22`, `Community 25`, `Community 27`, `Community 28`, `Community 34`, `Community 38`, `Community 39`, `Community 45`, `Community 46`?**
  _High betweenness centrality (0.053) - this node is a cross-community bridge._
- **Are the 9 inferred relationships involving `AccountId` (e.g. with `entry()` and `entry()`) actually correct?**
  _`AccountId` has 9 INFERRED edges - model-reasoned connections that need verification._
- **What connects `EXIT_KEY`, `EXIT_NOT_APPLIED`, `Register` to the rest of the system?**
  _222 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.0824561403508772 - nodes in this community are weakly interconnected._
- **Why does `Command` connect `Community 1` to `Community 8`, `Community 19`, `Community 5`, `Community 23`?**
  _High betweenness centrality (0.039) - this node is a cross-community bridge._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.05251141552511415 - nodes in this community are weakly interconnected._
- **Why does `Entry` connect `Community 27` to `Community 0`, `Community 1`, `Community 4`, `Community 5`, `Community 8`, `Community 10`, `Community 12`, `Community 14`, `Community 18`, `Community 19`, `Community 21`, `Community 22`, `Community 25`, `Community 28`, `Community 29`?**
  _High betweenness centrality (0.037) - this node is a cross-community bridge._