# Graph Report - lez-program-registry  (2026-11-15)

## Corpus Check
- 152 files · ~133,645 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 1841 nodes · 4150 edges · 123 communities (72 shown, 51 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 207 edges (avg confidence: 0.83)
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
- Community 60
- Community 61
- Community 62
- Community 63
- Community 64
- Community 65
- Community 66
- Community 67
- Community 68
- Community 69
- Community 70
- Community 71
- Community 74
- Community 75
- Community 76
- Community 77
- Community 78
- Community 79
- Community 80
- Community 81
- Community 82
- Community 83
- Community 84
- Community 85
- Community 86
- Community 87
- Community 88
- Community 90
- Community 91
- Community 92
- Community 97
- Community 99
- Community 102
- Community 103
- Community 104
- Community 105
- Community 122

## God Nodes (most connected - your core abstractions)
1. `AccountId` - 58 edges
2. `SdkError` - 51 edges
3. `Chain` - 40 edges
4. `Kind` - 37 edges
5. `MemChain` - 34 edges
6. `BlobError` - 34 edges
7. `Network` - 31 edges
8. `RegError` - 30 edges
9. `Blobs` - 30 edges
10. `entry()` - 26 edges

## Surprising Connections (you probably didn't know these)
- `kind_name()` --references--> `Kind`  [EXTRACTED]
  cli/src/cmd/mod.rs → program/registry_core/src/records.rs
- `fee_line()` --references--> `Quote`  [EXTRACTED]
  cli/src/cmd/mod.rs → sdk/src/write.rs
- `getidl_through_a_mocked_storage_module_is_available_and_a_timeout_is_unresolvable()` --references--> `AccountId`  [INFERRED]
  modules/lez_registry/rust-lib/src/storage.rs → program/registry_core/src/records.rs
- `run()` --references--> `AccountId`  [INFERRED]
  sdk/examples/resolve.rs → program/registry_core/src/records.rs
- `entry()` --references--> `AccountId`  [INFERRED]
  sdk/src/idl.rs → program/registry_core/src/records.rs

## Import Cycles
- 1-file cycle: `sdk/src/write.rs -> sdk/src/write.rs`

## Hyperedges (group relationships)
- **CI and release workflow jobs** — _github_workflows_ci_workflow, _github_workflows_e2e_workflow, _github_workflows_guest_image_id_job, _github_workflows_modules_lgx_job [EXTRACTED 1.00]
- **Six trust states of a local verify result** — docs_verify_trust_states, docs_integrate_local_verdict, docs_decisions_adr_26, docs_sdk_trust_state [EXTRACTED 1.00]
- **CLAUDE.md orchestration and git rules** — claude_orchestrator_rule, claude_sequential_workers, claude_no_ai_attribution, claude_secrets_rule [INFERRED 0.75]
- **Verification flow across screens (IDL, verify command, verified badge, about page)** — docs_screenshots_02_entry_idl_available_verify_section, docs_screenshots_04_entry_verified_verified_match_badge, docs_screenshots_06_about_match_meaning, modules_lez_registry_ui_src_icons_registry_verified_badge_icon [INFERRED 0.75]

## Communities (123 total, 51 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.06
Nodes (79): Cmd, freshness(), idl_status(), local_json(), local_json_keeps_local_mark_match_only_and_adds_verdict_and_result(), mark(), run(), cfg() (+71 more)

### Community 1 - "Community 1"
Cohesion: 0.07
Nodes (55): Msg, Register, Update, Kind, Deployer, ThirdParty, error_tx_reason_maps_guest_panics(), tx_reason() (+47 more)

### Community 2 - "Community 2"
Cohesion: 0.05
Nodes (55): Command, About, Apply, Build, Config, Doctor, Idl, List (+47 more)

### Community 3 - "Community 3"
Cohesion: 0.06
Nodes (50): origin(), announce(), DISCLOSURES, artifacts(), cfg(), entry(), good_build(), good_id() (+42 more)

### Community 4 - "Community 4"
Cohesion: 0.07
Nodes (46): A, a_row_without_a_verdict_has_no_key(), bad_arguments_are_errors_not_panics(), bad_method_and_bad_json(), call(), call_with(), cfg(), config_round_trips_and_refuses_unknown_keys() (+38 more)

### Community 5 - "Community 5"
Cohesion: 0.06
Nodes (45): AUTHOR_LABEL, BIN, BUILDER, check_author_label(), check_build(), check_description(), check_idl_cid(), check_name() (+37 more)

### Community 6 - "Community 6"
Cohesion: 0.10
Nodes (36): cache_path(), cfg(), chain_reset_rebuilds_the_index(), corrupt_cache_is_deleted_and_rebuilt(), Counting, entry(), File, finish() (+28 more)

### Community 7 - "Community 7"
Cohesion: 0.07
Nodes (37): Demo script guide (docs/demo.md), guide(), j(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, LOGOSCTL_CONFIG_DIR, verify-guide.sh script, wallet() (+29 more)

### Community 8 - "Community 8"
Cohesion: 0.08
Nodes (36): A, account(), branch_append_bad_target(), branch_append_sender_is_not_the_author(), branch_apply_bad_patch_even_when_forwarded_unchecked(), branch_apply_bad_target_wrong_receiver(), branch_apply_not_author(), branch_handle_forged_internal_from_a_foreign_program_for_every_variant() (+28 more)

### Community 9 - "Community 9"
Cohesion: 0.07
Nodes (31): blob_cache_dir(), depth_ok(), entry(), fetch_idl(), fetch_idl_at(), idl_available_and_cached_only_after_hash_matches(), idl_cached_copy_needs_no_storage(), idl_invalid_json_with_right_hash_is_a_parse_error() (+23 more)

### Community 10 - "Community 10"
Cohesion: 0.08
Nodes (20): demo_resolves_fresh_with_idl(), describe(), IMAGE, main(), P, run(), Config, config_path() (+12 more)

### Community 11 - "Community 11"
Cohesion: 0.12
Nodes (32): Ctx, Effects, append(), apply(), blank_account(), entry_addr(), handle(), limit_err() (+24 more)

### Community 12 - "Community 12"
Cohesion: 0.08
Nodes (30): build-guest.sh script, chain_image_id(), deploy(), deploy(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, new(), deploy-fixture.sh script (+22 more)

### Community 13 - "Community 13"
Cohesion: 0.08
Nodes (18): a_failed_start_is_held_and_not_retried_at_once(), a_node_that_is_down_is_started_once(), CALL, get_completes_without_any_done_event_and_waits_for_the_whole_file(), get_refuses_content_over_the_cap(), get_that_never_completes_is_unresolvable_timeout(), getidl_through_a_mocked_storage_module_is_available_and_a_timeout_is_unresolvable(), HOLD (+10 more)

### Community 14 - "Community 14"
Cohesion: 0.09
Nodes (8): handle_message(), id(), run(), Env, Hop, lid(), rid(), Runner

### Community 15 - "Community 15"
Cohesion: 0.10
Nodes (9): mem_chain_state_send_wait(), reads_loader_header_from_local_stack(), rpc_chain_rejects_bad_url_and_reports_dead_node(), rpc_err(), RpcChain, tx(), TxStatus, Included (+1 more)

### Community 16 - "Community 16"
Cohesion: 0.11
Nodes (20): ArchiveFlags, BuildFlags, effect_name(), EXIT_KEY, EXIT_NOT_APPLIED, fee_line(), id_arg(), IdlSource (+12 more)

### Community 17 - "Community 17"
Cohesion: 0.13
Nodes (21): BASE_FEE, Bench, ENVELOPE, fields(), main(), A, account(), B (+13 more)

### Community 18 - "Community 18"
Cohesion: 0.15
Nodes (24): cfg(), entry(), Freshness, Fresh, freshness_name(), NotAProgram, Stale, idl_never_fails_the_lookup() (+16 more)

### Community 19 - "Community 19"
Cohesion: 0.13
Nodes (19): ADVERTISE, Blobs, canonical_json(), CHUNK, idl_sha256(), MemBlobs, pin_entry(), Pinned (+11 more)

### Community 20 - "Community 20"
Cohesion: 0.11
Nodes (15): cached(), freshness(), from_index(), now(), offline_does_not_hide_decode_errors(), offline_reads_come_from_the_index_with_an_age(), offline_without_a_cache_is_the_rpc_error(), P (+7 more)

### Community 21 - "Community 21"
Cohesion: 0.15
Nodes (15): A, Action, Register, Update, UpToDate, Build, entry(), IMG (+7 more)

### Community 22 - "Community 22"
Cohesion: 0.14
Nodes (22): word(), builder_tag(), built_in(), BUILT_IN_IMAGE_ID, by(), chain_checks(), Check, checks() (+14 more)

### Community 23 - "Community 23"
Cohesion: 0.08
Nodes (27): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, codegen, lidl, rust (+19 more)

### Community 24 - "Community 24"
Cohesion: 0.19
Nodes (18): account(), acct(), AUTH, author_and_tag_filters(), by_author(), by_author_walks_prev_by_author(), cfg(), entry() (+10 more)

### Community 25 - "Community 25"
Cohesion: 0.14
Nodes (14): Internal, Append, Apply, Place, Store, apply_patch(), Patch, entry() (+6 more)

### Community 26 - "Community 26"
Cohesion: 0.21
Nodes (8): BlobError, NotConfigured, Unresolvable, CtlBlobs, path_str(), storage_local_node_roundtrip(), tmp_name(), TmpFile

### Community 27 - "Community 27"
Cohesion: 0.09
Nodes (21): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, dependencies, description, display_name (+13 more)

### Community 28 - "Community 28"
Cohesion: 0.09
Nodes (21): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, dependencies, description, display_name (+13 more)

### Community 29 - "Community 29"
Cohesion: 0.18
Nodes (16): decode_header(), decode_segment(), deployed_elf_walks_the_chain(), encode_header(), Header, header_round_trip_and_rejects(), LOADER_ID, MAX_PROGRAM_SEGMENTS (+8 more)

### Community 30 - "Community 30"
Cohesion: 0.23
Nodes (16): a_changed_claim_is_not_a_false_match(), a_mark_file_that_is_not_json_gives_no_verdict(), a_moved_header_is_stale_for_a_recorded_row(), a_moved_header_on_a_row_with_no_record_is_unverified_and_free(), a_third_party_row_is_checked_under_its_own_key(), addr(), cfg(), Counting (+8 more)

### Community 31 - "Community 31"
Cohesion: 0.18
Nodes (10): changed(), Cmd, run(), Cmd, run(), Cmd, run(), Network (+2 more)

### Community 32 - "Community 32"
Cohesion: 0.15
Nodes (16): encode_record(), LAYOUT, Root, State, Account, Root, ThirdParty, root_blob() (+8 more)

### Community 33 - "Community 33"
Cohesion: 0.15
Nodes (6): Cmd, run(), run(), Network uses (docs/network-uses.md), Optional network uses and their off switches, check-no-telemetry.sh script

### Community 34 - "Community 34"
Cohesion: 0.21
Nodes (14): Entry, A, B, entry_at(), fields(), P, pointers_chain_across_mixed_kinds(), Q (+6 more)

### Community 35 - "Community 35"
Cohesion: 0.28
Nodes (15): A, apply_needs_an_existing_entry_and_a_registry_sender(), author_updates_deployer_entry(), author_updates_third_party_entry(), B, bad_patch_is_refused_at_the_author_hop_and_changes_nothing(), bump(), entry_at() (+7 more)

### Community 36 - "Community 36"
Cohesion: 0.22
Nodes (7): AccountId, ROOT_SEED, TP_SEED, Chain, id(), Outcome, write_declared_actors_per_kind()

### Community 38 - "Community 38"
Cohesion: 0.23
Nodes (11): Input, Internal, Public, apply_input(), events(), events_deployer_register_emits_registered_on_the_slot_hop_only(), events_third_party_register_emits_registered_on_the_pda_hop_only(), events_update_emits_updated_with_the_new_revision_on_the_apply_hop_only() (+3 more)

### Community 39 - "Community 39"
Cohesion: 0.32
Nodes (12): source_text(), Chain, list(), list_at(), Row, rows(), rows_at(), rows_with() (+4 more)

### Community 40 - "Community 40"
Cohesion: 0.18
Nodes (5): jefdiesel/lez-program-registry prior-art submission (ideas only), Borrowed ideas from prior art (nine records), Deployer and third-party entry kinds, Credited prior-art ideas table, File-hash overlap check against jefdiesel repo

### Community 41 - "Community 41"
Cohesion: 0.21
Nodes (7): decode_record(), DecodeError, Empty, Malformed, UnsupportedLayout, WrongTag, VARIANTS

### Community 42 - "Community 42"
Cohesion: 0.24
Nodes (4): NO_ANALYTICS, run(), main(), read_manifest()

### Community 43 - "Community 43"
Cohesion: 0.24
Nodes (11): Action, Set, Show, Trust, Untrust, id_arg(), KEYS, print_show() (+3 more)

### Community 44 - "Community 44"
Cohesion: 0.29
Nodes (8): Cmd, mark(), mark_line(), mark_lines_name_the_recorded_or_kept_result(), paths(), print(), rerun(), run()

### Community 45 - "Community 45"
Cohesion: 0.23
Nodes (9): Event, NAMESPACE, Registered, .NAME, RegistryEvent, .NAME, selector(), Updated (+1 more)

### Community 46 - "Community 46"
Cohesion: 0.18
Nodes (9): C ABI (lpr_call and lpr_free), Freshness values (fresh, stale, no-program, unknown), IDL status values (available, unresolvable, hash-mismatch), examples/integration-module starter module, examples/qml-resolve Resolve.qml sample, resolveProgram reply shape, resolveProgram method, lez-registry skill: resolve a program through the registry (+1 more)

### Community 47 - "Community 47"
Cohesion: 0.47
Nodes (3): down(), ModuleBlobs<N>, truthy()

### Community 49 - "Community 49"
Cohesion: 0.21
Nodes (9): SdkError, Build, Config, Decode, Offline, Rpc, Storage, Tx (+1 more)

### Community 50 - "Community 50"
Cohesion: 0.25
Nodes (4): Cli, main(), net_flags_opt_in_then_offline_wins(), NetFlags

### Community 51 - "Community 51"
Cohesion: 0.29
Nodes (9): assert_eq(), assert_fails(), assert_match(), assert_no_match(), bad(), e2e_close(), e2e_exit(), lib.sh script (+1 more)

### Community 52 - "Community 52"
Cohesion: 0.42
Nodes (5): aid(), build(), entry(), kind(), state()

### Community 53 - "Community 53"
Cohesion: 0.33
Nodes (9): fields(), NOW, outcome_window_equals_first_hop_window(), register(), register_sets_window_on_first_hop_only(), stored_timestamps_are_the_signed_now_ms(), update_sets_window_on_first_hop_only(), window_does_not_overflow_near_u64_max() (+1 more)

### Community 54 - "Community 54"
Cohesion: 0.20
Nodes (9): Format, clippy and test jobs, IDL drift check job, Licence check job (cargo-deny), Telemetry check job (Req 20), Version check job, CI workflow (ci.yml), lez-registry build (pinned builder container), MIT or Apache-2.0 dual licence (+1 more)

### Community 55 - "Community 55"
Cohesion: 0.20
Nodes (8): List row verdicts and Verified here filter, Local verdict (label.verdict and local_result), Module checks (nix build, check-core-lgx, load.sh), lez_registry Core Module (read-only), lez_registry.lidl contract, localMark with optional author for third-party entry, setLocalMark writes a match without verify, Ten module methods (each args tstr to tstr)

### Community 56 - "Community 56"
Cohesion: 0.20
Nodes (8): Verification: rebuild and compare, six trust states, verified.json mark file and Mark record, Claim hash sha256(image_id, commit, source sha256, build config), Closed list of reason codes, Six trust states (stale, match, mismatch, build-failed, source-unavailable, unverified), Verify verdicts table (Match to BuildFailed, exit codes), Verify verdicts (Match, Mismatch, Stale, BuildFailed, SourceUnavailable), lez-registry verify command

### Community 57 - "Community 57"
Cohesion: 0.22
Nodes (8): Status chips (Deployer, Verified match, IDL available), Verified match badge and rebuild provenance (screenshot 04), Opt-in network toggles (Git forge, crates.io, builder image), all off by default except crates.io, Settings page (endpoints, optional network use, trusted publishers) (screenshot 05), Trusted publishers list stored locally in config file, About page: privacy, match meaning, register/update CLI commands (screenshot 06), Verified match concept (rebuild from source equals loader image ID), Registry verified-badge icon (gold checkmark in diamond rosette)

### Community 58 - "Community 58"
Cohesion: 0.22
Nodes (7): build-guest.sh script, Committed image id (artifacts/image_id.txt), Guest image-id reproducibility job, Two-architecture runner matrix (x86_64 and arm64), Registry header freeze plan, Tested run of the verify guide (e2e/verify-guide.sh), Reproducible guest preparation steps

### Community 59 - "Community 59"
Cohesion: 0.31
Nodes (6): Action, Check, Get, Push, read(), run()

### Community 60 - "Community 60"
Cohesion: 0.33
Nodes (4): run(), print_hits(), Cmd, run()

### Community 61 - "Community 61"
Cohesion: 0.29
Nodes (7): Core Module build step (Nix, tag or manual only), Demo job on a clean clone (scripts/demo.sh), End-to-end run (scripts/e2e-local.sh), logosctl install pinned by LOGOSCTL_REV, risc0 tools install at pinned version, E2E workflow (e2e.yml), scripts/demo.sh quickstart

### Community 62 - "Community 62"
Cohesion: 0.29
Nodes (6): Registry image ID (artifacts/image_id.txt), Local standalone sequencer LEZ v0.4.0-rc3, Per-machine program account ID file (.lez/local/registry_id), Cycle counts (docs/cycles.md), Fee estimate formula (cycles plus wire bytes times 8), registry_bench cycle benchmark

### Community 63 - "Community 63"
Cohesion: 0.36
Nodes (3): Cmd, row(), run()

### Community 64 - "Community 64"
Cohesion: 0.39
Nodes (8): lez-registry, lez_registry, registry, registry_bench, registry_core, registry_ffi, registry_program_tests, registry_sdk

### Community 65 - "Community 65"
Cohesion: 0.25
Nodes (8): Address derivation (entry_addr, root_addr, PDA seeds), Freshness enum (Fresh, Stale, NotAProgram), IdlStatus enum, Loader header at actor (P, LOADER_ID), registry_sdk client library, resolve function (live read of entry, kind, freshness, IDL), trust_state function (one source of trust state), Wallet-based writes (quote, register, update, verify)

### Community 68 - "Community 68"
Cohesion: 0.33
Nodes (5): check(), HOME, load.sh script, XDG_CACHE_HOME, XDG_CONFIG_HOME

### Community 69 - "Community 69"
Cohesion: 0.29
Nodes (6): WCAG 2.2 contrast table, Colour tokens (ink, gold, ivory), QML implementation rules (Theme, PlainText, packaging), Seven UI screens, Status colour tokens (ok, caution, danger, info), TrustLabel component

### Community 70 - "Community 70"
Cohesion: 0.33
Nodes (3): cases(), id(), pda_equals_lez_for_public_pda()

### Community 71 - "Community 71"
Cohesion: 0.33
Nodes (6): Known limits (no public testnet, CI not on hosted runners), lez-registry CLI, lez_registry Core Module and Basecamp UI, Status and limits section, LEZ Program Registry (project), registry_sdk Rust library

### Community 75 - "Community 75"
Cohesion: 0.40
Nodes (5): Program detail pane with IDL available (screenshot 02), Interface (IDL) JSON viewer with Show full IDL control, Verify this program section with copy-command CLI hint, IDL unavailable placeholder state (screenshot 03), Third-party entry (description by another author, not an endorsement)

### Community 76 - "Community 76"
Cohesion: 0.50
Nodes (4): build-lgx.sh script (nix build .#lgx-portable), LGX packaging job for both Core and UI modules, Linux amd64 and macOS arm64 matrix, Path filter on modules, ffi, sdk and registry_core

### Community 77 - "Community 77"
Cohesion: 0.50
Nodes (3): Linux and macOS: built in CI, Platform support matrix, Windows and Android: not built, untested

### Community 80 - "Community 80"
Cohesion: 0.67
Nodes (3): guilloche.svg rosette pattern, lozenge-lattice.svg damask pattern, seal.svg verified seal

## Knowledge Gaps
- **323 isolated node(s):** `Deployer`, `ThirdParty`, `Applied`, `NotApplied`, `Unknown` (+318 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 555 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **51 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Command` connect `Community 2` to `Community 50`?**
  _High betweenness centrality (0.045) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `AccountId` (e.g. with `getidl_through_a_mocked_storage_module_is_available_and_a_timeout_is_unresolvable()` and `run()`) actually correct?**
  _`AccountId` has 5 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Deployer`, `ThirdParty`, `Applied` to the rest of the system?**
  _323 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.05616161616161616 - nodes in this community are weakly interconnected._
- **Why does `MemChain` connect `Community 4` to `Community 1`, `Community 3`, `Community 6`, `Community 39`, `Community 15`, `Community 48`, `Community 18`, `Community 20`, `Community 24`, `Community 30`?**
  _High betweenness centrality (0.035) - this node is a cross-community bridge._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.06950013365410318 - nodes in this community are weakly interconnected._
- **Why does `AccountId` connect `Community 36` to `Community 1`, `Community 5`, `Community 6`, `Community 8`, `Community 9`, `Community 10`, `Community 11`, `Community 13`, `Community 14`, `Community 21`, `Community 25`, `Community 32`, `Community 34`, `Community 35`, `Community 38`, `Community 45`, `Community 52`, `Community 53`, `Community 70`?**
  _High betweenness centrality (0.026) - this node is a cross-community bridge._