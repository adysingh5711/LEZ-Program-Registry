# Graph Report - lez-program-registry  (2026-11-15)

## Corpus Check
- 148 files · ~117,566 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 42 file(s) not represented in the graph (top: .qml 22, (none) 6, .toml 6)

## Summary
- 1602 nodes · 3782 edges · 77 communities (65 shown, 12 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 275 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Error Types and Enums
- CLI Config and Doctor
- Bench Actors
- Block Time Index
- FFI Bindings
- Local Index Cache
- Branch Tests
- Storage Append Store
- Doctor Diagnostics
- Demo Resolver
- Deploy and Build Scripts
- Effects Context
- CLI Commands
- Atomic Storage
- Limits and Checks
- SDK Storage
- IDL Fetch
- Verify and Image ID
- Manifest Actions
- Archive Command
- Disclosure Origins
- Module CMake Metadata
- Search Output
- Input Collections
- Decision Log ADRs
- Registry Messages
- UI Module Metadata
- Doctor Command
- Archive Build
- Record Encoding
- Verify CLI
- Scratch Store
- Control Blobs
- Core Module Contract
- Update Tests
- Event Types
- CI Workflow and SPEL
- Guest Reproducibility
- Rebuild Command
- Logos Module Wrapper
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
- Community 60
- Community 61
- Community 62
- Community 63
- Community 64
- Community 65
- Community 68
- Community 69
- Community 70
- Community 71
- Community 73
- Community 74
- Community 75
- Community 76

## God Nodes (most connected - your core abstractions)
1. `AccountId` - 78 edges
2. `Kind` - 42 edges
3. `Entry` - 42 edges
4. `Network` - 37 edges
5. `registry_core crate (registry logic)` - 37 edges
6. `BlobError` - 34 edges
7. `RegError` - 30 edges
8. `Blobs` - 30 edges
9. `Command` - 28 edges
10. `encode_record()` - 28 edges

## Surprising Connections (you probably didn't know these)
- `ADR-13 Registry header mutable until submission, then frozen` --rationale_for--> `Registry risc0 guest program (deployed)`  [INFERRED]
  docs/decisions.md → README.md
- `ADR-16 Public messages accepted at transaction root only` --rationale_for--> `Registry risc0 guest program (deployed)`  [INFERRED]
  docs/decisions.md → README.md
- `main()` --calls--> `entry_addr()`  [INFERRED]
  bench/src/main.rs → program/registry_core/src/handler.rs
- `main()` --calls--> `root_addr()`  [INFERRED]
  bench/src/main.rs → program/registry_core/src/handler.rs
- `run()` --calls--> `read_header()`  [INFERRED]
  cli/src/cmd/apply.rs → sdk/src/loader.rs

## Import Cycles
- 1-file cycle: `sdk/src/write.rs -> sdk/src/write.rs`
- 2-file cycle: `sdk/src/verify/mod.rs -> sdk/src/verify/source.rs -> sdk/src/verify/mod.rs`

## Hyperedges (group relationships)
- **CLAUDE.md orchestration and git rules** — claude_orchestrator_rule, claude_sequential_workers, claude_no_ai_attribution, claude_secrets_rule [INFERRED 0.75]
- **Deployer and third-party entry authorisation** — docs_design_deployer_entry, docs_design_third_party_entry, docs_decisions_adr_02_deployer_proof, registry_guest [INFERRED 0.75]
- **Verify rebuild and compare pipeline** — docs_verify_verdicts, docs_verify_local_mark, registry_guest, pins_env_builder_image, artifacts_image_id [INFERRED 0.75]
- **Reproducible guest build chain** — _github_workflows_guest, scripts_build_guest, artifacts_image_id, registry_guest, docs_decisions_adr_25_guest_workspace [INFERRED 0.75]
- **Trust label flow from resolveProgram to rendered badge** — modules_lez_registry_readme_resolveprogram, modules_lez_registry_ui_design_trust_label_component, modules_lez_registry_ui_design_no_ranking_rule, modules_lez_registry_ui_design_seal_rule [INFERRED 0.75]
- **Heraldic pattern set and seal** — modules_lez_registry_ui_qml_assets_chevrons, modules_lez_registry_ui_qml_assets_guilloche, modules_lez_registry_ui_qml_assets_lozenge_lattice, modules_lez_registry_ui_qml_assets_seal, modules_lez_registry_ui_design_pattern_placement_rule [EXTRACTED 1.00]
- **Verification flow across screens (IDL, verify command, verified badge, about page)** — docs_screenshots_02_entry_idl_available_verify_section, docs_screenshots_04_entry_verified_verified_match_badge, docs_screenshots_06_about_match_meaning, modules_lez_registry_ui_src_icons_registry_verified_badge_icon [INFERRED 0.75]

## Communities (77 total, 12 thin omitted)

### Community 0 - "Error Types and Enums"
Cohesion: 0.07
Nodes (52): Kind, Deployer, ThirdParty, tx_reason(), A, build(), cfg(), clock() (+44 more)

### Community 1 - "CLI Config and Doctor"
Cohesion: 0.06
Nodes (45): resolve(), MemChain, cached(), cfg(), Flaky, from_index(), list(), list_at() (+37 more)

### Community 2 - "Bench Actors"
Cohesion: 0.06
Nodes (34): BASE_FEE, Bench, ENVELOPE, fields(), main(), handle_message(), EntryFields, edge() (+26 more)

### Community 3 - "Block Time Index"
Cohesion: 0.05
Nodes (29): fields(), NOW, outcome_window_equals_first_hop_window(), register(), register_sets_window_on_first_hop_only(), stored_timestamps_are_the_signed_now_ms(), update_sets_window_on_first_hop_only(), window_does_not_overflow_near_u64_max() (+21 more)

### Community 4 - "FFI Bindings"
Cohesion: 0.09
Nodes (38): A, bad_arguments_are_errors_not_panics(), bad_method_and_bad_json(), call(), call_with(), cfg(), config_round_trips_and_refuses_unknown_keys(), dispatch() (+30 more)

### Community 5 - "Local Index Cache"
Cohesion: 0.10
Nodes (30): cache_path(), cfg(), chain_reset_rebuilds_the_index(), corrupt_cache_is_deleted_and_rebuilt(), Counting, entry(), File, finish() (+22 more)

### Community 6 - "Branch Tests"
Cohesion: 0.08
Nodes (36): A, account(), branch_append_bad_target(), branch_append_sender_is_not_the_author(), branch_apply_bad_patch_even_when_forwarded_unchecked(), branch_apply_bad_target_wrong_receiver(), branch_apply_not_author(), branch_handle_forged_internal_from_a_foreign_program_for_every_variant() (+28 more)

### Community 7 - "Storage Append Store"
Cohesion: 0.10
Nodes (39): Internal, Append, Apply, Place, Store, Entry, A, B (+31 more)

### Community 8 - "Doctor Diagnostics"
Cohesion: 0.10
Nodes (33): word(), builder_tag(), built_in(), BUILT_IN_IMAGE_ID, by(), chain_checks(), Check, checks() (+25 more)

### Community 9 - "Demo Resolver"
Cohesion: 0.08
Nodes (19): demo_resolves_fresh_with_idl(), describe(), IMAGE, main(), P, run(), Config, config_path_from() (+11 more)

### Community 10 - "Deploy and Build Scripts"
Cohesion: 0.08
Nodes (30): build-guest.sh script, chain_image_id(), deploy(), deploy(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, new(), deploy-fixture.sh script (+22 more)

### Community 11 - "Effects Context"
Cohesion: 0.13
Nodes (32): Ctx, Effects, append(), apply(), blank_account(), entry_addr(), handle(), limit_err() (+24 more)

### Community 12 - "CLI Commands"
Cohesion: 0.07
Nodes (28): Command, About, Apply, Build, Config, Doctor, Idl, List (+20 more)

### Community 13 - "Atomic Storage"
Cohesion: 0.09
Nodes (18): a_failed_start_is_held_and_not_retried_at_once(), a_node_that_is_down_is_started_once(), CALL, get_completes_without_any_done_event_and_waits_for_the_whole_file(), get_refuses_content_over_the_cap(), get_that_never_completes_is_unresolvable_timeout(), getidl_through_a_mocked_storage_module_is_available_and_a_timeout_is_unresolvable(), HOLD (+10 more)

### Community 14 - "Limits and Checks"
Cohesion: 0.12
Nodes (30): AUTHOR_LABEL, BIN, BUILDER, check_author_label(), check_build(), check_description(), check_idl_cid(), check_name() (+22 more)

### Community 15 - "SDK Storage"
Cohesion: 0.11
Nodes (20): row(), ADVERTISE, canonical_json(), CHUNK, idl_sha256(), MemBlobs, pin_entry(), Pinned (+12 more)

### Community 16 - "IDL Fetch"
Cohesion: 0.11
Nodes (23): blob_cache_dir(), depth_ok(), entry(), fetch_idl(), fetch_idl_at(), idl_available_and_cached_only_after_hash_matches(), idl_cached_copy_needs_no_storage(), idl_invalid_json_with_right_hash_is_a_parse_error() (+15 more)

### Community 17 - "Verify and Image ID"
Cohesion: 0.17
Nodes (22): image_id(), user_elf(), artifacts(), cfg(), entry(), good_build(), good_id(), MATCH_MEANS (+14 more)

### Community 18 - "Manifest Actions"
Cohesion: 0.15
Nodes (15): A, Action, Register, Update, UpToDate, Build, entry(), IMG (+7 more)

### Community 19 - "Archive Command"
Cohesion: 0.13
Nodes (16): ArchiveFlags, BuildFlags, effect_name(), EXIT_KEY, EXIT_NOT_APPLIED, fee_line(), id_arg(), IdlSource (+8 more)

### Community 20 - "Disclosure Origins"
Cohesion: 0.11
Nodes (21): origin(), announce(), DISCLOSURES, host_of(), VerifyError, SourceMismatch, SourceUnavailable, entry() (+13 more)

### Community 21 - "Module CMake Metadata"
Cohesion: 0.08
Nodes (27): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, codegen, lidl, rust (+19 more)

### Community 22 - "Search Output"
Cohesion: 0.22
Nodes (20): print_hits(), account(), acct(), AUTH, author_and_tag_filters(), by_author(), by_author_walks_prev_by_author(), cfg() (+12 more)

### Community 23 - "Input Collections"
Cohesion: 0.17
Nodes (14): Input, Internal, Public, AccountId, events(), events_deployer_register_emits_registered_on_the_slot_hop_only(), events_third_party_register_emits_registered_on_the_pda_hop_only(), events_update_emits_updated_with_the_new_revision_on_the_apply_hop_only() (+6 more)

### Community 24 - "Decision Log ADRs"
Cohesion: 0.18
Nodes (17): Modules workflow (modules.yml), Decision log (docs/decisions.md), Demo script guide (docs/demo.md), Design rationale (docs/design.md), Known limits of the registry, Enumeration by per-author, global and per-program linked lists, Trust boundaries table, Resolve a program from a Logos app (docs/integrate.md) (+9 more)

### Community 25 - "Registry Messages"
Cohesion: 0.15
Nodes (13): Msg, Register, Update, apply_patch(), Patch, apply_input(), entry(), expect_edge() (+5 more)

### Community 26 - "UI Module Metadata"
Cohesion: 0.09
Nodes (21): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, dependencies, description, display_name (+13 more)

### Community 27 - "Doctor Command"
Cohesion: 0.18
Nodes (11): run(), run(), load_config(), refresh(), Cmd, run(), Cmd, run() (+3 more)

### Community 28 - "Archive Build"
Cohesion: 0.25
Nodes (16): BuildConfig, archive(), archive_rebuilds_offline(), cfg(), cfg_for_registry(), collect(), deterministic_and_adds_vendor_config(), err() (+8 more)

### Community 29 - "Record Encoding"
Cohesion: 0.13
Nodes (17): encode_record(), LAYOUT, Root, State, Account, Root, ThirdParty, root_blob() (+9 more)

### Community 30 - "Verify CLI"
Cohesion: 0.17
Nodes (9): Cmd, paths(), print(), rerun(), run(), Cli, main(), net_flags_opt_in_then_offline_wins() (+1 more)

### Community 31 - "Scratch Store"
Cohesion: 0.14
Nodes (4): Scratch, &'static ModuleBlobs<N>, BlobError, NotConfigured

### Community 32 - "Control Blobs"
Cohesion: 0.27
Nodes (6): Unresolvable, CtlBlobs, path_str(), storage_local_node_roundtrip(), tmp_name(), TmpFile

### Community 33 - "Core Module Contract"
Cohesion: 0.15
Nodes (12): lez_registry Core Module README, Read-only core module contract (ten methods), resolveProgram trust label, LEZ Program Registry UI design direction, Cormorant Garamond serif type, Theme.qml design tokens, TrustLabel component, chevrons.svg header pattern (+4 more)

### Community 34 - "Update Tests"
Cohesion: 0.28
Nodes (15): A, apply_needs_an_existing_entry_and_a_registry_sender(), author_updates_deployer_entry(), author_updates_third_party_entry(), B, bad_patch_is_refused_at_the_author_hop_and_changes_nothing(), bump(), entry_at() (+7 more)

### Community 35 - "Event Types"
Cohesion: 0.16
Nodes (11): Event, NAMESPACE, Registered, .NAME, RegistryEvent, .NAME, selector(), Updated (+3 more)

### Community 36 - "CI Workflow and SPEL"
Cohesion: 0.16
Nodes (9): CI workflow (ci.yml), SPEL framework choice (hybrid: stock SPEL for IDL only), Network uses (docs/network-uses.md), LEZ v0.4.0-rc3 pin, gen(), check-idl.sh script, check-no-telemetry.sh script, check() (+1 more)

### Community 37 - "Guest Reproducibility"
Cohesion: 0.19
Nodes (10): Guest reproducibility workflow (guest.yml), Registry image ID (artifacts/image_id.txt), Local standalone sequencer LEZ v0.4.0-rc3, Per-machine program account ID file (.lez/local/registry_id), Cycle counts (docs/cycles.md), Fee estimate formula (cycles plus wire bytes times 8), Deployer entry (proved by is_authorized on program account), Third-party entry (PDA per program and author) (+2 more)

### Community 38 - "Rebuild Command"
Cohesion: 0.34
Nodes (10): builder_tag(), check_lock(), docker_ok(), err(), find_docker(), locked_needs_current_lock_and_out_must_be_empty(), rebuild(), rebuild_with() (+2 more)

### Community 40 - "Community 40"
Cohesion: 0.22
Nodes (11): Action, Set, Show, Trust, Untrust, id_arg(), KEYS, print_show() (+3 more)

### Community 41 - "Community 41"
Cohesion: 0.18
Nodes (5): Borrowed prior-art ideas (ADR-16 to ADR-24), Timestamp validity window (no clock program), lez-registry CLI, registry_core crate (registry logic), registry_sdk crate (Rust client SDK)

### Community 42 - "Community 42"
Cohesion: 0.20
Nodes (8): A, fields(), happy_path(), internal_from_wrong_actor_is_forged(), P, register(), root_call_with_internal_is_forged(), second_deployer_entry_is_slot_taken()

### Community 43 - "Community 43"
Cohesion: 0.24
Nodes (4): NO_ANALYTICS, run(), main(), read_manifest()

### Community 44 - "Community 44"
Cohesion: 0.17
Nodes (5): id(), run(), cases(), id(), pda_equals_lez_for_public_pda()

### Community 45 - "Community 45"
Cohesion: 0.22
Nodes (11): arch(), fail(), j(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, LOGOSCTL_CONFIG_DIR, cli-smoke.sh script, step() (+3 more)

### Community 46 - "Community 46"
Cohesion: 0.23
Nodes (9): guide(), j(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, LOGOSCTL_CONFIG_DIR, verify-guide.sh script, wallet(), XDG_CACHE_HOME (+1 more)

### Community 47 - "Community 47"
Cohesion: 0.47
Nodes (3): down(), ModuleBlobs<N>, truthy()

### Community 48 - "Community 48"
Cohesion: 0.23
Nodes (7): decode_record(), DecodeError, Empty, Malformed, UnsupportedLayout, WrongTag, VARIANTS

### Community 49 - "Community 49"
Cohesion: 0.26
Nodes (10): f_entry(), j(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, LOGOSCTL_CONFIG_DIR, mcall(), e2e-local.sh script, wallet() (+2 more)

### Community 50 - "Community 50"
Cohesion: 0.29
Nodes (9): assert_eq(), assert_fails(), assert_match(), assert_no_match(), bad(), e2e_close(), e2e_exit(), lib.sh script (+1 more)

### Community 51 - "Community 51"
Cohesion: 0.42
Nodes (5): aid(), build(), entry(), kind(), state()

### Community 52 - "Community 52"
Cohesion: 0.25
Nodes (6): artifacts(), deployed_elf_equals_the_artifact(), image_id_of_the_committed_artifact(), deployer_third_party_register_update_and_not_author(), entry_revision(), fields()

### Community 53 - "Community 53"
Cohesion: 0.29
Nodes (6): e2e workflow (e2e.yml), pins.conf (version pins), risc0 builder image r0.1.91.1, have(), need(), demo.sh script

### Community 54 - "Community 54"
Cohesion: 0.29
Nodes (4): Cmd, run(), Cmd, run()

### Community 55 - "Community 55"
Cohesion: 0.27
Nodes (6): quote_json(), source_json(), source_text(), Cmd, idl_status(), run()

### Community 56 - "Community 56"
Cohesion: 0.22
Nodes (8): Status chips (Deployer, Verified match, IDL available), Verified match badge and rebuild provenance (screenshot 04), Opt-in network toggles (Git forge, crates.io, builder image), all off by default except crates.io, Settings page (endpoints, optional network use, trusted publishers) (screenshot 05), Trusted publishers list stored locally in config file, About page: privacy, match meaning, register/update CLI commands (screenshot 06), Verified match concept (rebuild from source equals loader image ID), Registry verified-badge icon (gold checkmark in diamond rosette)

### Community 57 - "Community 57"
Cohesion: 0.31
Nodes (4): changed(), Cmd, run(), error_tx_reason_maps_guest_panics()

### Community 59 - "Community 59"
Cohesion: 0.39
Nodes (8): lez-registry, lez_registry, registry, registry_bench, registry_core, registry_ffi, registry_program_tests, registry_sdk

### Community 60 - "Community 60"
Cohesion: 0.36
Nodes (6): Action, Check, Get, Push, read(), run()

### Community 61 - "Community 61"
Cohesion: 0.29
Nodes (7): rebuild_error(), Verdict, BuildFailed, Match, Mismatch, SourceUnavailable, Stale

### Community 63 - "Community 63"
Cohesion: 0.33
Nodes (5): check(), HOME, load.sh script, XDG_CACHE_HOME, XDG_CONFIG_HOME

### Community 64 - "Community 64"
Cohesion: 0.62
Nodes (5): finds_build_scripts_and_proc_macros(), manifest(), put(), Scan, walk()

### Community 65 - "Community 65"
Cohesion: 0.40
Nodes (4): Optional network uses and their off switches, Make your program verifiable (docs/verify.md), Local verification mark (claim hash), Verify verdicts (Match, Mismatch, Stale, BuildFailed, SourceUnavailable)

### Community 68 - "Community 68"
Cohesion: 0.40
Nodes (5): Program detail pane with IDL available (screenshot 02), Interface (IDL) JSON viewer with Show full IDL control, Verify this program section with copy-command CLI hint, IDL unavailable placeholder state (screenshot 03), Third-party entry (description by another author, not an endorsement)

### Community 69 - "Community 69"
Cohesion: 0.67
Nodes (4): Builder Dockerfile template, lez-registry build command, BUILDER_TAG in pins.conf, Builder README

## Knowledge Gaps
- **231 isolated node(s):** `BASE_FEE`, `ENVELOPE`, `NO_ANALYTICS`, `Show`, `Set` (+226 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 413 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **12 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `registry_core crate (registry logic)` connect `Community 41` to `Error Types and Enums`, `CLI Config and Doctor`, `Bench Actors`, `Block Time Index`, `FFI Bindings`, `Local Index Cache`, `Branch Tests`, `Storage Append Store`, `Demo Resolver`, `IDL Fetch`, `Verify and Image ID`, `Manifest Actions`, `Archive Command`, `Disclosure Origins`, `Search Output`, `Input Collections`, `Decision Log ADRs`, `Registry Messages`, `Record Encoding`, `Update Tests`, `Guest Reproducibility`, `Community 42`, `Community 44`, `Community 51`, `Community 52`, `Community 57`?**
  _High betweenness centrality (0.263) - this node is a cross-community bridge._
- **Are the 14 inferred relationships involving `AccountId` (e.g. with `entry()` and `plant()`) actually correct?**
  _`AccountId` has 14 INFERRED edges - model-reasoned connections that need verification._
- **What connects `BASE_FEE`, `ENVELOPE`, `NO_ANALYTICS` to the rest of the system?**
  _231 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Error Types and Enums` be split into smaller, more focused modules?**
  _Cohesion score 0.07375844842785777 - nodes in this community are weakly interconnected._
- **Why does `README (LEZ Program Registry)` connect `Decision Log ADRs` to `Community 65`, `CI Workflow and SPEL`, `Guest Reproducibility`, `Community 41`, `Community 53`?**
  _High betweenness centrality (0.136) - this node is a cross-community bridge._
- **Should `CLI Config and Doctor` be split into smaller, more focused modules?**
  _Cohesion score 0.0645045045045045 - nodes in this community are weakly interconnected._
- **Why does `registry_sdk crate (Rust client SDK)` connect `Community 41` to `CI Workflow and SPEL`, `FFI Bindings`, `Community 40`, `Demo Resolver`, `Archive Command`, `Community 52`, `Community 53`, `Community 54`, `Community 55`, `Decision Log ADRs`, `Community 57`, `Community 58`, `Doctor Command`, `Community 60`, `Verify CLI`?**
  _High betweenness centrality (0.082) - this node is a cross-community bridge._