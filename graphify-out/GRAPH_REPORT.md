# Graph Report - lez-program-registry  (2026-11-16)

## Corpus Check
- 179 files · ~340,567 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 77 file(s) not represented in the graph (top: .qml 54, (none) 7, .toml 6)

## Summary
- 2178 nodes · 5211 edges · 124 communities (92 shown, 32 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 367 edges (avg confidence: 0.84)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- offline.rs / MemChain
- write.rs / Kind
- ffi/src/lib.rs / dispatch()
- marks.rs / Entry
- path / src/config.rs
- flows.rs / runner()
- index.rs / Index
- e2e-local.sh / cli-smoke.sh
- src/limits.rs / Patch
- branches.rs / entry()
- src/listing.rs / icon_png()
- AccountId / Input
- deploy.sh / deploy-fixture.sh
- RegError / handler.rs
- rust-lib/src/storage.rs / .new()
- src/idl.rs / IdlStatus
- manifest.rs / plan()
- src/doctor.rs / check()
- src/resolve.rs / resolve()
- cmd/mod.rs / run_send()
- sdk/src/storage.rs / publish_idl()
- lez_registry/metadata.json / nix
- author.rs / prepare()
- source.rs / fetch_source()
- ManifestError / .validate()
- encode_record() / tests/records.rs
- src/search.rs / by_author()
- Store.js / group()
- Command / read_args.rs
- verify.rs / cli/src/main.rs
- integration-module/metadata.json / cmake
- lez_registry_ui/metadata.json / cmake
- BlobError / .put()
- verify/mod.rs / run()
- archive.rs / BuildConfig
- Failure / fetch_listing_at()
- .new() / icon_rgba()
- Network / pin.rs
- ListingManifest / .default()
- super / run()
- Basecamp entry view: source unavailable / Basecamp registry 
- registry_core / time.rs
- decode_record() / DecodeError
- tests/update.rs / upd()
- plan_listing() / publish_listing()
- registry_sdk / cmd/build.rs
- Registry / call()
- tests/register.rs / register()
- third_party.rs / reg()
- rebuild.rs / rebuild_with()
- load_config() / cmd/listing.rs
- Interface IDL status (available, unavailable, matches hash o
- ListingChange / plan_for()
- loader.rs / read_header()
- json / check-lgx-manifest.py
- cmd/config.rs / run()
- About page / Settings page
- verify_with() / Report
- sha2 / src/events.rs
- down() / .call()
- EntryFields / tests/limits.rs
- show.rs / run()
- LEZ Program Registry / resolveProgram method
- lib.sh / bad()
- prop.rs / entry()
- Guest image-id reproducibility job / Cycle count benchmark
- Credited prior-art ideas table / ADR-20 Look-alike defence w
- CI workflow (ci.yml) / Version pins (LEZ v0.4.0-rc3)
- cmd/idl.rs / run()
- Local verdict (label.verdict) / Local verify results (verifi
- Trust seal sheet (greyscale) / Trust seal semantic colour ma
- registry_core / registry_sdk
- tests/config.rs / show()
- write_args.rs / run()
- Icons.js / b64decode()
- Pattern placement rule (six places) / ADR-30 Store model: ca
- ui-contrast.py / cr()
- Blobs / MemBlobs
- image.rs / image_id()
- Verdict / rebuild_error()
- E2E workflow (e2e.yml) / Core Module build step (Nix, tag or
- CLAUDE.md standing instructions / Main session is an orchest
- Six trust states (stale, match, mismatch, build-failed, sour
- load.sh / check()
- scan.rs / Scan
- Listing manifest / Listing and author icon (getListing)
- cmd/stats.rs / run()
- .put() / &'static ModuleBlobs<N>
- KnownTags.js / fold()
- ProgramMark.js / grid()
- ui-icon-fixtures.js / b64encode()
- LGX packaging job for both Core and UI modules / build-lgx.s
- Deployer entry versus third-party claim / Registry search an
- DEPLOYMENTS.md / Image ID is the same on every machine
- Platform support matrix / Rebuild verification needs a conta
- Verify rebuilds from source; a match does not prove the code
- Program detail: Registrations tab (deployer vs third-party e
- Source unavailable state (fetched archive hash mismatch or f
- Scratch / .new()
- check-versions.sh / check()
- seal.svg verified seal / guilloche.svg rosette pattern
- build-lgx.sh / build()
- check-idl.sh / gen()
- Dockerfile template for a custom builder image / Builder tag
- ADR-17 Simulate, quote, send, then check by reading state / 
- Pukaar shape reused as own work (scripts, DESIGN.md, flake) 
- Registry Icon / Verified Checkmark Badge
- CMakeLists.txt (lez_registry module) / PCSC framework link w
- check-core-lgx.sh / check-core-lgx.sh script
- ui-shots.sh / ui-shots.sh script
- Network flags (--allow-git, --allow-crates-io, --offline)
- chevrons.svg header pattern
- Cormorant OFL 1.1 license
- Registry verified-badge icon (gold checkmark in diamond rose
- hello
- Check your work (nix build, ui-shots offscreen render)

## God Nodes (most connected - your core abstractions)
1. `AccountId` - 88 edges
2. `Entry` - 58 edges
3. `BlobError` - 44 edges
4. `Blobs` - 43 edges
5. `Kind` - 42 edges
6. `encode_record()` - 41 edges
7. `Network` - 40 edges
8. `MemChain` - 34 edges
9. `Command` - 30 edges
10. `RegError` - 30 edges

## Surprising Connections (you probably didn't know these)
- `fields()` --calls--> `s()`  [INFERRED]
  bench/src/main.rs → cli/tests/listing.rs
- `main()` --calls--> `entry_addr()`  [INFERRED]
  bench/src/main.rs → program/registry_core/src/handler.rs
- `main()` --calls--> `root_addr()`  [INFERRED]
  bench/src/main.rs → program/registry_core/src/handler.rs
- `run()` --calls--> `check_listing()`  [INFERRED]
  cli/src/cmd/apply.rs → sdk/src/author.rs
- `run()` --calls--> `plan_listing()`  [INFERRED]
  cli/src/cmd/apply.rs → sdk/src/author.rs

## Import Cycles
- 1-file cycle: `sdk/src/write.rs -> sdk/src/write.rs`
- 2-file cycle: `sdk/src/verify/mod.rs -> sdk/src/verify/source.rs -> sdk/src/verify/mod.rs`

## Hyperedges (group relationships)
- **CI and release workflow jobs** — _github_workflows_ci_workflow, _github_workflows_e2e_workflow, _github_workflows_guest_image_id_job, _github_workflows_modules_lgx_job [EXTRACTED 1.00]
- **CLAUDE.md orchestration and git rules** — claude_orchestrator_rule, claude_sequential_workers, claude_no_ai_attribution, claude_secrets_rule [INFERRED 0.75]
- **Six trust states of a local verify result** — docs_verify_trust_states, docs_integrate_local_verdict, docs_decisions_adr_26, docs_sdk_trust_state [EXTRACTED 1.00]
- **Settings page sections** — docs_screenshots_05_settings_endpoints, docs_screenshots_05_settings_network_toggles, docs_screenshots_05_settings_trusted_publishers, docs_screenshots_05_settings_config_path, docs_screenshots_05_settings_save_controls [INFERRED 0.85]
- **Verification trust model explanation** — docs_screenshots_06_about_privacy, docs_screenshots_06_about_match_meaning, docs_screenshots_06_about_verified_mark_concept, docs_screenshots_06_about_read_only_concept, docs_screenshots_06_about_badge [INFERRED 0.75]
- **Registry read failure recovery path** — docs_screenshots_basecamp_error_sequencer_unreachable, docs_screenshots_basecamp_error_retry_open_settings, docs_screenshots_basecamp_list_refresh_from_chain [INFERRED 0.75]
- **Verification state vocabulary across Basecamp screens** — docs_screenshots_basecamp_list_verification_badges, docs_screenshots_basecamp_entry_source_unavailable_state, docs_screenshots_basecamp_third_party_does_not_match_state [INFERRED 0.85]
- **Basecamp Program Registry screens** — docs_screenshots_basecamp_list_program_registry_app, docs_screenshots_basecamp_list_screen, docs_screenshots_basecamp_entry_source_unavailable_screen, docs_screenshots_basecamp_error_screen, docs_screenshots_basecamp_third_party_screen [EXTRACTED 1.00]
- **Six trust seal states rendered as one shape family** — docs_screenshots_trust_seals_grey_verified_match, docs_screenshots_trust_seals_grey_does_not_match, docs_screenshots_trust_seals_grey_stale, docs_screenshots_trust_seals_grey_build_failed, docs_screenshots_trust_seals_grey_source_unavailable, docs_screenshots_trust_seals_grey_not_verified_on_this_machine [EXTRACTED 1.00]
- **Colour layered over shape for each seal outcome** — docs_screenshots_trust_seals_trust_seal_sheet, docs_screenshots_trust_seals_trust_seal_palette, docs_screenshots_trust_seals_grey_verified_match, docs_screenshots_trust_seals_grey_does_not_match, docs_screenshots_trust_seals_grey_stale [INFERRED 0.75]
- **Local verdict state flow (six trust states)** — docs_integrate_local_verdict, docs_sdk_trust_state, docs_integrate_list_rows, docs_decisions_adr_26, docs_decisions_adr_28, modules_lez_registry_ui_design_trust_plate [INFERRED 0.85]
- **Listing pointer, manifest and icon pipeline** — docs_decisions_adr_29, docs_listing_listing_manifest, docs_listing_icon_rules, docs_integrate_listing_icon [EXTRACTED 1.00]
- **Guest image ID reproducibility chain** — docs_decisions_adr_25, artifacts_image_id_registry_image_id, docs_cycles_cycle_benchmark [INFERRED 0.85]
- **Verification status outcomes** — verification_status_verified_match, verification_status_mismatch, verification_status_not_verified [INFERRED 0.85]
- **Storage outage degradation states** — docs_screenshots_basecamp_storage_down_home, docs_screenshots_basecamp_storage_down, docs_screenshots_basecamp_table_entry, docs_screenshots_basecamp_table_entry_source_unavailable, docs_screenshots_basecamp_storage_down_outage_rationale [INFERRED 0.75]

## Communities (124 total, 32 thin omitted)

### Community 0 - "offline.rs / MemChain"
Cohesion: 0.05
Nodes (56): resolve(), Chain, ChainError, mem_chain_state_send_wait(), MemChain, reads_loader_header_from_local_stack(), rpc_chain_rejects_bad_url_and_reports_dead_node(), rpc_err() (+48 more)

### Community 1 - "write.rs / Kind"
Cohesion: 0.05
Nodes (68): effect_name(), Msg, Register, Update, Kind, Deployer, ThirdParty, error_tx_reason_maps_guest_panics() (+60 more)

### Community 2 - "ffi/src/lib.rs / dispatch()"
Cohesion: 0.06
Nodes (67): A, a_row_without_a_verdict_has_no_key(), ask(), bad_arguments_are_errors_not_panics(), bad_method_and_bad_json(), call(), call_with(), cfg() (+59 more)

### Community 3 - "marks.rs / Entry"
Cohesion: 0.06
Nodes (78): Internal, Append, Apply, Place, Store, Entry, cfg(), claim() (+70 more)

### Community 4 - "path / src/config.rs"
Cohesion: 0.06
Nodes (34): a_bad_listing_fails_before_the_wallet_or_any_upload(), apply_checks_the_listing_table_before_anything_else(), check_accepts_a_good_listing_from_a_file_or_a_folder(), check_prints_every_problem_and_exits_1(), check_reads_a_manifest_file_and_refuses_an_oversize_one(), dir(), listing_flags_conflict_and_need_each_other(), png_of() (+26 more)

### Community 5 - "flows.rs / runner()"
Cohesion: 0.07
Nodes (27): BASE_FEE, Bench, ENVELOPE, fields(), main(), handle_message(), Env, Hop (+19 more)

### Community 6 - "index.rs / Index"
Cohesion: 0.12
Nodes (37): cache_path(), cfg(), chain_reset_rebuilds_the_index(), corrupt_cache_is_deleted_and_rebuilt(), Counting, entry(), File, finish() (+29 more)

### Community 7 - "e2e-local.sh / cli-smoke.sh"
Cohesion: 0.07
Nodes (38): Demo script guide (docs/demo.md), guide(), j(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, LOGOSCTL_CONFIG_DIR, verify-guide.sh script, wallet() (+30 more)

### Community 8 - "src/limits.rs / Patch"
Cohesion: 0.08
Nodes (42): AUTHOR_LABEL, BIN, BUILDER, check_author_label(), check_build(), check_description(), check_idl_cid(), check_listing_cid() (+34 more)

### Community 9 - "branches.rs / entry()"
Cohesion: 0.08
Nodes (36): A, account(), branch_append_bad_target(), branch_append_sender_is_not_the_author(), branch_apply_bad_patch_even_when_forwarded_unchecked(), branch_apply_bad_target_wrong_receiver(), branch_apply_not_author(), branch_handle_forged_internal_from_a_foreign_program_for_every_variant() (+28 more)

### Community 10 - "src/listing.rs / icon_png()"
Cohesion: 0.06
Nodes (37): icon_cached(), blob_cache_dir(), cached_icon(), cached_icon_at(), CAPTION_MAX, CID_MAX, decode_encode(), DESCRIPTION_MAX (+29 more)

### Community 11 - "AccountId / Input"
Cohesion: 0.09
Nodes (23): Input, Internal, Public, root_addr(), AccountId, pda(), ROOT_SEED, TP_SEED (+15 more)

### Community 12 - "deploy.sh / deploy-fixture.sh"
Cohesion: 0.08
Nodes (30): build-guest.sh script, chain_image_id(), deploy(), deploy(), LEE_WALLET_HOME_DIR, LEE_WALLET_PASSWORD, new(), deploy-fixture.sh script (+22 more)

### Community 13 - "RegError / handler.rs"
Cohesion: 0.12
Nodes (31): Ctx, Effects, Event, append(), apply(), blank_account(), entry_addr(), handle() (+23 more)

### Community 14 - "rust-lib/src/storage.rs / .new()"
Cohesion: 0.09
Nodes (18): a_failed_start_is_held_and_not_retried_at_once(), a_node_that_is_down_is_started_once(), CALL, get_completes_without_any_done_event_and_waits_for_the_whole_file(), get_refuses_content_over_the_cap(), get_that_never_completes_is_unresolvable_timeout(), getidl_through_a_mocked_storage_module_is_available_and_a_timeout_is_unresolvable(), HOLD (+10 more)

### Community 15 - "src/idl.rs / IdlStatus"
Cohesion: 0.09
Nodes (29): depth_ok(), entry(), fetch_checked(), fetch_idl(), fetch_idl_at(), Fetched, Bytes, HashMismatch (+21 more)

### Community 16 - "manifest.rs / plan()"
Cohesion: 0.14
Nodes (19): A, Action, Register, Update, UpToDate, Build, entry(), IMG (+11 more)

### Community 17 - "src/doctor.rs / check()"
Cohesion: 0.13
Nodes (25): word(), builder_tag(), built_in(), BUILT_IN_IMAGE_ID, by(), chain_checks(), Check, checks() (+17 more)

### Community 18 - "src/resolve.rs / resolve()"
Cohesion: 0.15
Nodes (24): cfg(), entry(), Freshness, Fresh, freshness_name(), NotAProgram, Stale, idl_never_fails_the_lookup() (+16 more)

### Community 19 - "cmd/mod.rs / run_send()"
Cohesion: 0.11
Nodes (19): ArchiveFlags, BuildFlags, EXIT_KEY, EXIT_NOT_APPLIED, fee_line(), id_arg(), IdlSource, kind_name() (+11 more)

### Community 20 - "sdk/src/storage.rs / publish_idl()"
Cohesion: 0.14
Nodes (23): ADVERTISE, bare_entry(), canonical_json(), CHUNK, idl_sha256(), pin_entry(), pin_one(), Pinned (+15 more)

### Community 21 - "lez_registry/metadata.json / nix"
Cohesion: 0.08
Nodes (27): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, codegen, lidl, rust (+19 more)

### Community 22 - "author.rs / prepare()"
Cohesion: 0.15
Nodes (24): a_bad_icon_fails_before_any_upload_with_a_plain_message(), a_manifest_file_is_checked_as_a_reader_would(), bad(), Blob, check_listing(), check_lists_every_problem_and_the_caps(), check_manifest(), check_reports_what_a_reader_will_accept() (+16 more)

### Community 23 - "source.rs / fetch_source()"
Cohesion: 0.13
Nodes (19): origin(), announce(), DISCLOSURES, host_of(), VerifyError, entry(), fetch_source(), git_checkout() (+11 more)

### Community 24 - "ManifestError / .validate()"
Cohesion: 0.11
Nodes (20): bad_char(), invalid(), listing_control_characters_are_refused(), listing_every_cap_is_exact(), listing_links_https_only_and_no_tricks(), listing_unknown_keys_are_ignored(), ManifestError, BadChar (+12 more)

### Community 25 - "encode_record() / tests/records.rs"
Cohesion: 0.13
Nodes (21): encode_record(), LAYOUT, Root, State, Account, Root, ThirdParty, root_blob() (+13 more)

### Community 26 - "src/search.rs / by_author()"
Cohesion: 0.24
Nodes (18): print_hits(), account(), acct(), AUTH, author_and_tag_filters(), by_author(), by_author_walks_prev_by_author(), cfg() (+10 more)

### Community 27 - "Store.js / group()"
Cohesion: 0.17
Nodes (17): ADR-0026, ADR-0028, cmp(), group(), hasVerdict(), ADR-0030, ledger(), newerRow() (+9 more)

### Community 28 - "Command / read_args.rs"
Cohesion: 0.10
Nodes (19): Command, About, Apply, Build, Config, Doctor, Idl, List (+11 more)

### Community 29 - "verify.rs / cli/src/main.rs"
Cohesion: 0.15
Nodes (12): Cmd, mark(), mark_line(), mark_lines_name_the_recorded_or_kept_result(), paths(), print(), rerun(), run() (+4 more)

### Community 30 - "integration-module/metadata.json / cmake"
Cohesion: 0.09
Nodes (21): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, dependencies, description, display_name (+13 more)

### Community 31 - "lez_registry_ui/metadata.json / cmake"
Cohesion: 0.09
Nodes (21): category, extra_include_dirs, extra_link_libraries, extra_sources, find_packages, dependencies, description, display_name (+13 more)

### Community 32 - "BlobError / .put()"
Cohesion: 0.23
Nodes (6): BlobError, NotConfigured, Unresolvable, CtlBlobs, path_str(), TmpFile

### Community 33 - "verify/mod.rs / run()"
Cohesion: 0.24
Nodes (17): artifacts(), cfg(), entry(), good_id(), MATCH_MEANS, plant(), run(), run_no_archive() (+9 more)

### Community 34 - "archive.rs / BuildConfig"
Cohesion: 0.25
Nodes (16): BuildConfig, archive(), archive_rebuilds_offline(), cfg(), cfg_for_registry(), collect(), deterministic_and_adds_vendor_config(), err() (+8 more)

### Community 35 - "Failure / fetch_listing_at()"
Cohesion: 0.15
Nodes (18): blob_failure(), checked(), Failure, HashMismatch, Invalid, NotFound, StorageUnavailable, TooLarge (+10 more)

### Community 36 - ".new() / icon_rgba()"
Cohesion: 0.19
Nodes (16): bytes_per_pixel(), chunk(), decode(), enc(), icon_rgba(), listing_failures_have_fixed_distinct_sentences(), listing_icon_accepts_and_normalizes_every_color_type(), listing_icon_animated_png_gives_the_first_frame() (+8 more)

### Community 37 - "Network / pin.rs"
Cohesion: 0.16
Nodes (10): run(), refresh(), Cmd, row(), run(), Cmd, run(), Network (+2 more)

### Community 38 - "ListingManifest / .default()"
Cohesion: 0.20
Nodes (14): Down, Link, listing_available_with_icon_and_cached_after_the_hash_matches(), listing_cached_copy_needs_no_storage(), listing_canonical_form_is_sorted_compact_and_round_trips(), listing_hash_mismatch_leaves_no_file_and_is_checked_before_parsing(), listing_icon_hash_is_checked_before_the_icon_is_returned(), listing_icon_problems_keep_the_text() (+6 more)

### Community 39 - "super / run()"
Cohesion: 0.18
Nodes (7): changed(), Cmd, run(), run(), Cmd, run(), run()

### Community 40 - "Basecamp entry view: source unavailable / Basecamp registry "
Cohesion: 0.14
Nodes (19): Described by: deployer (e2e), Interface (IDL) preview, Basecamp entry view: source unavailable, Source unavailable verification state, lez-registry verify command, Retry and Open Settings actions, Basecamp registry error state, Cannot reach the sequencer error (+11 more)

### Community 41 - "registry_core / time.rs"
Cohesion: 0.16
Nodes (11): id(), run(), fields(), NOW, outcome_window_equals_first_hop_window(), register(), register_sets_window_on_first_hop_only(), stored_timestamps_are_the_signed_now_ms() (+3 more)

### Community 42 - "decode_record() / DecodeError"
Cohesion: 0.16
Nodes (7): decode_record(), DecodeError, Empty, Malformed, UnsupportedLayout, WrongTag, VARIANTS

### Community 43 - "tests/update.rs / upd()"
Cohesion: 0.30
Nodes (15): A, apply_needs_an_existing_entry_and_a_registry_sender(), author_updates_deployer_entry(), author_updates_third_party_entry(), B, bad_patch_is_refused_at_the_author_hop_and_changes_nothing(), bump(), entry_at() (+7 more)

### Community 44 - "plan_listing() / publish_listing()"
Cohesion: 0.21
Nodes (10): config(), Count, LinkSource, ListingSource, manifest_err(), plan_listing(), publish_listing(), put_manifest() (+2 more)

### Community 45 - "registry_sdk / cmd/build.rs"
Cohesion: 0.16
Nodes (6): Cmd, run(), run(), Network uses (docs/network-uses.md), Optional network uses and their off switches, check-no-telemetry.sh script

### Community 47 - "tests/register.rs / register()"
Cohesion: 0.18
Nodes (10): A, fields(), happy_path(), internal_from_wrong_actor_is_forged(), over_long_listing_cid_is_field_too_long(), P, register(), register_copies_the_listing() (+2 more)

### Community 48 - "third_party.rs / reg()"
Cohesion: 0.22
Nodes (13): A, B, entry_at(), fields(), P, pointers_chain_across_mixed_kinds(), Q, reg() (+5 more)

### Community 49 - "rebuild.rs / rebuild_with()"
Cohesion: 0.34
Nodes (10): builder_tag(), check_lock(), docker_ok(), err(), find_docker(), locked_needs_current_lock_and_out_must_be_empty(), rebuild(), rebuild_with() (+2 more)

### Community 50 - "load_config() / cmd/listing.rs"
Cohesion: 0.24
Nodes (11): Action, Check, Get, Push, check(), failed(), get(), problems() (+3 more)

### Community 51 - "Interface IDL status (available, unavailable, matches hash o"
Cohesion: 0.14
Nodes (9): Entry detail with IDL available, Entry detail with IDL unavailable, Entry detail with verified match, Entry detail with mismatch, Basecamp app entry detail (lez-token), Basecamp entry with dead listing pointer (relay), Basecamp entry with hostile listing text, Interface IDL status (available, unavailable, matches hash on chain) (+1 more)

### Community 52 - "ListingChange / plan_for()"
Cohesion: 0.23
Nodes (12): a_dry_run_uploads_nothing_and_still_sees_an_unchanged_listing(), after(), apply_is_idempotent_by_hash_and_uploads_only_what_changed(), blank(), clear_empties_the_pair_and_leave_keeps_it(), ListingChange, Clear, Leave (+4 more)

### Community 53 - "loader.rs / read_header()"
Cohesion: 0.33
Nodes (11): decode_header(), decode_segment(), deployed_elf_walks_the_chain(), encode_header(), Header, header_round_trip_and_rejects(), LOADER_ID, MAX_PROGRAM_SEGMENTS (+3 more)

### Community 54 - "json / check-lgx-manifest.py"
Cohesion: 0.24
Nodes (4): NO_ANALYTICS, run(), main(), read_manifest()

### Community 55 - "cmd/config.rs / run()"
Cohesion: 0.24
Nodes (11): Action, Set, Show, Trust, Untrust, id_arg(), KEYS, print_show() (+3 more)

### Community 56 - "About page / Settings page"
Cohesion: 0.22
Nodes (13): Settings page, Local config file path, Endpoints section, Optional network use toggles, Save and discard controls, Trusted publishers list, About page, Verified badge emblem (+5 more)

### Community 57 - "verify_with() / Report"
Cohesion: 0.33
Nodes (9): good_build(), Opts, P, record(), REG, Report, verify(), verify_with() (+1 more)

### Community 58 - "sha2 / src/events.rs"
Cohesion: 0.21
Nodes (8): NAMESPACE, Registered, .NAME, RegistryEvent, .NAME, selector(), Updated, .NAME

### Community 59 - "down() / .call()"
Cohesion: 0.47
Nodes (3): down(), ModuleBlobs<N>, truthy()

### Community 60 - "EntryFields / tests/limits.rs"
Cohesion: 0.27
Nodes (9): EntryFields, edge(), fields(), limits_limit_is_bytes_not_chars(), limits_listing_cid_names_itself(), limits_required_fields(), limits_string_boundaries(), limits_tags() (+1 more)

### Community 61 - "show.rs / run()"
Cohesion: 0.31
Nodes (8): source_text(), Cmd, freshness(), idl_status(), local_json(), local_json_keeps_local_mark_match_only_and_adds_verdict_and_result(), mark(), run()

### Community 62 - "LEZ Program Registry / resolveProgram method"
Cohesion: 0.20
Nodes (9): resolveProgram method, registry_sdk Rust library, lez_registry Core Module, lez_registry.lidl contract (eleven methods), scripts/demo.sh end-to-end demo, LEZ Program Registry, lez-registry CLI, lez-registry skill: resolve a program through the registry (+1 more)

### Community 63 - "lib.sh / bad()"
Cohesion: 0.29
Nodes (9): assert_eq(), assert_fails(), assert_match(), assert_no_match(), bad(), e2e_close(), e2e_exit(), lib.sh script (+1 more)

### Community 64 - "prop.rs / entry()"
Cohesion: 0.42
Nodes (5): aid(), build(), entry(), kind(), state()

### Community 65 - "Guest image-id reproducibility job / Cycle count benchmark"
Cohesion: 0.20
Nodes (8): build-guest.sh script, Committed image id (artifacts/image_id.txt), Guest image-id reproducibility job, Two-architecture runner matrix (x86_64 and arm64), Registry guest image ID, Cycle count benchmark, Tested run of the verify guide (e2e/verify-guide.sh), Reproducible guest preparation steps

### Community 67 - "CI workflow (ci.yml) / Version pins (LEZ v0.4.0-rc3)"
Cohesion: 0.22
Nodes (8): Format, clippy and test jobs, IDL drift check job, Licence check job (cargo-deny), Telemetry check job (Req 20), Version check job, CI workflow (ci.yml), lez-registry build (pinned builder container), Version pins (LEZ v0.4.0-rc3)

### Community 68 - "cmd/idl.rs / run()"
Cohesion: 0.31
Nodes (6): Action, Check, Get, Push, read(), run()

### Community 70 - "Local verdict (label.verdict) / Local verify results (verifi"
Cohesion: 0.31
Nodes (4): Local verdict (label.verdict), Local verify results (verified.json records), TrustState enum, Trust plate on entry page

### Community 71 - "Trust seal sheet (greyscale) / Trust seal semantic colour ma"
Cohesion: 0.42
Nodes (9): Build failed, Does not match, Not verified on this machine, Source unavailable, Stale, Trust seal sheet (greyscale), Verified match, Trust seal semantic colour mapping (+1 more)

### Community 72 - "registry_core / registry_sdk"
Cohesion: 0.39
Nodes (8): lez-registry, lez_registry, registry, registry_bench, registry_core, registry_ffi, registry_program_tests, registry_sdk

### Community 73 - "tests/config.rs / show()"
Cohesion: 0.39
Nodes (5): run(), set_trust_untrust_persist(), show(), show_json_has_config_trusted_and_disclosures(), verify_needs_a_valid_program_id()

### Community 74 - "write_args.rs / run()"
Cohesion: 0.36
Nodes (5): bad_id_and_missing_wallet_are_plain_errors(), code(), REG, run(), update_help_lists_dry_run()

### Community 75 - "Icons.js / b64decode()"
Cohesion: 0.29
Nodes (3): ADR-0029, b64decode(), decodeIcon()

### Community 76 - "Pattern placement rule (six places) / ADR-30 Store model: ca"
Cohesion: 0.29
Nodes (3): List row verdict, sync and local index, Program mark (identity figure from program ID)

### Community 77 - "ui-contrast.py / cr()"
Cohesion: 0.32
Nodes (3): cell(), cr(), lum()

### Community 79 - "image.rs / image_id()"
Cohesion: 0.39
Nodes (5): artifacts(), deployed_elf_equals_the_artifact(), image_id(), image_id_of_the_committed_artifact(), user_elf()

### Community 80 - "Verdict / rebuild_error()"
Cohesion: 0.29
Nodes (7): rebuild_error(), Verdict, BuildFailed, Match, Mismatch, SourceUnavailable, Stale

### Community 81 - "E2E workflow (e2e.yml) / Core Module build step (Nix, tag or"
Cohesion: 0.33
Nodes (6): Core Module build step (Nix, tag or manual only), Demo job on a clean clone (scripts/demo.sh), End-to-end run (scripts/e2e-local.sh), logosctl install pinned by LOGOSCTL_REV, risc0 tools install at pinned version, E2E workflow (e2e.yml)

### Community 83 - "Six trust states (stale, match, mismatch, build-failed, sour"
Cohesion: 0.29
Nodes (4): Claim hash sha256(image_id, commit, source sha256, build config), Closed list of reason codes, Six trust states (stale, match, mismatch, build-failed, source-unavailable, unverified), Verify verdicts table (Match to BuildFailed, exit codes)

### Community 84 - "load.sh / check()"
Cohesion: 0.33
Nodes (5): check(), HOME, load.sh script, XDG_CACHE_HOME, XDG_CONFIG_HOME

### Community 85 - "scan.rs / Scan"
Cohesion: 0.62
Nodes (5): finds_build_scripts_and_proc_macros(), manifest(), put(), Scan, walk()

### Community 86 - "Listing manifest / Listing and author icon (getListing)"
Cohesion: 0.47
Nodes (3): Listing and author icon (getListing), Listing manifest, Blobs trait

### Community 91 - "KnownTags.js / fold()"
Cohesion: 0.60
Nodes (4): fold(), ADR-0030, known(), norm()

### Community 92 - "ProgramMark.js / grid()"
Cohesion: 0.60
Nodes (4): grid(), ADR-0030, key(), word()

### Community 93 - "ui-icon-fixtures.js / b64encode()"
Cohesion: 0.60
Nodes (4): b64encode(), bytes(), icon(), pixel()

### Community 94 - "LGX packaging job for both Core and UI modules / build-lgx.s"
Cohesion: 0.50
Nodes (4): build-lgx.sh script (nix build .#lgx-portable), LGX packaging job for both Core and UI modules, Linux amd64 and macOS arm64 matrix, Path filter on modules, ffi, sdk and registry_core

### Community 95 - "Deployer entry versus third-party claim / Registry search an"
Cohesion: 0.67
Nodes (3): Registry search and list screenshot, Basecamp home list with verified and unverified cards, Verified on this machine section

### Community 97 - "Platform support matrix / Rebuild verification needs a conta"
Cohesion: 0.50
Nodes (3): Linux and macOS: built in CI, Platform support matrix, Windows and Android: not built, untested

### Community 98 - "Verify rebuilds from source; a match does not prove the code"
Cohesion: 0.50
Nodes (3): Program detail: Overview tab (lez-token fungible token), Registry home with storage outage (cards, stats, verified-on-machine), Verified on this machine (local rebuild matched)

### Community 99 - "Program detail: Registrations tab (deployer vs third-party e"
Cohesion: 0.67
Nodes (3): Program detail: Registrations tab (deployer vs third-party entries), Deployer entry (program's own described entry, listed first), Third-party claim entry (differs from deployer entry)

### Community 100 - "Source unavailable state (fetched archive hash mismatch or f"
Cohesion: 0.67
Nodes (3): Registry own entry with listing file unavailable from storage, Table view search with Source unavailable detail panel, Source unavailable state (fetched archive hash mismatch or fetch failed)

### Community 103 - "seal.svg verified seal / guilloche.svg rosette pattern"
Cohesion: 0.67
Nodes (3): guilloche.svg rosette pattern, lozenge-lattice.svg damask pattern, seal.svg verified seal

## Ambiguous Edges - Review These
- `Stale` → `Build failed`  [AMBIGUOUS]
  docs/screenshots/trust-seals-grey.png · relation: semantically_similar_to

## Knowledge Gaps
- **358 isolated node(s):** `BASE_FEE`, `ENVELOPE`, `NO_ANALYTICS`, `Show`, `Set` (+353 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 596 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **32 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **What is the exact relationship between `Stale` and `Build failed`?**
  _Edge tagged AMBIGUOUS (relation: semantically_similar_to) - confidence is low._
- **Why does `AccountId` connect `AccountId / Input` to `offline.rs / MemChain`, `write.rs / Kind`, `ffi/src/lib.rs / dispatch()`, `marks.rs / Entry`, `path / src/config.rs`, `index.rs / Index`, `src/limits.rs / Patch`, `branches.rs / entry()`, `RegError / handler.rs`, `rust-lib/src/storage.rs / .new()`, `src/idl.rs / IdlStatus`, `manifest.rs / plan()`, `src/resolve.rs / resolve()`, `sdk/src/storage.rs / publish_idl()`, `source.rs / fetch_source()`, `encode_record() / tests/records.rs`, `src/search.rs / by_author()`, `verify/mod.rs / run()`, `registry_core / time.rs`, `tests/update.rs / upd()`, `tests/register.rs / register()`, `third_party.rs / reg()`, `ListingChange / plan_for()`, `sha2 / src/events.rs`, `prop.rs / entry()`?**
  _High betweenness centrality (0.060) - this node is a cross-community bridge._
- **Are the 24 inferred relationships involving `AccountId` (e.g. with `entry()` and `local_mark_with_author_reads_the_third_party_entry()`) actually correct?**
  _`AccountId` has 24 INFERRED edges - model-reasoned connections that need verification._
- **What connects `BASE_FEE`, `ENVELOPE`, `NO_ANALYTICS` to the rest of the system?**
  _358 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `offline.rs / MemChain` be split into smaller, more focused modules?**
  _Cohesion score 0.050432022570975135 - nodes in this community are weakly interconnected._
- **Why does `Entry` connect `marks.rs / Entry` to `offline.rs / MemChain`, `write.rs / Kind`, `ffi/src/lib.rs / dispatch()`, `index.rs / Index`, `src/limits.rs / Patch`, `src/listing.rs / icon_png()`, `AccountId / Input`, `RegError / handler.rs`, `src/idl.rs / IdlStatus`, `manifest.rs / plan()`, `sdk/src/storage.rs / publish_idl()`, `source.rs / fetch_source()`, `encode_record() / tests/records.rs`, `src/search.rs / by_author()`, `archive.rs / BuildConfig`, `tests/update.rs / upd()`, `third_party.rs / reg()`, `ListingChange / plan_for()`, `verify_with() / Report`?**
  _High betweenness centrality (0.047) - this node is a cross-community bridge._
- **Should `write.rs / Kind` be split into smaller, more focused modules?**
  _Cohesion score 0.05175202156334232 - nodes in this community are weakly interconnected._