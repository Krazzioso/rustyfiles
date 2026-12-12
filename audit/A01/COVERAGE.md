# A01 | Scope, evidence and gaps

[Krazzioso/rustyfiles @ 6a651b90f1187b660f433f1b483a3bb721ac860e](https://github.com/Krazzioso/rustyfiles/tree/6a651b90f1187b660f433f1b483a3bb721ac860e) · [Test ledger](TESTING.md) · [Findings](FINDINGS.md)

## What was actually reviewed

This is a targeted source audit of the fork at the assigned commit. The recursive tree contained 1,489 entries, including 1,366 files, 1,008 Rust sources and 67 Swift sources. We compared development with the frozen baseline, checked all three starting refs, the fork's issue and pull listings and workflow-run metadata, and sampled recent history and manifest changes. Only `AGENTS.md` differed from the baseline. There was no upstream import. History was sampled to understand changes, without reconstructing every release or assigning authorship to defects.

- **Depth** means a specific flow was followed from a caller through decisions and outcomes, usually including failure handling and a test or alternate path. It applies only to the named behavior.
- **Partial** means selected functions, contracts, tests, call sites, settings or metadata. A file may support a deep review of one path and only a sample of another. Braces in file lists group names under a shared prefix.
- **Discovered only** is the default for anything outside the identified traces, samples and explicit references. A tree entry, keyword match, successful retrieval, test name, manifest edge or source link by itself earns no assurance. The appendix separates paths with and without a cited line range. This is an evidence index, not a line coverage metric.

## Cross-cutting review

| Scope | Depth and paths |
|---|---|
| Entry, close and restart | Focused on dispatch, active work, ordinary quit, manual restart, update restart and handoff in `crates/rf-app/src/{lib,last_window,installer,status_center}.rs`, `crates/rf-win/src/handover.rs`. Selected command, workspace and settings UI sites. |
| Persistence | Focused on `crates/rf-app/src/{settings_merge,layouts}.rs`, settings destinations, asynchronous saves, window capture and restoration in `settings.rs`, `workspace.rs` and `lib.rs` in the same directory. Sampled transfer rules, diagnostic retention, history sanitizing, organizer persistence and local state snapshots. |
| Additional mutations | Traced duplicate discovery to selection, confirmation and recycle in `crates/rf-win/src/duplicates.rs` and `crates/rf-app/src/disk_dupes.rs`. Traced Flatten and inverse paths in `crates/rf-app/src/ops.rs`. Compared with `crates/rf-core/src/rename.rs` and `crates/rf-app/src/bulk_rename.rs`. |
| Build and governance | Read development `AGENTS.md`, workspace membership, manifests and the relevant Windows, Linux, Mac and release recipes. Sampled `README.md`, `PRIVACY.md`, license and package material. Checked selected integration, inline and capability-dependent test assertions. No legal, license-completeness or binary attestation review. |

## Execution ledger

The ten text assertions completed against the pinned manifest, lock, test-path and CI inputs. The two lock inventories and seven catalog digest fields were checked structurally. Independent JavaScript decision models gave one remaining payload at the common destination ([D01](FINDINGS.md#d01)), an old preference saved last ([R03](FINDINGS.md#r03)), zero scheduled starts over 3,601 ticks ([P01](FINDINGS.md#p01)) and two excess visible rows during a batch append ([P03](FINDINGS.md#p03)). See [Testing](TESTING.md) for runnable logic, assumptions, inspected tests and proposed procedures. No repository code ran. The Windows command host failed to create a process. No result about toolchain availability or compilation follows. Neither head-SHA query yielded a workflow run to rely on.

No application launch, build, native suite, hardware benchmark, installer, shell switch, registry edit, administrator action, third-party system test or access to user files was part of this review. We did not inspect real packages or deployed services. The word “confirmed” in the register applies to the cited behavior with its stated preconditions.

## Priority gaps

1. **Filesystem specialists** need to compare the independent inventory against actual Windows and Mac semantics under interruption, changing identities, device loss, partial listings, Unicode and link aliases. The OS can refuse a call that a model assumes succeeds.
2. **Platform specialists** need separate evidence for COM object lifetimes, Swift bindings, thread affinity, OS service recovery, third-party handlers, ACLs, sign-in and installer cleanup. The review sampled unsafe boundaries and did not prove memory safety, freedom from deadlocks or correct timing.
3. **Build and media specialists** need to inspect external binaries, dependency provenance beyond the locks, shipped signatures, graphics backends and codec behavior. There are 103 Rust example paths. Only named examples received focused review. Most renderer, container and codec implementations, localized text, documentation images and accessory UI files remain outside scope.
4. **Product and performance reviewers** need representative lower-end hardware, network providers, controlled task measurements and user evidence. This review establishes neither a comparative speed ranking nor market exclusivity for a workflow.

## Windows file operations ([D01](FINDINGS.md#d01)–[D11](FINDINGS.md#d11))

- **In depth.** In `crates/rf-win/src/` the main paths in `fastcopy.rs`, `journal.rs`, `fastdelete.rs`, `fastrecycle.rs` and `engine_guard.rs`. In `crates/rf-app/src/` the history model in `undo.rs` and transfer, replay and delete paths in `status_center.rs`. Also `crates/rf-core/src/shelf.rs`. Depth indicates a traced control flow including failure branches. It does not imply every line or every test was reviewed.
- **Selected sections.** Under `crates/rf-app/src/`, `lib.rs`, `ops.rs`, `workspace.rs`, `shelf_view.rs`, `settings.rs`, `i18n_en.rs`, `transfer_view.rs`, `conflict_dialog.rs`, `bulk_rename.rs`, `multi_rename.rs`, `organizer/mod.rs` and `organizer/auto.rs`. Under `crates/rf-win/src/`, `clipboard.rs`, `localized.rs`, `fileops.rs`, `recycle.rs`, `ftp.rs` and `organize.rs`. Under `crates/rf-core/src/`, `transfer.rs`, `rename.rs`, `organize/plan.rs`, `organize/safety.rs` and `organize/store.rs`. Also [`README.md:237-244`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/README.md#L237-L244), [`README.md:276-284`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/README.md#L276-L284) and [`README.md:308-310`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/README.md#L308-L310).
- **Paths traced.** Ordinary paste and Shelf through conflict, copy/rename, fallback, verification, cleanup, history and replay. Folder deletion through direct and shell dispatch, bin restore and redo. Selected alternate writers include flatten, multi-rename and organizer. Coverage does not extend these guarantees to all desktop, virtual-item, device or platform-specific writers.
- **Tests inspected only.** Examples include [`crates/rf-win/src/fastcopy.rs:1521-1574`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1521-L1574) (staged crash with Full), [`crates/rf-win/src/fastcopy.rs:1714-1859`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1714-L1859) (conflicts, single-volume simulation of cross-drive work, altered bytes), [`crates/rf-win/src/fastcopy.rs:1920-1943`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1920-L1943) (already cancelled), [`crates/rf-win/src/fastcopy.rs:1966-2070`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1966-L2070) (partial completion and replay), [`crates/rf-win/src/journal.rs:104-129`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/journal.rs#L104-L129), [`crates/rf-win/src/fastdelete.rs:238-270`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastdelete.rs#L238-L270), [`crates/rf-win/src/recycle.rs:564-595`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/recycle.rs#L564-L595), [`crates/rf-app/src/bulk_rename.rs:634-651`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bulk_rename.rs#L634-L651) and [`crates/rf-win/src/organize.rs:1318-1343`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/organize.rs#L1318-L1343). No filesystem tests were run in this pass. Specialist work remains on multi-volume and SMB failure injection, interruption during real callbacks, cloud placeholders, unusual names, ACLs, streams, shell late completion and bin interoperability in disposable Windows profiles.

## Formats, preview and transfer review

**Depth means a traced path across callers and outcomes.** Even the files in the first group were not audited line by line in full. [F01](FINDINGS.md#f01)–[F10](FINDINGS.md#f10) and the architecture sections give the exact source ranges.

- **In depth.** Windows FTP cut, staging, deletion, drop and paste through `crates/rf-app/src/{ops,shell_view,status_center}.rs` and `crates/rf-win/src/ftp.rs`. Archive listing, temporary copies, extraction control flow, publication and selected rewrite paths through `crates/rf-app/src/archive_view.rs` and `crates/rf-archive/src/{lib,edit,own,parwrite,winrar}.rs`. Ferry send, receive, pairing, cancellation and publication through `crates/rf-app/src/ferry.rs` and `crates/rf-nearby/src/{lib,transfer,tls,trust}.rs`. Table-output lifecycle through `crates/rf-app/src/convert_table.rs` and `crates/rf-convert/src/{lib,table}.rs`.
- **Selected paths.** Under `crates/rf-app/src/`, inspected portions of `lib.rs`, `folder_view.rs`, `workspace.rs`, `ctx_menu.rs`, `settings.rs`, `settings_view.rs`, `sftp_ask.rs`, `transfer_view.rs`, `preview.rs`, `convert_{audio,video,video_helper,documents,cli}.rs`, `look/{app,ipc,mod,window,stream}.rs` and `look/viewers/{archive,video,rd_video}.rs`. Under `crates/rf-win/src/`, sampled `{network,sftp,listing,dnd,fileops,fileinfo,convert,convert_video,preview_host}.rs`. Also sampled `crates/rf-nearby/src/{proto,discovery,identity}.rs`, `crates/rf-archive/src/zipwrite.rs`, `crates/rf-player/src/{source,stream,player}.rs`, `crates/rf-mac/src/{archive,ferry}.rs`, `Cargo.toml`, `README.md` and `PRIVACY.md`.
- **Tests read, none run in this review.** [`crates/rf-archive/src/lib.rs:1931-1954,2197-2296,2334-2342`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-archive/src/lib.rs#L1931-L1954) and [`crates/rf-archive/src/edit.rs:723-755`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-archive/src/edit.rs#L723-L755) cover link handling, output budgets, password retention and immediate cancellation. [`crates/rf-nearby/tests/loopback.rs:58-79,112-143,162-191,229-266`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-nearby/tests/loopback.rs#L58-L79) tests transfer, pairing and retry with pre-seeded partial files. [`crates/rf-player/tests/player.rs:17-69`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-player/tests/player.rs#L17-L69) uses a null audio sink. [`crates/rustdecoder/tests/container_robust.rs:19-30,43-79`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rustdecoder/tests/container_robust.rs#L19-L30) depends on FFmpeg and discards sampled read results. [`crates/rf-win/src/preview_host.rs:1098-1115,1149-1176`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/preview_host.rs#L1098-L1115) conditionally checks a PDF preview process. [`crates/rf-app/src/convert_audio.rs:293-303,319-340`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/convert_audio.rs#L293-L303) returns early if the executable is absent. [`crates/rf-win/src/ftp.rs:357-377`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/ftp.rs#L357-L377) checks names and optionally downloads one file. None of these demonstrates a complete remote move.
- **Outside this trace.** The format-specific RAR and ISO readers, split reader internals, most individual codec and container implementations, real hardware playback, external encoder behavior, actual server/device semantics, alternate filesystem behavior and complete Swift UI paths require separate work. No personal files, live servers, operating-system settings or shell integrations were used.

## Windows integration coverage

Depth here describes source tracing. A focused trace follows the indicated path through its main caller, state transition, external boundary and expected outcome. A sample inspects selected branches or contracts. Neither describes exhaustive line coverage. In the table, Rust paths are relative to the named crate's `src/` directory under `crates/`.

| Area | Depth | Files examined for this purpose | Limits |
| --- | --- | --- | --- |
| Entry, handover and exit | Focused | `rf-launcher` · `main.rs`. `rf-app` · `lib.rs`, `workspace.rs`, `shell/desktop/input.rs`, `shell/desktop/operations.rs`, `shell/desktop/open.rs`. `rf-win` · `single_instance.rs`, `handover.rs`. | Main window, picker and desktop routes. Background consumers and every possible command were outside this trace. |
| Registration, import and removal | Focused | `rf-app` · `installer.rs`, `lib.rs`, `settings_view.rs`, `settings_transfer.rs`. `rf-win` · `default_fm.rs`, `dialog_reg.rs`, `shell_switch.rs`. Repository files `scripts/install.ps1`, `README.md`, `PRIVACY.md`. | Trigger conditions, COM state changes, reversibility and differences between script and callback. No package installation or external installer inspection. |
| Shell and Dock | Focused on ownership and transition order, sampled component internals | `rf-app` · `settings.rs`, `dock_page.rs`, `dock/{mod,host,parts,control}.rs`, `shell/{mod,live,lost_guard,cover,keylayer,trayhost,taskbar_hide,exits}.rs`. `rf-win` · `shellhost/mode.rs`, `taskbar_hide.rs`, `taskbar_autohide.rs`, `dock/system.rs`. | No complete review of rendering, tray compatibility, key combinations, monitor arrangements or native window behavior. |
| Guard | Focused on state machine, fallback and visibility gates | `rf-shellguard` · `main.rs`, `runner.rs`, `machine.rs`, `statefile.rs`, `beside.rs`, `tbctl.rs`, `win/registry.rs`, `machine_tests.rs`, `runner_tests.rs`. | Native adapters sampled. No sign-in, taskbar, recovery or power-loss trial. |
| Startup | Focused on gates, ordering and completion | `rf-app` · `shell/startup.rs`. `rf-win` · `startup/{gate,plan,run,system}.rs`. | Collection and command interpretation were not exhaustively checked. No startup items launched. |
| Dialog and apartments | Focused on activation, modal interaction and transfer. Sampled COM method contracts | `rf-dialog` · `lib.rs`, `ipc.rs`, `proto.rs`. `rf-app` · `picker.rs`. `rf-win` · `sta.rs`, `shell.rs`. | No live host, cross-bitness, ABI, reentrancy, accessibility or packaged-app certification. |
| Optional helper | Focused on task lifecycle, request scope, client checks and stream completion | `rf-elevate` · `main.rs`, `lib.rs`, `wire.rs`, `win.rs`. `rf-app` · `admin_helper.rs`. | No task registration, elevation, real volume read or shared shortcut update. Underlying filesystem parsing and every native API call remain outside this trace. |
| Launch arguments, state queries and release assumptions | Sampled | `rf-app` · `address_cmd.rs`, `quick_commands.rs`, `program_launch.rs`, `shell/desktop/operations.rs`, `state_api.rs`. `rf-win` · `runcmd.rs`, `statepipe.rs`. Repository files `Cargo.toml` and `.github/workflows/release.yml`. | Distinct launch paths, local selection disclosure and profile choices. No interoperability matrix or measurement of actual waits. |

### Test evidence inspected, all unexecuted

- Guard tests model fallback ordering, a failed registry clear, host death, readiness and hung checks in [`crates/rf-shellguard/src/runner_tests.rs:43-82`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-shellguard/src/runner_tests.rs#L43-L82), [`crates/rf-shellguard/src/runner_tests.rs:461-485`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-shellguard/src/runner_tests.rs#L461-L485), [`crates/rf-shellguard/src/runner_tests.rs:601-639`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-shellguard/src/runner_tests.rs#L601-L639), [`crates/rf-shellguard/src/machine_tests.rs:362-398`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-shellguard/src/machine_tests.rs#L362-L398) and [`crates/rf-shellguard/src/machine_tests.rs:448-465`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-shellguard/src/machine_tests.rs#L448-L465).
- Handover tests exercise a leaving primary and refusal to show a window. Desktop delivery models a Boolean sender separately. See [`crates/rf-win/src/handover.rs:854-885`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/handover.rs#L854-L885), [`crates/rf-win/src/handover.rs:957-972`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/handover.rs#L957-L972) and [`crates/rf-app/src/shell/desktop/open.rs:161-193`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/shell/desktop/open.rs#L161-L193).
- Registration tests use scratch registry roots. DLL cleanup uses temporary files and a held handle. See [`crates/rf-win/src/default_fm.rs:326-341`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/default_fm.rs#L326-L341), [`crates/rf-win/src/dialog_reg.rs:84-120`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/dialog_reg.rs#L84-L120) and [`crates/rf-app/src/lib.rs:286-310`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/lib.rs#L286-L310). The ignored live case in [`crates/rf-win/src/taskbar_autohide.rs:111-141`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/taskbar_autohide.rs#L111-L141) touches user state and is excluded from the initial gate.
- Dialog tests exercise event delivery and application-style callbacks. The test build substitutes a canned modal response. Apartment tests cover drag and preview independence and caller timeout. See [`crates/rf-dialog/src/lib.rs:454-457`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-dialog/src/lib.rs#L454-L457), [`crates/rf-dialog/src/lib.rs:1145-1184`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-dialog/src/lib.rs#L1145-L1184), [`crates/rf-dialog/src/lib.rs:1230-1256`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-dialog/src/lib.rs#L1230-L1256) and [`crates/rf-win/src/sta.rs:174-232`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/sta.rs#L174-L232).
- Helper stream tests exercise truncation, mismatched totals and frame bounds in [`crates/rf-elevate/src/wire.rs:358-382`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-elevate/src/wire.rs#L358-L382). These cases do not verify a deployed task or an installed executable's removal.

[W01](FINDINGS.md#w01) to [W07](FINDINGS.md#w07) propose additional tests using isolated fixtures and simulated system services. No repository program, script, test, installer, desktop integration or registry operation was run for this review.

## macOS and Linux review scope

Scope here is specific to the platform review. The independence review separately covers release and add-on paths. Swift filenames below are relative to `macos/Sources/RustyFiles/`. The Rust Mac and Linux source groups are relative to `crates/rf-mac/src/` and `crates/rf-linux/src/` respectively.

- **In depth.** Startup, restoration, transfer, Trash, local state, verification, search and rule planning through `main.swift`, `AppDelegate.swift`, `Transfers.swift`, `FileOps.swift`, `TrashSupport.swift`, `StateAPI.swift`, `Updater.swift`, Mac Rust `lib.rs`, `search.rs`, `organize.rs`, `rename.rs` and `updates.rs`. Build boundaries in `macos/build.sh`, `macos/Package.swift`, `crates/rf-mac/Cargo.toml` and `crates/rf-linux/Cargo.toml`. Linux exports and their three tests in `lib.rs`.
- **Targeted sections.** Tab navigation, selection, action dispatch, polling, settings, rules, integration and tests in `BrowserWindowController.swift`, `FileListController.swift`, `Settings.swift`, `SettingsAdvanced.swift`, `SettingsBehaviour.swift`, `Organizer.swift`, `BulkRename.swift`, `Archives.swift`, `Ferry.swift`, `HyperDownload.swift`, `StatusCenter.swift` and `SelfTest.swift`. Mac Rust `archive.rs`, `diskusage.rs`, `ferry.rs` and `namequery.rs`. Linux `platform.rs` and `stubs.rs`, with emphasis on listing, rename, transfer and unsupported functions. Cross-checks in `crates/rf-core/src/organize/{rule,plan,safety}.rs`, `crates/rf-app/src/organizer/{mod,auto}.rs`, `crates/rf-win/src/organize.rs`, `crates/rf-app/src/lib.rs`, manifests, CI, README platform claims, Mac release script, plist and entitlements.
- **Discovered or skimmed only in this pass.** Other Mac UI files, including `Bookmarks.swift`, `SettingsPagesMore.swift`, `PreviewPane.swift`, `Properties.swift`, `Tags.swift`, `Sidebar.swift` and `Tiles.swift`, localization resources, icon and translation tools, FFI shim, bindgen entry point and independent lockfile. The generated binding and signed package were not inspected as built artifacts.
- **Inspected, never run here.** [`macos/Sources/RustyFiles/SelfTest.swift:20–54,270–327,365–453,455–510,515–563,570–590`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/SelfTest.swift#L20-L54) contains scratch data, real Trash and Undo, disk images, unreadable items, links, dual-pane refresh and object lifetime checks. Fixed delays can confuse unfinished work with a correctly failed operation. Wait for explicit terminal outcomes. A temporary root alone does not isolate the app. Startup hooks precede self-test dispatch, and tests touch standard defaults ([`macos/Sources/RustyFiles/main.swift:3–14`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/main.swift#L3-L14), [`macos/Sources/RustyFiles/AppDelegate.swift:13–41`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/AppDelegate.swift#L13-L41), [`macos/Sources/RustyFiles/SelfTest.swift:208–219,441–445`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/SelfTest.swift#L208-L219)). Use a disposable Mac account and independent app identity after isolation.
- **Bridge and adapter tests inspected.** [`crates/rf-mac/src/lib.rs:598–686`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/lib.rs#L598-L686) covers listing, grouping and item-preserving resort. [`crates/rf-mac/src/archive.rs:197–257`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/archive.rs#L197-L257) exercises ZIP edits and selective extraction. [`crates/rf-mac/src/ferry.rs:416–454`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/ferry.rs#L416-L454) uses two loopback-only Rust peers and a Rust listener, leaving generated Swift callback behavior unverified. [`crates/rf-linux/src/lib.rs:25–87`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-linux/src/lib.rs#L25-L87) covers protected process IDs, no-replace and default-manager stub behavior. No Mac, Linux, FFI, filesystem, signing or timing result is claimed. Prioritize Mac failure injection, rule parity and selection replay before an independent beta. Gate Linux work on explicit capability contracts.

## Windows performance and view correctness

Paths below are relative to `crates/` unless qualified. “Depth” refers to the named execution path within a file. It does not imply that every line of a large module was inspected.

- **Depth.** `rf-app/src/{folder_view,workspace}.rs` for navigation, listing workers, message application, file search and watcher integration. `rf-win/src/{listing,watch,indexer,nameindex,search}.rs` for batching, event delivery, scheduling, lookup, refresh, persisted layout and walk controls. `rf-app/src/image_cache.rs`, `rf-win/src/{thumbs,thumb_disk}.rs`, `rf-core/src/thumbcache.rs` for queueing, response application, charging, disk trim and cancellation. `rf-app/src/{bench,bench_view}.rs` and `rf-win/src/bench.rs` for test selection, fixture isolation, timing, aggregation, result display and cleanup. Both `rf-win/examples/copybench.rs` and `rf-win/examples/copy_bench.rs` for workload and timing differences.
- **Partial.** `rf-app/src/{archive_view,background,fast_start,last_window,launch_prefetch,lib,nav_touch,ops,preview,preview_trace,quick_search,search_pipe,settings,settings_view,status_center,thumb_cache,ui_stall,video_thumb}.rs`, `rf-win/src/{fastcopy,netprobe,usn,wsearch}.rs`, `rf-core/src/{entry,sort}.rs`, `rf-win/examples/{list_bench,search_bench,thumb_disk_bench}.rs`, root `README.md` and `tools/hybrid-bench.ps1`. Focus was on call sites, defaults, data structures, test cases and measurement boundaries. Other probe programs, codec internals, external GPUI implementation, and runtime behavior on macOS, Windows ARM64 and Linux were not evaluated in this performance pass.
- **Executed checks.** Independent in-memory JavaScript models only. [P01](FINDINGS.md#p01) simulated 3,601 one-second ticks from an idle flag with a 1,800-second deadline, applying the swap before the time check. No scan started and the flag stayed set. [P03](FINDINGS.md#p03) simulated 39 batches of 512 with raw index 0 hidden, then one more batch with raw index 19,968 hidden. Appending from visible length gave 20,480 rows versus 20,478 expected, one duplicate and one filtered row. These check the reasoning under specified event orderings. They do not establish scheduling frequency or execute the Rust implementation.
- **Analytical checks.** [P07](FINDINGS.md#p07) at 10,000 small jobs gives 10,100 queue visits for 100 equally populated directories versus 25,010,001 for one 5,000-job directory and 5,000 singletons. A separate 10,000 distinct flat-result case gives 49,995,000 membership comparisons. No elapsed time is inferred.
- **Inspected, unexecuted.** Examples include [`crates/rf-app/src/folder_view.rs:9432–9454`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/folder_view.rs#L9432-L9454), [`crates/rf-app/src/bench.rs:664–687,698–707`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bench.rs#L664-L687), [`crates/rf-win/src/watch.rs:126–194`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/watch.rs#L126-L194), [`crates/rf-win/src/indexer.rs:682–735`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/indexer.rs#L682-L735) and [`crates/rf-win/src/nameindex.rs:1570–1591,1662–1676`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/nameindex.rs#L1570-L1591). The journal-start test can skip when the volume lacks journal support. No benchmark or native test passed or failed in this workstream. A Windows storage specialist should exercise provider delays, cache policy changes and reconnects. A rendering specialist should capture frames, GPU transitions, helper processes and idle use under the isolated plan in [PERFORMANCE.md](PERFORMANCE.md).

## Independence review

- **Traced in depth by path.** Windows startup, scheduling, pending/manual application, first-run integration and add-on stages in `crates/rf-app/src/{installer,addons,addons_page}.rs` with relevant callers in `lib.rs` and `settings_view.rs`. Mac equivalents in `crates/rf-mac/src/updates.rs` and `macos/Sources/RustyFiles/{main,Updater,Addons,AddonsPage}.swift`. Shared updater selection, cache, digest and handoff in `vendor/velopack/src/{app,locator,manager,sources/github,sources/mod}.rs`. Windows and Mac publication paths in `.github/workflows/release.yml`, `macos/build.sh`, `macos/tools/release.sh`, `macos/tools/make-dmg.sh`, catalog snapshot and both lockfiles' Git and RAR selections. Depth applies to these paths, not every function in each file.
- **Targeted portions.** Registration, portable import, shell and helper identities, IPC, settings transfer, calendar, browser hosts, benchmark sharing, notifications, Mac support paths, signing XML, MSIX, script installer, resource metadata, policy files and workflows at the ranges in [INDEPENDENCE.md](INDEPENDENCE.md). No full review of translated files or all protocol consumers.
- **Executed text checks.** Scanned 19 Cargo manifests for Git declarations and six project build scripts for download references. Counted 1,093 root and 348 Mac lock package blocks. Compared all 27 root Git records' requested and resolved revisions, all matched. Mac had zero Git records. Parsed the checked-in catalog, seven listed digest strings were 64 hexadecimal characters and two Mac URLs had a different version label. No artifact bytes or live catalogs were fetched. Individual GitHub workflow metadata queries returned 404 for all seven files, so workflow activation remains unresolved.
- **Inspected, not run.** [`crates/rf-app/src/installer.rs:657-678,789-818`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/installer.rs#L657-L678), [`crates/rf-app/src/addons.rs:631-663`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/addons.rs#L631-L663), [`crates/rf-app/src/hyperdownload.rs:790-808`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/hyperdownload.rs#L790-L808), [`crates/rf-app/src/bench_view.rs:1364-1372`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bench_view.rs#L1364-L1372), [`crates/rf-app/src/settings_transfer.rs:157-171`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_transfer.rs#L157-L171), [`crates/rf-mac/src/updates.rs:100-114`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/updates.rs#L100-L114). The ignored add-on exercise uses an external ZIP. The benchmark payload test can return early with no last results. No installed update, signing, packaging or coexistence test was executed. External updater executables, upstream add-on internals, live signer policy, external build scripts and third-party store listings require separate review.

## Appendix | Where the evidence stops

This package contains 1,056 inline path-and-range references to 288 distinct files. Counts include repeated citations. Paths and line bounds were checked against the pinned tree and source text. That check cannot establish that an interpretation is correct. A separate file list follows for the 1078 paths without line citations. Some of these received metadata or call-site review as described above.

| Directory | Files | With a line citation | Without a line citation |
|---|---:|---:|---:|
| `(root)` | 21 | 8 | 13 |
| `.cargo` | 1 | 1 | 0 |
| `.github` | 12 | 10 | 2 |
| `.signpath` | 2 | 2 | 0 |
| `crates/rf-app` | 348 | 83 | 265 |
| `crates/rf-archive` | 35 | 7 | 28 |
| `crates/rf-convert` | 14 | 3 | 11 |
| `crates/rf-core` | 58 | 11 | 47 |
| `crates/rf-dialog` | 7 | 5 | 2 |
| `crates/rf-elevate` | 7 | 5 | 2 |
| `crates/rf-glass` | 23 | 3 | 20 |
| `crates/rf-jxl` | 9 | 3 | 6 |
| `crates/rf-launcher` | 3 | 3 | 0 |
| `crates/rf-linux` | 4 | 4 | 0 |
| `crates/rf-mac` | 12 | 11 | 1 |
| `crates/rf-nearby` | 9 | 8 | 1 |
| `crates/rf-player` | 23 | 5 | 18 |
| `crates/rf-shellguard` | 43 | 10 | 33 |
| `crates/rf-win` | 414 | 60 | 354 |
| `crates/rustdecoder` | 97 | 3 | 94 |
| `docs` | 37 | 0 | 37 |
| `macos` | 126 | 28 | 98 |
| `packaging` | 15 | 1 | 14 |
| `scripts` | 8 | 3 | 5 |
| `tools` | 11 | 3 | 8 |
| `vendor/velopack` | 27 | 8 | 19 |
| **Total** | **1366** | **288** | **1078** |

### Paths without a line citation

Expand a group to see the remaining paths relative to its directory. The root group contains only top-level files.

<details>
<summary>(root) (13)</summary>

```text
.gitattributes
.gitignore
AGENTS.md
CLAUDE.md
README.de.md
README.es.md
README.fr.md
README.ja.md
README.pt-BR.md
README.ru.md
README.tr.md
README.zh-CN.md
README.zh-TW.md
```

</details>

<details>
<summary>.github (2)</summary>

```text
ISSUE_TEMPLATE/bug_report.yml
pull_request_template.md
```

</details>

<details>
<summary>crates/rf-app (265)</summary>

```text
assets/directlook-small.svg
assets/directlook.ico
assets/directlook.svg
assets/fonts/BricolageGrotesque-Regular.otf
assets/fonts/BricolageGrotesque96pt-SemiBold.otf
assets/fonts/Doto-Black.ttf
assets/fonts/OFL.txt
assets/rustyfiles-small.svg
assets/rustyfiles-wordmark.svg
assets/rustyfiles.ico
assets/rustyfiles.png
assets/rustyfiles.svg
assets/splash.gif
assets/splash.webp
examples/bench_cli.rs
examples/thumb_probe/main.rs
locales/_source.json
locales/af.json
locales/ar.json
locales/be-BY.json
locales/bg.json
locales/ca.json
locales/cs-CZ.json
locales/da.json
locales/de-DE.json
locales/el.json
locales/en-GB.json
locales/es-419.json
locales/es-ES.json
locales/fa-IR.json
locales/fi-FI.json
locales/fil-PH.json
locales/fr-FR.json
locales/he-IL.json
locales/hi-IN.json
locales/hr-HR.json
locales/hu-HU.json
locales/hy-AM.json
locales/id-ID.json
locales/it-IT.json
locales/ja-JP.json
locales/ka.json
locales/km-KH.json
locales/ko-KR.json
locales/lt-LT.json
locales/lv-LV.json
locales/ms-MY.json
locales/nb-NO.json
locales/nl-NL.json
locales/pl-PL.json
locales/pt-BR.json
locales/pt-PT.json
locales/ro-RO.json
locales/ru-RU.json
locales/sk-SK.json
locales/sq-AL.json
locales/sr-Cyrl.json
locales/sv-SE.json
locales/ta.json
locales/th-TH.json
locales/uk-UA.json
locales/vi.json
locales/zh-Hans.json
locales/zh-Hant.json
src/aliases.rs
src/app_icon.rs
src/background.rs
src/bookmarks.rs
src/bookmarks_bar.rs
src/brand.rs
src/calc.rs
src/conflict_dialog.rs
src/convert_defaults.rs
src/convert_ring.rs
src/cut_marks.rs
src/desktop_page.rs
src/disk_usage.rs
src/dock/app_menu.rs
src/dock/backdrop.rs
src/dock/band_backdrop.rs
src/dock/bin_feed.rs
src/dock/cal_view.rs
src/dock/cc_card.rs
src/dock/cc_model.rs
src/dock/control_centre.rs
src/dock/corners.rs
src/dock/drop_hint.rs
src/dock/eject_panel.rs
src/dock/eject_view.rs
src/dock/empty.rs
src/dock/feedback.rs
src/dock/gaps.rs
src/dock/grow_head.rs
src/dock/grow_host.rs
src/dock/grow_view.rs
src/dock/hover_preview.rs
src/dock/icon_levels.rs
src/dock/icons.rs
src/dock/island_menu.rs
src/dock/jump_source.rs
src/dock/left.rs
src/dock/look.rs
src/dock/middle.rs
src/dock/mod.rs
src/dock/notif_model.rs
src/dock/notif_state.rs
src/dock/notif_view.rs
src/dock/own_pins.rs
src/dock/panel.rs
src/dock/panel_more.rs
src/dock/panel_parts.rs
src/dock/parts_status.rs
src/dock/plan.rs
src/dock/popup_win.rs
src/dock/reorder.rs
src/dock/right.rs
src/dock/search.rs
src/dock/side_card.rs
src/dock/size_pref.rs
src/dock/size_slider.rs
src/dock/start.rs
src/dock/start_button.rs
src/dock/start_drag.rs
src/dock/start_folder.rs
src/dock/start_home.rs
src/dock/start_pane.rs
src/dock/start_row.rs
src/dock/status_card.rs
src/dock/sys_menu.rs
src/dock/sysstate.rs
src/dock/task_feed.rs
src/dock/thin.rs
src/dock/tone.rs
src/dock/tray_feed.rs
src/dock/tray_overflow.rs
src/dock/tray_panel.rs
src/dock/tray_source.rs
src/dock/tray_strip.rs
src/dock/tray_tip.rs
src/dock/weather_card.rs
src/dock/weather_text.rs
src/donate.rs
src/downloads_view.rs
src/fluent_menu.rs
src/flyout.rs
src/folder_history.rs
src/folder_view/auto_cols.rs
src/folder_view/compare.rs
src/folder_view/photos.rs
src/folder_view/prop_cols.rs
src/folder_view/sel_duration.rs
src/folder_view/sort_ext.rs
src/git_ui.rs
src/glass.rs
src/glass_watch.rs
src/hash_panel.rs
src/hd_history.rs
src/hotkey_field.rs
src/hover_tip.rs
src/i18n.rs
src/icon_theme.rs
src/icons.rs
src/keymap_editor.rs
src/layout_panel.rs
src/liquid.rs
src/look/geometry.rs
src/look/lyrics.rs
src/look/stream.rs
src/look/system.rs
src/look/trace.rs
src/look/viewer.rs
src/look/viewers/archive.rs
src/look/viewers/compare.rs
src/look/viewers/csv.rs
src/look/viewers/document.rs
src/look/viewers/email.rs
src/look/viewers/font.rs
src/look/viewers/hex.rs
src/look/viewers/image.rs
src/look/viewers/info.rs
src/look/viewers/markdown.rs
src/look/viewers/mod.rs
src/look/viewers/pdf.rs
src/look/viewers/rtl_markdown.rs
src/look/viewers/text.rs
src/look/viewers/text_select.rs
src/look/viewers/zoom.rs
src/nav_touch.rs
src/open_rules_page.rs
src/organizer/editor.rs
src/organizer/page.rs
src/organizer/preview.rs
src/organizer/tests.rs
src/places.rs
src/preview_dock.rs
src/preview_wide.rs
src/prompt.rs
src/prop_chooser.rs
src/properties_view.rs
src/quicklook.rs
src/recycle_settings_view.rs
src/recycle_text.rs
src/recycle_view.rs
src/rtl.rs
src/run_names.rs
src/search_kinds.rs
src/seasonal.rs
src/select_box.rs
src/settings_nav.rs
src/settings_related.rs
src/settings_rows.rs
src/share.rs
src/shell/autoplay.rs
src/shell/cover.rs
src/shell/desktop/actions.rs
src/shell/desktop/args.rs
src/shell/desktop/choices.rs
src/shell/desktop/drop.rs
src/shell/desktop/geometry.rs
src/shell/desktop/label.rs
src/shell/desktop/label_shadow.rs
src/shell/desktop/links.rs
src/shell/desktop/menu_plan.rs
src/shell/desktop/menupoint.rs
src/shell/desktop/menus.rs
src/shell/desktop/mod.rs
src/shell/desktop/names.rs
src/shell/desktop/policy.rs
src/shell/desktop/rename_check.rs
src/shell/desktop/select.rs
src/shell/desktop/shared.rs
src/shell/desktop/size_keys.rs
src/shell/desktop/source.rs
src/shell/desktop/tile.rs
src/shell/desktop/typeahead.rs
src/shell/desktop/view.rs
src/shell/desktop/wall.rs
src/shell/exits.rs
src/shell/keylayer.rs
src/shell/probe.rs
src/shell/switcher/keys.rs
src/shell/switcher/mod.rs
src/shell/switcher/view.rs
src/shell/theme.rs
src/shell/timing.rs
src/shell/trayhost.rs
src/shellless.rs
src/sidebar_tree.rs
src/snip/finish.rs
src/snip/mod.rs
src/snip/notice.rs
src/snip/overlay.rs
src/snip/plan.rs
src/snip/toolbar.rs
src/spring_load.rs
src/suggest.rs
src/tags.rs
src/taskbar_preview.rs
src/text_menu.rs
src/theme.rs
src/themes.rs
src/toolbar_layout.rs
src/torrent_choice.rs
src/update_splash.rs
src/video_thumb_helper.rs
```

</details>

<details>
<summary>crates/rf-archive (28)</summary>

```text
examples/extract_vs.rs
examples/locked_zip.rs
src/iso.rs
src/names.rs
src/rar.rs
src/timeconv.rs
src/tr.rs
src/volume.rs
tests/data/generated/README.md
tests/data/generated/enc-files.rar
tests/data/generated/enc-solid-headers.rar
tests/data/generated/src/a.txt
tests/data/generated/src/klasör/b.bin
tests/data/generated/src/klasör/boş.txt
tests/data/rar4-enc.rar
tests/data/volumes/README.md
tests/data/volumes/src/gürültü.bin
tests/data/volumes/src/küçük.txt
tests/data/volumes/src/metin.txt
tests/data/volumes/vol-enc.part1.rar
tests/data/volumes/vol-enc.part2.rar
tests/data/volumes/vol-enc.part3.rar
tests/data/volumes/vol-solid.r00
tests/data/volumes/vol-solid.r01
tests/data/volumes/vol-solid.rar
tests/data/volumes/vol.part1.rar
tests/data/volumes/vol.part2.rar
tests/data/volumes/vol.part3.rar
```

</details>

<details>
<summary>crates/rf-convert (11)</summary>

```text
src/audio.rs
src/doc.rs
src/doc_read.rs
src/doc_write.rs
src/mp3.rs
src/mp3_tables.rs
src/pdf.rs
src/picture_more.rs
src/table_out.rs
src/text.rs
src/video.rs
```

</details>

<details>
<summary>crates/rf-core (47)</summary>

```text
examples/sortkeys_probe.rs
examples/textload_bench.rs
src/addrcmd.rs
src/dcjpeg.rs
src/desktop/arrival.rs
src/desktop/corners.rs
src/desktop/cover/activation.rs
src/desktop/cover/bare.rs
src/desktop/cover/geometry.rs
src/desktop/cover/mod.rs
src/desktop/cover/plan.rs
src/desktop/cover/showdesktop.rs
src/desktop/cover/zorder.rs
src/desktop/geom.rs
src/desktop/grid.rs
src/desktop/import.rs
src/desktop/items.rs
src/desktop/layout.rs
src/desktop/mod.rs
src/desktop/placement.rs
src/desktop/registry.rs
src/desktop/store.rs
src/desktop/virtuals.rs
src/desktop/wallpaper.rs
src/filediff.rs
src/format.rs
src/hotkey.rs
src/ical.rs
src/media_duration.rs
src/namefilter.rs
src/navtree.rs
src/openrules.rs
src/organize/mod.rs
src/organize/safety.rs
src/organize/summary.rs
src/panecompare.rs
src/previewpane.rs
src/propcols.rs
src/recycle_bin.rs
src/sortkeys.rs
src/tags.rs
src/textload.rs
src/touched.rs
src/tr.rs
src/transfer.rs
src/treemap.rs
src/wintags.rs
```

</details>

<details>
<summary>crates/rf-dialog (2)</summary>

```text
examples/print_pdf.rs
examples/probe.rs
```

</details>

<details>
<summary>crates/rf-elevate (2)</summary>

```text
examples/elevate_probe.rs
src/main.rs
```

</details>

<details>
<summary>crates/rf-glass (20)</summary>

```text
src/capture.rs
src/check.rs
src/cover.rs
src/crossproc.rs
src/engine.rs
src/geom.rs
src/glass.hlsl
src/gpu.rs
src/lens.rs
src/lens_tests.rs
src/look_tests.rs
src/luma.rs
src/rest.rs
src/retry.rs
src/reveal.rs
src/shape_tests.rs
src/spring.rs
src/tests.rs
src/watch.rs
src/wgc.rs
```

</details>

<details>
<summary>crates/rf-jxl (6)</summary>

```text
src/ans.rs
src/bits.rs
src/modular.rs
src/par.rs
src/vardct.rs
src/xyb.rs
```

</details>

<details>
<summary>crates/rf-mac (1)</summary>

```text
src/bin/uniffi-bindgen.rs
```

</details>

<details>
<summary>crates/rf-nearby (1)</summary>

```text
src/proto.rs
```

</details>

<details>
<summary>crates/rf-player (18)</summary>

```text
examples/decode_bench.rs
examples/play_window.rs
examples/wasapi_check.rs
src/audio_out.rs
src/clock.rs
src/convert.rs
src/lib.rs
src/png.rs
src/present.rs
tests/convert.rs
tests/data/h264.mp4
tests/data/hevc.mkv
tests/data/png.mov
tests/data/prores.mov
tests/data/silent.mp3
tests/mp3.rs
tests/present.rs
tests/source.rs
```

</details>

<details>
<summary>crates/rf-shellguard (33)</summary>

```text
examples/taskbar_probe.rs
src/cli.rs
src/dryrun.rs
src/fakes.rs
src/json.rs
src/lib.rs
src/main.rs
src/messages.rs
src/paths.rs
src/sys.rs
src/tbbeside_tests.rs
src/tbctl_tests.rs
src/tbedge_tests.rs
src/tbfakes.rs
src/tbmodel.rs
src/tbwork.rs
src/win/console.rs
src/win/hotkey.rs
src/win/link.rs
src/win/mod.rs
src/win/procs.rs
src/win/registry.rs
src/win/session.rs
src/win/signals.rs
src/win/taskbar.rs
src/win/tbwin.rs
src/win/ui.rs
src/win/workarea.rs
src/winro.rs
tests/real_escape.rs
tests/real_link.rs
tests/real_procs.rs
tests/tb_static.rs
```

</details>

<details>
<summary>crates/rf-win (354)</summary>

```text
examples/assoc_handlers.rs
examples/copy_parts.rs
examples/copy_vs.rs
examples/desktop_icons_probe.rs
examples/desktop_probe.rs
examples/dirsize_bench.rs
examples/diskusage_mem.rs
examples/dock_cost.rs
examples/dock_icon_probe.rs
examples/dock_probe.rs
examples/dock_say.rs
examples/dock_size_live_probe.rs
examples/dock_size_probe.rs
examples/dockmenu_probe.rs
examples/drag_object_cost.rs
examples/dragimage_probe.rs
examples/eject_probe.rs
examples/embedded_probe.rs
examples/glass_capture_check.rs
examples/glass_cover_probe.rs
examples/glass_session_cost.rs
examples/glass_shot.rs
examples/grow_probe.rs
examples/handover_probe.rs
examples/holders_probe.rs
examples/index_build.rs
examples/index_mem.rs
examples/indexer_follow.rs
examples/jumplist_probe.rs
examples/launch_probe.rs
examples/menu_rows.rs
examples/menufix_probe.rs
examples/mft_enum_probe.rs
examples/mft_index.rs
examples/monitors_probe.rs
examples/move_many.rs
examples/open_handover_probe.rs
examples/photos_motw.rs
examples/popup_frame_probe.rs
examples/preview_latency.rs
examples/propcols_probe.rs
examples/psd_thumb.rs
examples/recycle_bench.rs
examples/recycle_probe.rs
examples/search_vs.rs
examples/shell_gaps_probe.rs
examples/shell_live_probe.rs
examples/smallcopy.rs
examples/snip_probe.rs
examples/start_probe.rs
examples/startdrag_probe.rs
examples/startup_probe.rs
examples/switcher_probe.rs
examples/sysstatus_probe.rs
examples/tasklist.rs
examples/thread_cpu.rs
examples/thread_wakes.rs
examples/toasts_probe.rs
examples/transfer_probe.rs
examples/tray_late_probe.rs
examples/tray_spy.rs
examples/tray_strip_probe.rs
examples/trayhost_probe.rs
examples/usn_probe.rs
examples/versions.rs
examples/walk_ids.rs
examples/weather_location_probe.rs
examples/weather_probe.rs
examples/window_leak.rs
examples/winkey_probe.rs
examples/winmove_probe.rs
examples/zoomwatch_probe.rs
src/accent.rs
src/activate.rs
src/apppkg.rs
src/apppkg/vector.rs
src/apps.rs
src/apps_direct.rs
src/appvolume.rs
src/autoplay.rs
src/cert.rs
src/collate.rs
src/compat.rs
src/complete.rs
src/convert_audio.rs
src/convert_documents.rs
src/ctxmenu.rs
src/datefmt.rs
src/dc_thumb.rs
src/design.rs
src/desktop/bare.rs
src/desktop/binwatch.rs
src/desktop/cornerpatch.rs
src/desktop/cover.rs
src/desktop/import.rs
src/desktop/items.rs
src/desktop/mod.rs
src/desktop/monitors.rs
src/desktop/registry.rs
src/desktop/regnotify.rs
src/desktop/render.rs
src/desktop/showdesktop.rs
src/desktop/themewall.rs
src/desktop/wallcache.rs
src/desktop/wallhost.rs
src/desktop/wallpaper.rs
src/desktop/wallwatch.rs
src/desktop_colour.rs
src/device_eject.rs
src/diskusage.rs
src/dock/appmenu.rs
src/dock/attention.rs
src/dock/badges.rs
src/dock/band.rs
src/dock/band_backdrop.rs
src/dock/calendar.rs
src/dock/clock.rs
src/dock/corners.rs
src/dock/covered.rs
src/dock/dragkeys.rs
src/dock/empty_spot.rs
src/dock/fullscreen.rs
src/dock/gaps.rs
src/dock/grow.rs
src/dock/grow_panels.rs
src/dock/hit.rs
src/dock/hover.rs
src/dock/iconload.rs
src/dock/iconpick.rs
src/dock/icons.rs
src/dock/identity.rs
src/dock/island.rs
src/dock/launch.rs
src/dock/layout.rs
src/dock/linkicon.rs
src/dock/magnify.rs
src/dock/mod.rs
src/dock/model.rs
src/dock/monitors.rs
src/dock/ownpins.rs
src/dock/panel.rs
src/dock/pinorder.rs
src/dock/pins.rs
src/dock/power.rs
src/dock/preview.rs
src/dock/resample.rs
src/dock/size.rs
src/dock/size_live.rs
src/dock/spring.rs
src/dock/startapps.rs
src/dock/startdrag.rs
src/dock/startkeys.rs
src/dock/startlist.rs
src/dock/startpage.rs
src/dock/startpane.rs
src/dock/startpins.rs
src/dock/startrecent.rs
src/dock/startuser.rs
src/dock/status_order.rs
src/dock/taskmgr.rs
src/dock/thin.rs
src/dock/toastpos.rs
src/dock/tray_order.rs
src/dock/tray_strip.rs
src/dock/tray_tip.rs
src/dock/triggers.rs
src/dock/winmove.rs
src/dock/winops.rs
src/dock/zoomwatch.rs
src/docs/binary.rs
src/docs/mod.rs
src/drives.rs
src/editors.rs
src/elf.rs
src/embedded_thumb.rs
src/encoding.rs
src/ethernet.rs
src/everything.rs
src/explorer_catch.rs
src/extpin.rs
src/fileactions.rs
src/folder_custom.rs
src/folder_procs.rs
src/foldersize.rs
src/git.rs
src/git_program.rs
src/hash.rs
src/holders.rs
src/hotkey.rs
src/inputlang.rs
src/internet_shortcut.rs
src/jumplist.rs
src/jumplists/appid.rs
src/jumplists/custom.rs
src/jumplists/destlist.rs
src/jumplists/fixture.rs
src/jumplists/lnk.rs
src/jumplists/mod.rs
src/jumplists/tests.rs
src/keys.rs
src/known.rs
src/libraries.rs
src/lockers.rs
src/look/decode.rs
src/look/hook.rs
src/look/keys.rs
src/look/mod.rs
src/look/pdf.rs
src/look/target.rs
src/look/win.rs
src/memory.rs
src/menu_theme.rs
src/mft.rs
src/neighbours.rs
src/ocr.rs
src/openrules.rs
src/osver.rs
src/overlays.rs
src/ownfolder.rs
src/pane_picture.rs
src/pe.rs
src/picker_uia.rs
src/pkgverbs.rs
src/press_activate.rs
src/propcols.rs
src/props.rs
src/psd_thumb.rs
src/recycle_settings.rs
src/removal.rs
src/rotate.rs
src/runfind.rs
src/scrollbars.rs
src/security.rs
src/sendto.rs
src/settingscat.rs
src/share.rs
src/shell_window.rs
src/shellfolder.rs
src/shellhost/appcmd.rs
src/shellhost/input_panel.rs
src/shellhost/minimized.rs
src/shellhost/mod.rs
src/shellhost/probe.rs
src/shellhost/ready.rs
src/shellhost/shellhook.rs
src/shellhost/watch.rs
src/shellhost/workarea.rs
src/shortcut.rs
src/signature.rs
src/snip/capture.rs
src/snip/clip.rs
src/snip/encode.rs
src/snip/escape.rs
src/snip/frame.rs
src/snip/geom.rs
src/snip/mod.rs
src/snip/model.rs
src/snip/place.rs
src/snip/save.rs
src/sound.rs
src/startup/approved.rs
src/startup/collect.rs
src/startup/command.rs
src/startup/mod.rs
src/startup/model.rs
src/startup/runonce.rs
src/stayup.rs
src/switcher/activate.rs
src/switcher/chord.rs
src/switcher/hook.rs
src/switcher/layout.rs
src/switcher/mod.rs
src/switcher/rules.rs
src/switcher/select.rs
src/switcher/session.rs
src/switcher/source.rs
src/switcher/thumbs.rs
src/switcher/watch.rs
src/syncroots.rs
src/sysparams.rs
src/sysstatus/audio.rs
src/sysstatus/bluetooth.rs
src/sysstatus/brightness.rs
src/sysstatus/btaudio.rs
src/sysstatus/inuse.rs
src/sysstatus/media.rs
src/sysstatus/mod.rs
src/sysstatus/network.rs
src/sysstatus/power.rs
src/sysstatus/radio.rs
src/sysstatus/toggles.rs
src/sysstatus/wifi.rs
src/taskbar_progress.rs
src/tasklist.rs
src/toast_post.rs
src/toasts/hint.rs
src/toasts/listener.rs
src/toasts/mod.rs
src/tr.rs
src/tray.rs
src/tray_wire/appbar.rs
src/tray_wire/bytes.rs
src/tray_wire/click.rs
src/tray_wire/dump.rs
src/tray_wire/forward.rs
src/tray_wire/mod.rs
src/tray_wire/notify.rs
src/tray_wire/rect.rs
src/tray_wire/service.rs
src/trayhost/adopt.rs
src/trayhost/clicks.rs
src/trayhost/core.rs
src/trayhost/fakes.rs
src/trayhost/handshake.rs
src/trayhost/host.rs
src/trayhost/lifecycle.rs
src/trayhost/mod.rs
src/trayhost/model.rs
src/trayhost/order.rs
src/trayhost/own_icons.rs
src/trayhost/pixels.rs
src/trayhost/relay.rs
src/trayhost/shared.rs
src/trayhost/stall.rs
src/trayhost/testkit.rs
src/trayhost/traits.rs
src/trayhost/view.rs
src/trayhost/win.rs
src/tree_watch.rs
src/ui_watch.rs
src/usn.rs
src/vfiles.rs
src/volume.rs
src/weather_location.rs
src/wide.rs
src/window.rs
src/winkey/fakes.rs
src/winkey/layer.rs
src/winkey/machine.rs
src/winkey/mask.rs
src/winkey/mod.rs
src/winkey/queue.rs
src/winkey/service.rs
src/winkey/shared.rs
src/workfit.rs
src/wt_profiles.rs
tests/data/look/a.gif
tests/data/look/a.jpg
tests/data/look/a.png
tests/data/look/a.svg
tests/data/look/a.webp
tests/data/look/anim.gif
tests/data/look/rot6.jpg
tests/data/progressive.jpg
```

</details>

<details>
<summary>crates/rustdecoder (94)</summary>

```text
examples/audio_dump.rs
examples/audio_mfts.rs
examples/decode_speed.rs
examples/first_frame.rs
examples/index_time.rs
examples/mpeg2_profiles.rs
examples/mxf_dump.rs
examples/play_av_headless.rs
examples/play_headless.rs
examples/play_window.rs
examples/soak_window.rs
src/annexb.rs
src/audio.rs
src/audio_out.rs
src/av1.rs
src/av1dec.rs
src/avi.rs
src/bits.rs
src/container.rs
src/d3d11.rs
src/decoder.rs
src/dnx.rs
src/dnxdec.rs
src/dnxtables.rs
src/dpb.rs
src/dxva.rs
src/dxva_av1.rs
src/dxva_h264.rs
src/dxva_mpeg2.rs
src/dxva_vp9.rs
src/flac.rs
src/h264.rs
src/h264_dpb.rs
src/h264dec.rs
src/hevc.rs
src/lib.rs
src/mkv.rs
src/mp4.rs
src/mpeg2.rs
src/mpeg2dec.rs
src/mxf.rs
src/nal.rs
src/playback.rs
src/player.rs
src/present.rs
src/prores.rs
src/proresdec.rs
src/ps.rs
src/resample.rs
src/slice.rs
src/ts.rs
src/video.rs
src/vp9.rs
src/vp9dec.rs
src/window.rs
tests/audio.rs
tests/audio_codecs.rs
tests/audio_tracks.rs
tests/avi.rs
tests/common/av.rs
tests/common/contclips.rs
tests/common/ffcompare.rs
tests/common/fragclips.rs
tests/common/mkvclips.rs
tests/common/mod.rs
tests/common/tracks.rs
tests/data/h264_aac.mp4
tests/data/hevc10.mp4
tests/data/hevc10.pps.trace
tests/data/hevc10.sps.trace
tests/data/hevc10_rot.mov
tests/data/xavc_hs.hvcC
tests/data/xavc_hs.pps.trace
tests/data/xavc_hs.sps.trace
tests/deinterlace.rs
tests/dnx.rs
tests/gpu_av1.rs
tests/gpu_hevc.rs
tests/gpu_mpeg2.rs
tests/gpu_vp9.rs
tests/hevc.rs
tests/mkv.rs
tests/mp4.rs
tests/mp4_frag.rs
tests/mp4_frag_decode.rs
tests/mxf.rs
tests/par.rs
tests/playback_av.rs
tests/playback_mpeg2.rs
tests/player.rs
tests/present.rs
tests/prores.rs
tests/ts.rs
tests/window.rs
```

</details>

<details>
<summary>docs (37)</summary>

```text
design/desktop.md
design/dock.md
design/folder-tree.md
design/icon-themes.md
design/preview-pane.md
design/property-columns.md
design/recycle-bin.md
design/rustdecoder.md
design/shell-gaps.md
design/shell-host.md
design/shell-keys.md
design/snip.md
design/tab-terminal-button.md
design/taskbar-hide.md
design/tray-host.md
design/windows-file-explorer-theme.md
forum/afis.png
forum/dock.jpg
forum/hiz.png
forum/ozellikler.png
forum/pencere.jpg
forum/siradaki.png
jumplists.md
nearby-protocol.md
readme/compare-speed.png
readme/copy-speed.png
readme/cover.png
readme/ferry.png
readme/grid.png
readme/projects-dark.png
readme/projects-light.png
readme/shell.png
readme/speed.png
shell-startup.md
switcher.md
themes.md
themes/Solarized/theme.toml
```

</details>

<details>
<summary>macos (98)</summary>

```text
Localization/af.json
Localization/ar.json
Localization/be.json
Localization/bg.json
Localization/ca.json
Localization/cs.json
Localization/da.json
Localization/de.json
Localization/el.json
Localization/en-GB.json
Localization/es-419.json
Localization/es.json
Localization/fa.json
Localization/fi.json
Localization/fil.json
Localization/fr.json
Localization/he.json
Localization/hi.json
Localization/hr.json
Localization/hu.json
Localization/hy.json
Localization/id.json
Localization/it.json
Localization/ja.json
Localization/ka.json
Localization/km.json
Localization/ko.json
Localization/lt.json
Localization/lv.json
Localization/ms.json
Localization/nb.json
Localization/nl.json
Localization/pl.json
Localization/pt-BR.json
Localization/pt-PT.json
Localization/ro.json
Localization/ru.json
Localization/sk.json
Localization/sq.json
Localization/sr.json
Localization/sv.json
Localization/ta.json
Localization/th.json
Localization/tr.json
Localization/uk.json
Localization/vi.json
Localization/zh-Hans.json
Localization/zh-Hant.json
Sources/RustyFiles/AppIcon.swift
Sources/RustyFiles/ArchiveCreate.swift
Sources/RustyFiles/ArchiveDrag.swift
Sources/RustyFiles/Bookmarks.swift
Sources/RustyFiles/BookmarksBar.swift
Sources/RustyFiles/Columns.swift
Sources/RustyFiles/CommandPalette.swift
Sources/RustyFiles/ConnectServer.swift
Sources/RustyFiles/ContextMenus.swift
Sources/RustyFiles/DiskUsage.swift
Sources/RustyFiles/Draw.swift
Sources/RustyFiles/FerryNotifications.swift
Sources/RustyFiles/FileList.swift
Sources/RustyFiles/Finderlike.swift
Sources/RustyFiles/ForeignDrop.swift
Sources/RustyFiles/GitBar.swift
Sources/RustyFiles/HomeView.swift
Sources/RustyFiles/HyperDownloadPage.swift
Sources/RustyFiles/ItemDisplay.swift
Sources/RustyFiles/LayoutFlyout.swift
Sources/RustyFiles/LinkMonitor.swift
Sources/RustyFiles/Lockers.swift
Sources/RustyFiles/MainMenu.swift
Sources/RustyFiles/NavBar.swift
Sources/RustyFiles/PasswordField.swift
Sources/RustyFiles/PreviewPane.swift
Sources/RustyFiles/Properties.swift
Sources/RustyFiles/QuickCommands.swift
Sources/RustyFiles/RightDrag.swift
Sources/RustyFiles/SelectionMarquee.swift
Sources/RustyFiles/SettingsAppearance.swift
Sources/RustyFiles/SettingsLayout.swift
Sources/RustyFiles/SettingsPagesMore.swift
Sources/RustyFiles/Shelf.swift
Sources/RustyFiles/Sidebar.swift
Sources/RustyFiles/SidebarSectionOrderView.swift
Sources/RustyFiles/SpeedTest.swift
Sources/RustyFiles/StatusCenter.swift
Sources/RustyFiles/Swipe.swift
Sources/RustyFiles/Tags.swift
Sources/RustyFiles/Theme.swift
Sources/RustyFiles/Tiles.swift
Sources/RustyFiles/TitleBar.swift
Sources/rf_macFFI/shim.c
icons.txt
tools/core_texts.py
tools/l10n.py
tools/l10n_import.py
tools/l10n_merge.py
tools/make_icon.swift
```

</details>

<details>
<summary>packaging (14)</summary>

```text
msix/Assets/Square150x150Logo.png
msix/Assets/Square44x44Logo.png
msix/Assets/Square44x44Logo.targetsize-16.png
msix/Assets/Square44x44Logo.targetsize-16_altform-unplated.png
msix/Assets/Square44x44Logo.targetsize-24.png
msix/Assets/Square44x44Logo.targetsize-24_altform-unplated.png
msix/Assets/Square44x44Logo.targetsize-256.png
msix/Assets/Square44x44Logo.targetsize-256_altform-unplated.png
msix/Assets/Square44x44Logo.targetsize-32.png
msix/Assets/Square44x44Logo.targetsize-32_altform-unplated.png
msix/Assets/Square44x44Logo.targetsize-48.png
msix/Assets/Square44x44Logo.targetsize-48_altform-unplated.png
msix/Assets/StoreLogo.png
msix/Assets/Wide310x150Logo.png
```

</details>

<details>
<summary>scripts (5)</summary>

```text
i18n_audit.py
i18n_check.py
i18n_merge.py
i18n_source.py
i18n_todo.py
```

</details>

<details>
<summary>tools (8)</summary>

```text
make_icon.py
make_wordmark.py
run-shot.ps1
shot.ps1
splash/make_splash.py
splash/scene.html
splash/server.js
ui.ps1
```

</details>

<details>
<summary>vendor/velopack (19)</summary>

```text
README.md
src/bundle.rs
src/constants.rs
src/file_rotate.rs
src/known_path.rs
src/lib.rs
src/lockfile.rs
src/logging.rs
src/macros.rs
src/misc.rs
src/process_unix.rs
src/process_win.rs
src/sources/file.rs
src/sources/flow.rs
src/sources/gitea.rs
src/sources/gitlab.rs
src/sources/http.rs
src/wide_strings.rs
src/windows_channel_tag.rs
```

</details>
