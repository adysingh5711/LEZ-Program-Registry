# Graph Report - lez-program-registry  (2026-11-15)

## Corpus Check
- 19 files · ~207,523 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1927 nodes · 4266 edges · 139 communities (83 shown, 56 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 222 edges (avg confidence: 0.82)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Storage Append Store
- CLI Commands
- Disclosure Origins
- FFI Bindings
- Demo Resolver
- Decision Log ADRs
- Branch Tests
- Effects Context
- Deploy and Build Scripts
- Atomic Storage
- Local Index Cache
- Local Index Cache
- Block Time Index
- Community 13
- Limits and Checks
- Bench Actors
- Archive Command
- IDL Fetch
- CLI Config and Doctor
- SDK Storage
- Bench Actors
- Manifest Actions
- Doctor Diagnostics
- Module CMake Metadata
- Search Output
- Record Encoding
- Event Types
- Block Time Index
- SDK Storage
- Community 29
- UI Module Metadata
- CLI Config and Doctor
- Doctor Diagnostics
- Community 33
- CLI Config and Doctor
- Error Types and Enums
- Community 36
- Error Types and Enums
- Error Types and Enums
- Verify CLI
- CI Workflow and SPEL
- Update Tests
- Community 56
- Storage Append Store
- Community 44
- Logos Module Wrapper
- Error Types and Enums
- Community 57
- Community 44
- Community 43
- Community 40
- Verify CLI
- Community 42
- Community 53
- Local Index Cache
- Community 47
- Input Collections
- Community 57
- Community 58
- Community 51
- Bench Actors
- Block Time Index
- Community 54
- Record Encoding
- Input Collections
- Community 65
- Community 60
- Community 67
- Registry Messages
- Guest Reproducibility
- Community 59
- Scratch Store
- Community 73
- Community 74
- Community 75
- Doctor Command
- Community 62
- Error Types and Enums
- Community 79
- Community 56
- Community 81
- Community 83
- Community 85
- Community 86
- Community 87
- CI Workflow and SPEL
- Input Collections
- Core Module Contract
- Community 71
- CI Workflow and SPEL
- Community 93
- Community 94
- Community 95
- Community 96
- Community 97
- Community 98
- Community 73
- Community 74
- Community 102
- Community 106
- Community 108
- Community 110
- Core Module Contract
- Core Module Contract
- Community 56
- Community 76
- Community 121
- Community 138

## God Nodes (most connected - your core abstractions)
1. `AccountId` - 58 edges
2. `SdkError` - 51 edges
3. `Chain` - 38 edges
4. `Kind` - 37 edges
5. `BlobError` - 34 edges
6. `Network` - 31 edges
7. `RegError` - 30 edges
8. `MemChain` - 29 edges
9. `Blobs` - 26 edges
10. `entry()` - 26 edges

## Surprising Connections (you probably didn't know these)
- `Verify command for mismatch entry` --references--> `lez-registry CLI`  [INFERRED]
  docs/screenshots/07-entry-mismatch.png → README.md
- `Register and update command templates` --references--> `lez-registry CLI`  [INFERRED]
  docs/screenshots/06-about.png → README.md
- `label.verdict local verdict` --semantically_similar_to--> `On-file wording for cache answers`  [INFERRED] [semantically similar]
  docs/integrate.md → modules/lez_registry_ui/DESIGN.md
- `Verify command with copy button` --references--> `lez-registry CLI`  [EXTRACTED]
  docs/screenshots/04-entry-verified.png → README.md
- `QML implementation rules` --conceptually_related_to--> `Resolve.qml sample and integration module`  [INFERRED]
  modules/lez_registry_ui/DESIGN.md → docs/integrate.md

## Import Cycles
- 1-file cycle: `sdk/src/write.rs -> sdk/src/write.rs`

## Hyperedges (group relationships)
- **Basecamp Program Registry screens** — docs_screenshots_basecamp_list_program_registry_app, docs_screenshots_basecamp_list_screen, docs_screenshots_basecamp_entry_source_unavailable_screen, docs_screenshots_basecamp_error_screen, docs_screenshots_basecamp_third_party_screen [EXTRACTED 1.00]
- **CI and release workflow jobs** — _github_workflows_ci_workflow, _github_workflows_e2e_workflow, _github_workflows_guest_image_id_job, _github_workflows_modules_lgx_job [EXTRACTED 1.00]
- **Registry browse flow: search, filter, pick an entry** — docs_screenshots_01_search_searchbar, docs_screenshots_01_search_scope_toggle, docs_screenshots_01_search_filter_chips, docs_screenshots_01_search_entry_list, docs_screenshots_01_search_status_badges [EXTRACTED 1.00]
- **Resolve-a-program integration paths** — docs_integrate_resolve_program, docs_integrate_core_module_dependency, docs_integrate_qml_resolve_sample, docs_integrate_c_abi [EXTRACTED 1.00]
- **Six trust states of a local verify result** — docs_verify_trust_states, docs_integrate_local_verdict, docs_decisions_adr_26, docs_sdk_trust_state [EXTRACTED 1.00]
- **Six trust seal states rendered as one shape family** — docs_screenshots_trust_seals_grey_verified_match, docs_screenshots_trust_seals_grey_does_not_match, docs_screenshots_trust_seals_grey_stale, docs_screenshots_trust_seals_grey_build_failed, docs_screenshots_trust_seals_grey_source_unavailable, docs_screenshots_trust_seals_grey_not_verified_on_this_machine [EXTRACTED 1.00]
- **Registry read failure recovery path** — docs_screenshots_basecamp_error_sequencer_unreachable, docs_screenshots_basecamp_error_retry_open_settings, docs_screenshots_basecamp_list_refresh_from_chain [INFERRED 0.75]
- **CLAUDE.md orchestration and git rules** — claude_orchestrator_rule, claude_sequential_workers, claude_no_ai_attribution, claude_secrets_rule [INFERRED 0.75]
- **Provenance and verification: verify card, command, build and registration** — docs_screenshots_02_entry_idl_available_verify_card, docs_screenshots_02_entry_idl_available_verify_command, docs_screenshots_02_entry_idl_available_source_build, docs_screenshots_03_entry_idl_unavailable_registration [INFERRED 0.75]
- **Verification trust model explanation** — docs_screenshots_06_about_privacy, docs_screenshots_06_about_match_meaning, docs_screenshots_06_about_verified_mark_concept, docs_screenshots_06_about_read_only_concept, docs_screenshots_06_about_badge [INFERRED 0.75]
- **Colour layered over shape for each seal outcome** — docs_screenshots_trust_seals_trust_seal_sheet, docs_screenshots_trust_seals_trust_seal_palette, docs_screenshots_trust_seals_grey_verified_match, docs_screenshots_trust_seals_grey_does_not_match, docs_screenshots_trust_seals_grey_stale [INFERRED 0.75]
- **Verification state vocabulary across Basecamp screens** — docs_screenshots_basecamp_list_verification_badges, docs_screenshots_basecamp_entry_source_unavailable_state, docs_screenshots_basecamp_third_party_does_not_match_state [INFERRED 0.85]
- **Interface (IDL) states: available or unavailable** — docs_screenshots_02_entry_idl_available_idl_panel, docs_screenshots_03_entry_idl_unavailable_idl_error [INFERRED 0.85]
- **Entry detail pane layout** — docs_screenshots_04_entry_verified_verified_card, docs_screenshots_04_entry_verified_described_by, docs_screenshots_04_entry_verified_freshness, docs_screenshots_04_entry_verified_verify_command, docs_screenshots_04_entry_verified_idl_panel, docs_screenshots_04_entry_verified_source_build [INFERRED 0.85]
- **Settings page sections** — docs_screenshots_05_settings_endpoints, docs_screenshots_05_settings_network_toggles, docs_screenshots_05_settings_trusted_publishers, docs_screenshots_05_settings_config_path, docs_screenshots_05_settings_save_controls [INFERRED 0.85]
- **Six-verdict vocabulary shared across docs and UI** — readme_trust_marks, docs_integrate_local_verdict, docs_integrate_list_row_verdict, modules_lez_registry_ui_six_verdicts, modules_lez_registry_ui_trust_label [INFERRED 0.85]
- **Design system layers: tokens, components, screens** — modules_lez_registry_ui_design_tokens, modules_lez_registry_ui_components, modules_lez_registry_ui_trust_label, modules_lez_registry_ui_screens [INFERRED 0.85]

## Communities (139 total, 56 thin omitted)

### Community 0 - "Storage Append Store"
Cohesion: 0.05
Nodes (78): Cmd, freshness(), idl_status(), local_json(), local_json_keeps_local_mark_match_only_and_adds_verdict_and_result(), mark(), run(), cfg() (+70 more)

### Community 1 - "CLI Commands"
Cohesion: 0.05
Nodes (55): Command, About, Apply, Build, Config, Doctor, Idl, List (+47 more)

### Community 2 - "Disclosure Origins"
Cohesion: 0.06
Nodes (50): origin(), announce(), DISCLOSURES, artifacts(), cfg(), entry(), good_build(), good_id() (+42 more)

### Community 3 - "FFI Bindings"
Cohesion: 0.07
Nodes (47): A, a_row_without_a_verdict_has_no_key(), bad_arguments_are_errors_not_panics(), bad_method_and_bad_json(), call(), call_with(), cfg(), config_round_trips_and_refuses_unknown_keys() (+39 more)

### Community 4 - "Demo Resolver"
Cohesion: 0.06
Nodes (28): demo_resolves_fresh_with_idl(), describe(), IMAGE, main(), P, run(), Config, config_path() (+20 more)

### Community 5 - "Decision Log ADRs"
Cohesion: 0.07
Nodes (37): Demo script guide (docs/demo.md), guide(), j(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, LOGOSCTL_CONFIG_DIR, verify-guide.sh script, wallet() (+29 more)

### Community 6 - "Branch Tests"
Cohesion: 0.08
Nodes (36): A, account(), branch_append_bad_target(), branch_append_sender_is_not_the_author(), branch_apply_bad_patch_even_when_forwarded_unchecked(), branch_apply_bad_target_wrong_receiver(), branch_apply_not_author(), branch_handle_forged_internal_from_a_foreign_program_for_every_variant() (+28 more)

### Community 7 - "Effects Context"
Cohesion: 0.11
Nodes (31): Ctx, Effects, append(), apply(), blank_account(), entry_addr(), handle(), limit_err() (+23 more)

### Community 8 - "Deploy and Build Scripts"
Cohesion: 0.08
Nodes (30): build-guest.sh script, chain_image_id(), deploy(), deploy(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, new(), deploy-fixture.sh script (+22 more)

### Community 9 - "Atomic Storage"
Cohesion: 0.08
Nodes (18): a_failed_start_is_held_and_not_retried_at_once(), a_node_that_is_down_is_started_once(), CALL, get_completes_without_any_done_event_and_waits_for_the_whole_file(), get_refuses_content_over_the_cap(), get_that_never_completes_is_unresolvable_timeout(), getidl_through_a_mocked_storage_module_is_available_and_a_timeout_is_unresolvable(), HOLD (+10 more)

### Community 10 - "Local Index Cache"
Cohesion: 0.17
Nodes (29): cache_path(), cfg(), chain_reset_rebuilds_the_index(), corrupt_cache_is_deleted_and_rebuilt(), Counting, entry(), File, finish() (+21 more)

### Community 11 - "Local Index Cache"
Cohesion: 0.15
Nodes (23): MemChain, a_changed_claim_is_not_a_false_match(), a_mark_file_that_is_not_json_gives_no_verdict(), a_moved_header_is_stale_for_a_recorded_row(), a_moved_header_on_a_row_with_no_record_is_unverified_and_free(), a_third_party_row_is_checked_under_its_own_key(), addr(), Counting (+15 more)

### Community 12 - "Block Time Index"
Cohesion: 0.10
Nodes (9): mem_chain_state_send_wait(), reads_loader_header_from_local_stack(), rpc_chain_rejects_bad_url_and_reports_dead_node(), rpc_err(), RpcChain, tx(), TxStatus, Included (+1 more)

### Community 13 - "Community 13"
Cohesion: 0.07
Nodes (19): jefdiesel/lez-program-registry prior-art submission (ideas only), Borrowed ideas from prior art (nine records), Deployer and third-party entry kinds, Verification: rebuild and compare, six trust states, Credited prior-art ideas table, File-hash overlap check against jefdiesel repo, Address derivation (entry_addr, root_addr, PDA seeds), Freshness enum (Fresh, Stale, NotAProgram) (+11 more)

### Community 14 - "Limits and Checks"
Cohesion: 0.12
Nodes (30): AUTHOR_LABEL, BIN, BUILDER, check_author_label(), check_build(), check_description(), check_idl_cid(), check_name() (+22 more)

### Community 15 - "Bench Actors"
Cohesion: 0.13
Nodes (21): BASE_FEE, Bench, ENVELOPE, fields(), main(), A, account(), B (+13 more)

### Community 16 - "Archive Command"
Cohesion: 0.11
Nodes (19): ArchiveFlags, BuildFlags, EXIT_KEY, EXIT_NOT_APPLIED, fee_line(), id_arg(), IdlSource, kind_name() (+11 more)

### Community 17 - "IDL Fetch"
Cohesion: 0.11
Nodes (23): blob_cache_dir(), depth_ok(), entry(), fetch_idl(), fetch_idl_at(), idl_available_and_cached_only_after_hash_matches(), idl_cached_copy_needs_no_storage(), idl_invalid_json_with_right_hash_is_a_parse_error() (+15 more)

### Community 18 - "CLI Config and Doctor"
Cohesion: 0.15
Nodes (24): cfg(), entry(), Freshness, Fresh, freshness_name(), NotAProgram, Stale, idl_never_fails_the_lookup() (+16 more)

### Community 19 - "SDK Storage"
Cohesion: 0.13
Nodes (19): ADVERTISE, Blobs, canonical_json(), CHUNK, idl_sha256(), MemBlobs, pin_entry(), Pinned (+11 more)

### Community 20 - "Bench Actors"
Cohesion: 0.12
Nodes (6): handle_message(), Env, Hop, lid(), rid(), Runner

### Community 21 - "Manifest Actions"
Cohesion: 0.15
Nodes (15): A, Action, Register, Update, UpToDate, Build, entry(), IMG (+7 more)

### Community 22 - "Doctor Diagnostics"
Cohesion: 0.14
Nodes (22): word(), builder_tag(), built_in(), BUILT_IN_IMAGE_ID, by(), chain_checks(), Check, checks() (+14 more)

### Community 23 - "Module CMake Metadata"
Cohesion: 0.08
Nodes (27): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, codegen, lidl, rust (+19 more)

### Community 24 - "Search Output"
Cohesion: 0.19
Nodes (18): print_hits(), account(), acct(), AUTH, author_and_tag_filters(), by_author(), by_author_walks_prev_by_author(), cfg() (+10 more)

### Community 25 - "Record Encoding"
Cohesion: 0.13
Nodes (24): Registered, .NAME, Updated, .NAME, Msg, Register, Update, AccountId (+16 more)

### Community 26 - "Event Types"
Cohesion: 0.11
Nodes (15): Event, NAMESPACE, RegistryEvent, .NAME, selector(), Internal, Append, Apply (+7 more)

### Community 27 - "Block Time Index"
Cohesion: 0.11
Nodes (16): decode_record(), DecodeError, Empty, Malformed, UnsupportedLayout, WrongTag, VARIANTS, SdkError (+8 more)

### Community 28 - "SDK Storage"
Cohesion: 0.21
Nodes (8): BlobError, NotConfigured, Unresolvable, CtlBlobs, path_str(), storage_local_node_roundtrip(), tmp_name(), TmpFile

### Community 29 - "Community 29"
Cohesion: 0.09
Nodes (21): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, dependencies, description, display_name (+13 more)

### Community 30 - "UI Module Metadata"
Cohesion: 0.09
Nodes (21): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, dependencies, description, display_name (+13 more)

### Community 31 - "CLI Config and Doctor"
Cohesion: 0.13
Nodes (5): ChainError, from_index(), P, REG, Resolved

### Community 32 - "Doctor Diagnostics"
Cohesion: 0.18
Nodes (16): decode_header(), decode_segment(), deployed_elf_walks_the_chain(), encode_header(), Header, header_round_trip_and_rejects(), LOADER_ID, MAX_PROGRAM_SEGMENTS (+8 more)

### Community 33 - "Community 33"
Cohesion: 0.12
Nodes (21): 01-search.png: registry list view with no program selected, Empty detail pane: Choose a program, Program entry list (10 entries), Filter chips (Deployer only, Has IDL, Verified here), Refresh from the chain action, Search-in scope toggle (Name / Author / Tag), Search by name or program ID input, Verification status badges (Verified match, Not verified, Does not match, Stale, Build failed, Source unavailable) (+13 more)

### Community 34 - "CLI Config and Doctor"
Cohesion: 0.28
Nodes (19): Chain, cached(), cfg(), list(), list_at(), offline_does_not_hide_decode_errors(), offline_reads_come_from_the_index_with_an_age(), path() (+11 more)

### Community 35 - "Error Types and Enums"
Cohesion: 0.32
Nodes (14): clock(), Quote, quote_update(), Receipt, register(), register_msg(), register_with(), RegisterArgs (+6 more)

### Community 36 - "Community 36"
Cohesion: 0.14
Nodes (19): Described by: deployer (e2e), Interface (IDL) preview, Basecamp entry view: source unavailable, Source unavailable verification state, lez-registry verify command, Retry and Open Settings actions, Basecamp registry error state, Cannot reach the sequencer error (+11 more)

### Community 37 - "Error Types and Enums"
Cohesion: 0.22
Nodes (13): build(), cfg(), entry(), fields(), plant(), POLL, QuietStderr, reg_args() (+5 more)

### Community 38 - "Error Types and Enums"
Cohesion: 0.17
Nodes (9): tx_reason(), failure(), Fake, Mention, Pda, Signed, Unsigned, mentions() (+1 more)

### Community 39 - "Verify CLI"
Cohesion: 0.18
Nodes (8): run(), Cli, main(), net_flags_opt_in_then_offline_wins(), NetFlags, Network, Local, Testnet

### Community 40 - "CI Workflow and SPEL"
Cohesion: 0.15
Nodes (6): Cmd, run(), run(), Network uses (docs/network-uses.md), Optional network uses and their off switches, check-no-telemetry.sh script

### Community 41 - "Update Tests"
Cohesion: 0.28
Nodes (15): A, apply_needs_an_existing_entry_and_a_registry_sender(), author_updates_deployer_entry(), author_updates_third_party_entry(), B, bad_patch_is_refused_at_the_author_hop_and_changes_nothing(), bump(), entry_at() (+7 more)

### Community 42 - "Community 56"
Cohesion: 0.18
Nodes (16): Entry detail: counter (verified match), Described by block, Entry list sidebar, Freshness indicator, Interface IDL panel, Source and build table, Verified match status card, About page (+8 more)

### Community 43 - "Storage Append Store"
Cohesion: 0.22
Nodes (13): A, B, entry_at(), fields(), P, pointers_chain_across_mixed_kinds(), Q, reg() (+5 more)

### Community 44 - "Community 44"
Cohesion: 0.17
Nodes (14): List row verdict key, localMark method, label.verdict local verdict, setLocalMark method, Untrusted chain text rule, On-file wording for cache answers, QML component catalogue, Entry detail page (EntryPage) (+6 more)

### Community 46 - "Error Types and Enums"
Cohesion: 0.17
Nodes (6): A, keys_available(), KeysAvailable, P, REG, Wallet

### Community 47 - "Community 57"
Cohesion: 0.21
Nodes (6): changed(), Cmd, run(), Cmd, run(), error_tx_reason_maps_guest_panics()

### Community 48 - "Community 44"
Cohesion: 0.16
Nodes (5): id(), run(), cases(), id(), pda_equals_lez_for_public_pda()

### Community 49 - "Community 43"
Cohesion: 0.24
Nodes (4): NO_ANALYTICS, run(), main(), read_manifest()

### Community 50 - "Community 40"
Cohesion: 0.24
Nodes (11): Action, Set, Show, Trust, Untrust, id_arg(), KEYS, print_show() (+3 more)

### Community 51 - "Verify CLI"
Cohesion: 0.29
Nodes (8): Cmd, mark(), mark_line(), mark_lines_name_the_recorded_or_kept_result(), paths(), print(), rerun(), run()

### Community 52 - "Community 42"
Cohesion: 0.21
Nodes (7): A, happy_path(), internal_from_wrong_actor_is_forged(), P, register(), root_call_with_internal_is_forged(), second_deployer_entry_is_slot_taken()

### Community 53 - "Community 53"
Cohesion: 0.23
Nodes (10): C ABI lpr_call and lpr_free, Core Module dependency in metadata.json, Freshness values, Resolve a program from your Logos app guide, IDL status values, Resolve.qml sample and integration module, resolveProgram method, What was tested (+2 more)

### Community 54 - "Local Index Cache"
Cohesion: 0.26
Nodes (6): index(), month(), Stats, stats_distinct_counts_kinds_verified_and_exclude(), stats_groups_by_month_across_a_year_boundary(), stats_with_marks()

### Community 55 - "Community 47"
Cohesion: 0.47
Nodes (3): down(), ModuleBlobs<N>, truthy()

### Community 56 - "Input Collections"
Cohesion: 0.24
Nodes (5): Input, Internal, Public, Chain, Outcome

### Community 57 - "Community 57"
Cohesion: 0.18
Nodes (11): Format, clippy and test jobs, IDL drift check job, Licence check job (cargo-deny), Telemetry check job (Req 20), Version check job, CI workflow (ci.yml), lez-registry build (pinned builder container), Basecamp 0.3.2 manual test (+3 more)

### Community 58 - "Community 58"
Cohesion: 0.29
Nodes (9): assert_eq(), assert_fails(), assert_match(), assert_no_match(), bad(), e2e_close(), e2e_exit(), lib.sh script (+1 more)

### Community 59 - "Community 51"
Cohesion: 0.42
Nodes (5): aid(), build(), entry(), kind(), state()

### Community 60 - "Bench Actors"
Cohesion: 0.29
Nodes (8): EntryFields, edge(), fields(), limits_limit_is_bytes_not_chars(), limits_required_fields(), limits_string_boundaries(), limits_tags(), fields()

### Community 61 - "Block Time Index"
Cohesion: 0.33
Nodes (9): fields(), NOW, outcome_window_equals_first_hop_window(), register(), register_sets_window_on_first_hop_only(), stored_timestamps_are_the_signed_now_ms(), update_sets_window_on_first_hop_only(), window_does_not_overflow_near_u64_max() (+1 more)

### Community 62 - "Community 54"
Cohesion: 0.29
Nodes (4): Cmd, run(), Cmd, run()

### Community 63 - "Record Encoding"
Cohesion: 0.29
Nodes (9): encode_record(), root_blob(), entry(), id(), round_trip_and_tags_are_variant_indexes(), short_and_truncated(), trailing_byte_refused(), unknown_layout() (+1 more)

### Community 64 - "Input Collections"
Cohesion: 0.38
Nodes (7): events(), events_deployer_register_emits_registered_on_the_slot_hop_only(), events_third_party_register_emits_registered_on_the_pda_hop_only(), events_update_emits_updated_with_the_new_revision_on_the_apply_hop_only(), fields(), register(), update()

### Community 65 - "Community 65"
Cohesion: 0.22
Nodes (7): build-guest.sh script, Committed image id (artifacts/image_id.txt), Guest image-id reproducibility job, Two-architecture runner matrix (x86_64 and arm64), Registry header freeze plan, Tested run of the verify guide (e2e/verify-guide.sh), Reproducible guest preparation steps

### Community 66 - "Community 60"
Cohesion: 0.31
Nodes (6): Action, Check, Get, Push, read(), run()

### Community 67 - "Community 67"
Cohesion: 0.42
Nodes (9): Build failed, Does not match, Not verified on this machine, Source unavailable, Stale, Trust seal sheet (greyscale), Verified match, Trust seal semantic colour mapping (+1 more)

### Community 68 - "Registry Messages"
Cohesion: 0.39
Nodes (7): entry(), expect_edge(), id(), patch_empty_changes_nothing(), patch_limit_boundaries(), patch_sets_only_given_fields(), patch_tag_count_and_required()

### Community 69 - "Guest Reproducibility"
Cohesion: 0.29
Nodes (6): Registry image ID (artifacts/image_id.txt), Local standalone sequencer LEZ v0.4.0-rc3, Per-machine program account ID file (.lez/local/registry_id), Cycle counts (docs/cycles.md), Fee estimate formula (cycles plus wire bytes times 8), registry_bench cycle benchmark

### Community 70 - "Community 59"
Cohesion: 0.39
Nodes (8): lez-registry, lez_registry, registry, registry_bench, registry_core, registry_ffi, registry_program_tests, registry_sdk

### Community 73 - "Community 73"
Cohesion: 0.29
Nodes (8): WCAG contrast check script, Theme.qml design tokens, Gold accent is rare, Heraldic patterns and toothed seal, QML implementation rules, Royal minimalism direction, Six verdict silhouettes, Six trust states and trust marks

### Community 74 - "Community 74"
Cohesion: 0.32
Nodes (3): cell(), cr(), lum()

### Community 75 - "Community 75"
Cohesion: 0.33
Nodes (6): Core Module build step (Nix, tag or manual only), Demo job on a clean clone (scripts/demo.sh), End-to-end run (scripts/e2e-local.sh), logosctl install pinned by LOGOSCTL_REV, risc0 tools install at pinned version, E2E workflow (e2e.yml)

### Community 76 - "Doctor Command"
Cohesion: 0.43
Nodes (3): Cmd, row(), run()

### Community 78 - "Error Types and Enums"
Cohesion: 0.29
Nodes (6): effect_name(), run_send(), Effect, Applied, NotApplied, Unknown

### Community 79 - "Community 79"
Cohesion: 0.38
Nodes (7): Verify command with copy button, lez-registry CLI, lez_registry Core Module and lez_registry_ui Basecamp UI, Platform support, registry_sdk Rust library, Three surfaces: CLI, SDK, Core Module and UI, Rebuild verify verdicts

### Community 80 - "Community 56"
Cohesion: 0.43
Nodes (7): Settings page, Local config file path, Endpoints section, Optional network use toggles, Save and discard controls, Trusted publishers list, Privacy section

### Community 81 - "Community 81"
Cohesion: 0.33
Nodes (5): check(), HOME, load.sh script, XDG_CACHE_HOME, XDG_CONFIG_HOME

### Community 83 - "Community 83"
Cohesion: 0.33
Nodes (6): Module checks (nix build, check-core-lgx, load.sh), lez_registry Core Module (read-only), lez_registry.lidl contract, localMark with optional author for third-party entry, setLocalMark writes a match without verify, Ten module methods (each args tstr to tstr)

### Community 85 - "Community 85"
Cohesion: 0.50
Nodes (5): LEZ Program Registry UI design direction, Design doc and ADR-01 to ADR-28, MIT or Apache-2.0 licence, LEZ Program Registry README, Repository layout table

### Community 86 - "Community 86"
Cohesion: 0.50
Nodes (4): build-lgx.sh script (nix build .#lgx-portable), LGX packaging job for both Core and UI modules, Linux amd64 and macOS arm64 matrix, Path filter on modules, ffi, sdk and registry_core

### Community 87 - "Community 87"
Cohesion: 0.50
Nodes (3): Linux and macOS: built in CI, Platform support matrix, Windows and Android: not built, untested

### Community 90 - "Core Module Contract"
Cohesion: 0.67
Nodes (3): guilloche.svg rosette pattern, lozenge-lattice.svg damask pattern, seal.svg verified seal

## Ambiguous Edges - Review These
- `Stale` → `Build failed`  [AMBIGUOUS]
  docs/screenshots/trust-seals-grey.png · relation: semantically_similar_to

## Knowledge Gaps
- **325 isolated node(s):** `IMG`, `.ALL`, `ArchiveHashDiffers`, `ArchiveInvalid`, `ArchiveNotFound` (+320 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 562 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **56 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **What is the exact relationship between `Stale` and `Build failed`?**
  _Edge tagged AMBIGUOUS (relation: semantically_similar_to) - confidence is low._
- **Why does `SdkError` connect `CLI Config and Doctor` to `Storage Append Store`, `Disclosure Origins`, `Local Index Cache`, `Local Index Cache`, `CLI Config and Doctor`, `SDK Storage`, `Search Output`, `SDK Storage`?**
  _High betweenness centrality (0.023) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `AccountId` (e.g. with `getidl_through_a_mocked_storage_module_is_available_and_a_timeout_is_unresolvable()` and `run()`) actually correct?**
  _`AccountId` has 5 INFERRED edges - model-reasoned connections that need verification._
- **What connects `IMG`, `.ALL`, `ArchiveHashDiffers` to the rest of the system?**
  _325 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Storage Append Store` be split into smaller, more focused modules?**
  _Cohesion score 0.05442176870748299 - nodes in this community are weakly interconnected._
- **Why does `BuildConfig` connect `CLI Commands` to `Error Types and Enums`, `Limits and Checks`, `Manifest Actions`, `Record Encoding`, `Event Types`, `Community 51`, `Bench Actors`?**
  _High betweenness centrality (0.020) - this node is a cross-community bridge._
- **Should `CLI Commands` be split into smaller, more focused modules?**
  _Cohesion score 0.0532724505327245 - nodes in this community are weakly interconnected._