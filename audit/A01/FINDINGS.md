# A01 | Findings register

[Krazzioso/rustyfiles @ 6a651b90f1187b660f433f1b483a3bb721ac860e](https://github.com/Krazzioso/rustyfiles/tree/6a651b90f1187b660f433f1b483a3bb721ac860e) · [Decision](EXECUTIVE_SUMMARY.md) · [Next steps](ROADMAP.md) · [Test evidence](TESTING.md)

**61 findings.** 21 high, 39 medium and one low. 47 confirmed and 14 strongly supported. Several share causes or affect optional features. These counts describe the review sample, with no estimate of defect density or likelihood per operation.

## How to read the evidence

All entries refer to the commit above. Each link opens the first cited range. Additional ranges in the label refer to the same file. Each entry identifies the surface by its section, title and trace. R covers lifecycle and user decisions, D Windows operations, F formats and transfers, M macOS and Linux, P performance and visible state, W Windows integration and I software distribution and identity.

- **High** means a credible route to loss of data or control of a system function, or release and installation authority that an independent product cannot safely inherit. **Medium** covers narrower, conditional, recoverable or operationally significant failures. **Low** flags a scope or maintenance concern with limited present impact. Severity assumes the stated feature is reached. It is independent of confidence.
- **Confirmed** means the cited source or an executed check directly establishes the behavior as scoped. **Strongly supported** leaves a specific gap such as provider behavior, an event ordering or a final outcome. **Hypothesis** and **Unresolved** mean plausible but unproven, and incomplete or conflicting evidence respectively. Open questions stay in the analyses and verification plan outside this count.
- **Verification** defaults to a static trace. An independent decision model checks a consequence of the stated assumptions only. There were no native runs. Proposed tests are unexecuted. Conditional outcomes such as losing bytes after a successful OS rename are distinguished from the confirmed control path.
- **Effort** is relative and includes regression work. S covers local logic, M crosses components or requires a controlled integration fixture, L changes a persistent contract, multiple providers or OS lifecycle behavior. The [roadmap](ROADMAP.md) groups related changes into larger work items.

## Index by severity

| ID | Severity | Confidence | Observation |
|---|---|---|---|
| [R01](#r01) | High | Confirmed | Two restart commands bypass the normal drain of active jobs |
| [R02](#r02) | High | Strongly supported | Duplicate cleanup can recycle the last live copy |
| [D01](#d01) | High | Confirmed | Two incoming files can replace one another on a Shelf move |
| [D02](#d02) | High | Confirmed | Resuming an unfinished copy can replace a new occupant |
| [D03](#d03) | High | Confirmed | Recovery can report unchecked or unavailable items as complete |
| [D04](#d04) | High | Strongly supported | Cross-volume source removal depends on a weak, time-separated check |
| [D05](#d05) | High | Confirmed | Directory creation and cleanup failures can disappear from the result |
| [D07](#d07) | High | Confirmed | An undo pair cannot describe a replacement, a renamed move or a changed file |
| [F01](#f01) | High | Strongly supported | A staged FTP cut can delete files that never arrived |
| [F02](#f02) | High | Confirmed | Archive rewrites assume ownership of a shared temporary name |
| [M01](#m01) | High | Confirmed | Failed batches can strand changes outside Undo |
| [M02](#m02) | High | Strongly supported | Cross-volume removal relies on a live, incomplete comparison |
| [M06](#m06) | High | Confirmed | A restored search selection can identify a different file |
| [M07](#m07) | High | Confirmed | Automatic organization can run a rule reserved for manual use |
| [W01](#w01) | High | Confirmed | Uninstall can remove the guard while Windows still names it for the next sign-in |
| [W02](#w02) | High | Confirmed | Disabling folder and dialog integration cannot reconstruct earlier per-user registrations |
| [W03](#w03) | High | Confirmed | Dialog registration can mutate shared copies after losing serialization |
| [I01](#i01) | High | Confirmed | A fork package can still select the original project's releases |
| [I02](#i02) | High | Confirmed | First launch and maintenance can alter the other installation's environment |
| [I03](#i03) | High | Confirmed | A mutable upstream catalog remains the add-on authority |
| [I05](#i05) | High | Confirmed | Release destinations and signing rules still mix two publishers |
| [R03](#r03) | Medium | Strongly supported | Serialized saves can commit an older preference last |
| [R04](#r04) | Medium | Confirmed | Restart saves several windows into one automatic session |
| [R05](#r05) | Medium | Confirmed | The script snapshot limits output after doing the selection work |
| [R06](#r06) | Medium | Confirmed | Test success can omit the behavior that needs proof |
| [R07](#r07) | Medium | Strongly supported | Flatten checks for a free name before a replacing rename |
| [D06](#d06) | Medium | Confirmed | Fallback to the shell changes the transfer contract |
| [D08](#d08) | Medium | Confirmed | Redo can leave the next Undo pointing to an obsolete Recycle Bin entry |
| [D09](#d09) | Medium | Strongly supported | A queued organizer plan can outlive permission to run automatically |
| [D10](#d10) | Medium | Strongly supported | A stalled shell rename can be submitted twice |
| [D11](#d11) | Medium | Confirmed | Fast transfers can proceed without a usable recovery record |
| [F03](#f03) | Medium | Confirmed | FTP upload uses different move and failure rules for paste and drop |
| [F04](#f04) | Medium | Confirmed | A usable archive can be reported as complete despite omissions |
| [F05](#f05) | Medium | Strongly supported | Ferry retry checks current files but publishes a whole staging directory |
| [F06](#f06) | Medium | Confirmed | Ferry cancellation can miss a running transfer and leave progress tasks active |
| [F07](#f07) | Medium | Confirmed | Windows Ferry download marking is best effort |
| [F08](#f08) | Medium | Confirmed | Picture conversion and some preview handlers share the file manager's failure boundary |
| [F09](#f09) | Medium | Strongly supported | Cancelling a table conversion can leave an incomplete final-looking file |
| [F10](#f10) | Medium | Confirmed | Protected RAR creation has a different secret-handling contract |
| [M03](#m03) | Medium | Confirmed | Search completion, hit count and visible rows can diverge |
| [M04](#m04) | Medium | Confirmed | A settings export can carry machine-local history |
| [M08](#m08) | Medium | Confirmed | Editing an organizer rule can walk the disk on the UI thread |
| [P01](#p01) | Medium | Confirmed | The periodic rescan can disable itself before it is due |
| [P02](#p02) | Medium | Confirmed | A failed background refresh can present a folder as empty |
| [P03](#p03) | Medium | Confirmed | The large-list streaming shortcut can expose filtered and repeated rows |
| [P04](#p04) | Medium | Confirmed | Speed test can change another file manager's session and close unowned windows |
| [P05](#p05) | Medium | Strongly supported | A changed exclusion list can reuse an index built under the previous policy |
| [P06](#p06) | Medium | Confirmed | The speed ranking admits incomplete observations |
| [P07](#p07) | Medium | Confirmed | File distribution changes copy planning and completion costs by orders of magnitude |
| [P08](#p08) | Medium | Confirmed | Pending rename can put filesystem checks back into rendering |
| [P09](#p09) | Medium | Confirmed | Search can finish without communicating missing results |
| [P10](#p10) | Medium | Strongly supported | A watcher event during initial load can be consumed without a follow-up |
| [W04](#w04) | Medium | Confirmed | A temporary Explorer timeout can discard the user's taskbar restoration record |
| [W05](#w05) | Medium | Strongly supported | The packaged app and optional administrator helper have separate removal paths |
| [W06](#w06) | Medium | Strongly supported | A desktop folder-open request can disappear during main-window shutdown |
| [W07](#w07) | Medium | Confirmed | A failed shell switch still turns on the Dock |
| [I04](#i04) | Medium | Confirmed | Add-on version records can diverge from the artifact or a completed switch |
| [I06](#i06) | Medium | Confirmed | Copying benchmark text can send results to the original site |
| [I07](#i07) | Medium | Confirmed | Portable settings can carry a private calendar subscription |
| [I08](#i08) | Medium | Confirmed | Locked source revisions coexist with different cross-platform dependency sets |
| [M05](#m05) | Low | Confirmed | Linux checks establish a platform layer only |

## Lifecycle, decision state and verification

### R01

**Two restart commands bypass the normal drain of active jobs**

**High · Confirmed** in Windows control flow. Interruption depends on outstanding work and successful handoff. No permanent loss was demonstrated.

Closing the last window can leave the app running or wait for Status Center jobs and quick launches. The command palette and shortcut reach a different path. It asks side processes to stop, spawns a new instance and after 600 ms calls `leave_now`, saves sessions and quits. The gate thereafter accepts leaving regardless of outstanding launch requests. The two-second shutdown wait covers the indexer and DirectLook, not general jobs. The successor can even fail to spawn independently of the scheduled quit. Update buttons take a third path. On successful updater handoff they call `process::exit(0)`. No user restart should silently turn an ordinary operation into a crash recovery case. The transfer journal covers only part of the work.

- Trace the normal path through [`crates/rf-app/src/last_window.rs:28-49`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/last_window.rs#L28-L49), [`crates/rf-app/src/status_center.rs:272-274`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L272-L274) and [`crates/rf-app/src/lib.rs:488-544`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/lib.rs#L488-L544). Compare [`crates/rf-app/src/actions.rs:387-387`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/actions.rs#L387), [`crates/rf-app/src/command_palette.rs:55-55`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/command_palette.rs#L55), [`crates/rf-app/src/workspace.rs:8729-8729`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/workspace.rs#L8729), [`crates/rf-app/src/lib.rs:569-591`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/lib.rs#L569-L591) and [`crates/rf-win/src/handover.rs:252-270`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/handover.rs#L252-L270). The update controls are in [`crates/rf-app/src/workspace.rs:6927-6944`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/workspace.rs#L6927-L6944), [`crates/rf-app/src/settings_view.rs:5589-5598`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_view.rs#L5589-L5598) and [`crates/rf-app/src/status_center.rs:2841-2861`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L2841-L2861), leading to [`crates/rf-app/src/installer.rs:529-562`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/installer.rs#L529-L562).
- **Remedy and test (L).** Gate new writes and ask workers for explicit completed, cancelled or recoverably paused states before accepting restart. Include work outside Status Center such as [`crates/rf-app/src/bulk_rename.rs:204-229`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bulk_rename.rs#L204-L229). Defer or offer cancellation while a conflict needs input. Hold a fake job at each boundary, including a paused job, an unjournaled rename and failed child launch. Require a usable old process or a confirmed successor and recoverable work. Use a fake updater.

### R02

**Duplicate cleanup can recycle the last live copy**

**High · Strongly supported** for loss of the remaining in-place copy. The bin may still allow recovery.

The scan groups by size, content and file identity. The UI prevents selecting all members **of the snapshot**. Only checked paths travel into the recheck. If a sync client removes or changes the one unchecked copy after the scan, the checked file can still qualify. The confirmation continues to promise one copy stays. The recheck uses size, timestamp and attributes, happens before confirmation and cannot establish a surviving identical file. The UI immediately forgets submitted paths even if the deferred delete later fails. The normal nonpermanent route and bin checks reduce the consequence. There is no evidence here of an automatic permanent delete.

- [`crates/rf-win/src/duplicates.rs:209-226`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/duplicates.rs#L209-L226), [`crates/rf-win/src/duplicates.rs:268-286`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/duplicates.rs#L268-L286) and [`crates/rf-win/src/duplicates.rs:308-371`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/duplicates.rs#L308-L371). Follow [`crates/rf-app/src/disk_dupes.rs:127-144`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/disk_dupes.rs#L127-L144), [`crates/rf-app/src/disk_dupes.rs:162-258`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/disk_dupes.rs#L162-L258) and [`crates/rf-app/src/disk_dupes.rs:288-314`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/disk_dupes.rs#L288-L314) into [`crates/rf-app/src/status_center.rs:1783-1785`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L1783-L1785) and [`crates/rf-app/src/status_center.rs:1810-1879`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L1810-L1879). Compare the narrower cases in [`crates/rf-app/src/disk_dupes.rs:573-578`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/disk_dupes.rs#L573-L578) and [`crates/rf-win/src/duplicates.rs:573-583`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/duplicates.rs#L573-L583).
- **Remedy and test (M).** Carry group identity and a keeper into execution. Reopen and validate both sides after confirmation, retain a stable keeper where supported and stop a changed group. Reconcile only completed items. Test removed, rewritten and hard-linked keepers, timestamp-preserving edits, cancellation and bin refusal. Establish provider-specific sharing semantics before promising retention.

### R03

**Serialized saves can commit an older preference last**

**Medium · Strongly supported.** Source plus an independent two-snapshot scheduling model. No timing frequency measured.

A UI change clones all settings and launches a thread. A session snapshot has a separate producer. The save mutex orders workers once they reach it. A delayed earlier snapshot A arriving after B sees B as the new baseline, so an A value different from B looks like a deliberate change back. A stale notification can follow. A later synchronous save of current UI state can repair this. A crash or a follower reading between saves may expose it. Live-slider debouncing only orders its own timers. Separately, the cross-process lock permits unlocked progress on acquisition failure or timeout. Two processes reading the same old file can then publish competing complete files. Unique temporary names address torn writes only.

- [`crates/rf-app/src/settings.rs:2654-2676`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L2654-L2676), [`crates/rf-app/src/settings.rs:2743-2771`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L2743-L2771), [`crates/rf-app/src/settings.rs:2784-2811`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L2784-L2811), [`crates/rf-app/src/workspace.rs:8429-8445`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/workspace.rs#L8429-L8445), [`crates/rf-app/src/settings_merge.rs:125-139`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_merge.rs#L125-L139), [`crates/rf-app/src/settings_merge.rs:177-213`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_merge.rs#L177-L213) and [`crates/rf-app/src/settings_merge.rs:230-265`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_merge.rs#L230-L265).
- **Remedy and test (M).** Order snapshots before dispatch, coalesce superseded updates, explicitly flush the last generation and signal dependent processes only after persistence succeeds. Retry a failed cross-process acquisition with a visible dirty state. Keep per-key merging. Force A to enter after B, overlap an independent writer and hold the file lock past three seconds. Check disk, reload notification and restart. Existing patterns in [`crates/rf-app/src/layouts.rs:111-150`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/layouts.rs#L111-L150) and [`crates/rf-app/src/organizer/mod.rs:135-157`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/organizer/mod.rs#L135-L157) reduce redesign cost.

### R04

**Restart saves several windows into one automatic session**

**Medium · Confirmed** storage cardinality. Whether a single-window restore is intentional is unresolved.

Restart iterates non-picker workspaces. Each replaces the same tab list, pane list, marks, active index and placement in global settings. Startup consumes one list for one window, with named sessions as separate explicit records. At most one of two disjoint workspaces fits. Users lose window context, not files. This qualifies the comment about saving every window. It does not contradict the narrower promise that an individual named session keeps its split panes.

- [`crates/rf-app/src/lib.rs:582-588`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/lib.rs#L582-L588), [`crates/rf-app/src/workspace.rs:776-787`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/workspace.rs#L776-L787), [`crates/rf-app/src/workspace.rs:1479-1506`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/workspace.rs#L1479-L1506), [`crates/rf-app/src/workspace.rs:1631-1652`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/workspace.rs#L1631-L1652) and [`crates/rf-app/src/settings.rs:905-915`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L905-L915). Compare [`README.md:263-266`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/README.md#L263-L266).
- **Remedy and test (S for explicit policy, M for multi-window restore).** Decide whether to persist the focused window or a versioned array. Make the choice visible. Restart with two split windows, a picker and a named session. Verify focus, order and migration from one legacy session.

### R05

**The script snapshot limits output after doing the selection work**

**Medium · Confirmed** work and truncation. A visible stall is a hypothesis. Opt-in only.

The state service excludes pickers and defaults off. Each request asks the UI for every open workspace and tab, including second panes. The 10,000-item cap per pane follows a full allocation, sort and path collection for the selection. For k selected rows that includes O(k log k) sorting and O(k) paths before truncation. A client receives neither a total nor an explicit truncation indicator for this selection. A two-second timeout bounds the caller's wait, without withdrawing the queued request. An automation client treating the answer as complete could silently process a subset.

- [`crates/rf-app/src/settings.rs:1892-1892`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L1892), [`crates/rf-app/src/state_api.rs:21-56`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/state_api.rs#L21-L56), [`crates/rf-app/src/state_api.rs:75-110`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/state_api.rs#L75-L110) and [`crates/rf-app/src/folder_view.rs:6263-6270`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/folder_view.rs#L6263-L6270).
- **Remedy and test (M).** Expose count, completeness, window scope and generation. Bound the row selection before constructing paths and move formatting off UI where possible. Measure UI time and allocated bytes across 9,999, 10,000, 10,001 and 100,000 selected rows, two panes, a timed-out caller and a closed tab. Prohibit mutation based on an incomplete snapshot.

### R06

**Test success can omit the behavior that needs proof**

**Medium · Confirmed** test and workflow structure. Actual capabilities of any particular runner remain unknown.

Windows GPU tests can return normally without a decoder or fixture generator. A real user bin check can also return early. Conversely some tests do touch the current user's environment, and one changes process-global configuration then removes it without restoring an earlier value. A passing job cannot tell the reader which prerequisites were present. The release workflow builds independently from the pull request test workflow. No inference about external repository protections follows.

- [`crates/rustdecoder/tests/gpu_h264.rs:86-98`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rustdecoder/tests/gpu_h264.rs#L86-L98) and [`crates/rustdecoder/tests/gpu_h264.rs:146-160`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rustdecoder/tests/gpu_h264.rs#L146-L160), [`crates/rf-win/src/fastrecycle.rs:372-408`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastrecycle.rs#L372-L408), [`crates/rf-app/src/addons.rs:632-663`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/addons.rs#L632-L663), [`.github/workflows/ci.yml:6-22`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/ci.yml#L6-L22), [`.github/workflows/ci.yml:41-58`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/ci.yml#L41-L58), [`.github/workflows/ci.yml:72-83`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/ci.yml#L72-L83) and [`.github/workflows/release.yml:9-21`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/release.yml#L9-L21), [`.github/workflows/release.yml:59-80`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/release.yml#L59-L80).
- **Remedy and test (M).** Separate pure, isolated OS and hardware lanes. Record executed, skipped with reason, failed and blocked counts. Require explicit comparison counts for advertised codecs and evidence on the exact release tree. Run once with a missing prerequisite and once with a provisioned fixture. The first run must report a gap and the second must compare the expected frames. Check that the parent profile and environment remain unchanged.

### R07

**Flatten checks for a free name before a replacing rename**

**Medium · Strongly supported** for a concurrent collision. No overwrite was reproduced.

Flatten chooses a name with `exists` and then performs a separate `std::fs::rename`. Undo and redo use similar check-then-rename sequences. When no other writer intervenes, numbering works and the command records partial progress. If another application creates a file between the check and the rename, the call lacks the no-replace guarantee already used by the batch renamer. The same repository explicitly distinguishes these operations. Exposure requires a competing writer or an inconclusive presence check. A pre-existing ordinary collision alone is insufficient.

- [`crates/rf-app/src/ops.rs:177-223,227-265,987-1006,1858-1886`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/ops.rs#L177-L223), [`crates/rf-win/src/organize.rs:274-285`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/organize.rs#L274-L285) and [`crates/rf-win/src/fileops.rs:292-296`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fileops.rs#L292-L296). Compare [`crates/rf-app/src/bulk_rename.rs:257-275`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bulk_rename.rs#L257-L275).
- **Remedy and test (S).** Use the existing no-replace primitive at publication. Recompute a free name for forward collisions and report occupied inverse targets. Force a late arrival with a synchronization barrier during all three directions, verify its exact bytes, check that only completed steps enter history and test long names and a case-only conflict on both case modes.

## Windows data integrity and recovery

All D entries refer to `6a651b90f1187b660f433f1b483a3bb721ac860e`. Verification is by source tracing only. The proposed Windows tests below require disposable synthetic fixtures. Consequences conditional on OS calls succeeding or on particular timing are identified separately.

### D01

**Two incoming files can replace one another on a Shelf move**

**High · Confirmed** duplicate destination in the plan. Actual loss depends on two successful Windows renames.

The Shelf deduplicates full paths, so two folders can each contribute a different `report.txt`. When a third folder already has `report.txt`, each incoming item enters the conflict list against that same existing file. The planner reserves fresh names but leaves these conflicts unreserved. The strip's Replace action sends the same decision for both. Resolution emits two replacement jobs for one destination. On the same volume these renames run serially. Both original names can disappear while only the last incoming file survives. The first incoming file was never shown as the object about to be overwritten. This case does **not** require a race. With an initially empty target, the first name is reserved and the second gets numbered.

- Evidence includes [`crates/rf-core/src/shelf.rs:11-38`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-core/src/shelf.rs#L11-L38), [`crates/rf-app/src/shelf_view.rs:201-216`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/shelf_view.rs#L201-L216), [`crates/rf-app/src/workspace.rs:2888-2906`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/workspace.rs#L2888-L2906), [`crates/rf-app/src/status_center.rs:415-419`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L415-L419) and [`crates/rf-app/src/transfer_view.rs:280-292`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/transfer_view.rs#L280-L292). Follow [`crates/rf-win/src/fastcopy.rs:180-207`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L180-L207), [`crates/rf-win/src/fastcopy.rs:224-282`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L224-L282), [`crates/rf-win/src/fastcopy.rs:314-342`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L314-L342), [`crates/rf-win/src/fastcopy.rs:553-567`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L553-L567), [`crates/rf-win/src/fastcopy.rs:643-649`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L643-L649) and [`crates/rf-win/src/fastcopy.rs:836-846`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L836-L846).
- **Fix and verify (M).** Enforce one writer per resolved output across the whole batch before committing jobs. Explicitly disambiguate competing incoming names, including merged subfolders. Test the plan first with two distinct payloads and one existing destination, then test the Shelf on one volume and a copy on two volumes. Include all-Replace, mixed decisions, case variants and the initially free control. Require a retained or explicitly skipped source for every unplaced item.

### D02

**Resuming an unfinished copy can replace a new occupant**

**High · Confirmed** change of overwrite policy in recovery. Windows replacement outcome remains untested.

The journal records destination path, size and replace flag without an identity for a partial output. On Resume, with the source present, a non-restartable job that originally required a free name changes to Replace if that name exists and no finish record survived. A file independently created at that location during downtime meets the same condition as a partial copy. Confirmation covers resuming the batch, without a new conflict decision. Large restartable local files have a distinct continuation branch that also needs ownership checks. This exposure is limited to interrupted work that the user elects to resume.

- Evidence includes [`crates/rf-app/src/status_center.rs:1308-1359`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L1308-L1359), [`crates/rf-win/src/fastcopy.rs:1003-1039`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1003-L1039), [`crates/rf-win/src/fastcopy.rs:1146-1178`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1146-L1178), [`crates/rf-win/src/fastcopy.rs:525-539`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L525-L539), [`crates/rf-win/src/fastcopy.rs:576-593`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L576-L593) and [`crates/rf-win/src/fastcopy.rs:650-662`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L650-L662).
- **Fix and verify (L).** Stage new outputs under exclusively acquired job-owned names, persist identity and original overwrite consent, and publish with no-replace semantics unless the approved occupant still matches. Require an explicit decision for ambiguous older journals. Simulate interruption before a first write, after staging and after publication before a finish record. Add or edit the destination between phases. The new payload must remain untouched absent renewed consent. Repeat above the restart threshold.

### D03

**Recovery can report unchecked or unavailable items as complete**

**High · Confirmed** control flow, with device behavior pending.

The English prompt promises a fresh comparison. For an ordinary copy the default is Off. A recorded job with both paths present joins `already`, then `check` immediately returns no failures under Off. Separately, any source metadata error is treated as absence for copies and renames. That skips even an unfinished copy with no destination. A disconnected drive can therefore produce an empty runnable list, a successful finish and removal of the recovery file, with work left to do. The missing-source assumption is understandable after a completed move, but a read error provides no evidence of completion. A valid journal alone cannot resolve missing files.

- Evidence includes [`crates/rf-app/src/i18n_en.rs:762-763`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/i18n_en.rs#L762-L763), [`crates/rf-app/src/settings.rs:1925-1932`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L1925-L1932), [`crates/rf-win/src/fastcopy.rs:1144-1197`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1144-L1197), [`crates/rf-win/src/fastcopy.rs:792-794`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L792-L794), [`crates/rf-win/src/fastcopy.rs:892-926`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L892-L926), [`crates/rf-win/src/fastcopy.rs:1221-1247`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1221-L1247) and [`crates/rf-win/src/fastcopy.rs:991-996`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L991-L996).
- **Fix and verify (L).** Represent missing, inaccessible, changed, published and source-removed states explicitly. Reconcile both ends for every resumed job, disclose the check level and retain unresolved work. Use a recorded copy with a changed destination under Off, an unavailable source before first write, a genuinely completed move and a transient permission failure. The first two must never appear as verified successes. Compare the Full-only recovery fixture at [`crates/rf-win/src/fastcopy.rs:1521-1574`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1521-L1574).

### D04

**Cross-volume source removal depends on a weak, time-separated check**

**High · Strongly supported** loss scenario. The comparison and deletion rules are confirmed in source.

Fast moves that copy then remove promote Off to Quick. Quick accepts equal lengths and modification times within two seconds on every filesystem. An existing test intentionally shows changed bytes passing Quick. The optional source handle covers the copy call for files of at least 1 MiB if acquired, allows writes and is released before final verification. Deletion later uses a list of paths after the entire check phase. An editor saving a changed version in the interval can leave the copied version as the only survivor. Full compares the main byte stream, improving detection before cleanup, but does not bind cleanup to the checked object. The organizer has a separate cross-drive path with a preflight check, staged copy, no-replace publish and source removal without readback.

- Evidence includes [`crates/rf-win/src/fastcopy.rs:506-535`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L506-L535), [`crates/rf-win/src/fastcopy.rs:892-917`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L892-L917), [`crates/rf-win/src/fastcopy.rs:1221-1268`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1221-L1268), [`crates/rf-win/src/fastcopy.rs:1291-1315`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1291-L1315), [`crates/rf-win/src/fastcopy.rs:1840-1859`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1840-L1859), [`crates/rf-win/src/fastdelete.rs:96-123`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastdelete.rs#L96-L123), [`crates/rf-win/src/organize.rs:274-321`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/organize.rs#L274-L321) and [`crates/rf-win/src/organize.rs:348-405`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/organize.rs#L348-L405).
- **Fix and verify (L).** Require stronger evidence before irreversible removal than for ordinary copying. Bind cleanup to the source version and destination publication, preserve the source on uncertainty and make the metadata/stream contract explicit. Test same-length edits with unchanged time, a save after verification, destination removal, timestamp rounding and unavailable media. Use deterministic phase barriers on synthetic data and compare independently captured file identities and bytes. Measure readback costs separately for copies and moves.

### D05

**Directory creation and cleanup failures can disappear from the result**

**High · Confirmed** error propagation gap. Loss of an empty directory is conditional on a denied creation and successful source cleanup.

A newly planned directory has a creation request and an undo pair even if it has no child jobs. A failed creation only logs a warning or is ignored for AlreadyExists. Without a file job to fail, a cross-volume move can subsequently remove the empty source directory despite no destination directory having been made. Directory iteration also flattens entry errors. A successful copy can omit an unreadable entry. Conversely, when a verified source file cannot be removed, the cleanup failure is only logged and the UI can show Done with duplicate files. Intentionally skipped contents also keep parents nonempty, so treating every retained directory as an error would be incorrect.

- Evidence includes [`crates/rf-win/src/fastcopy.rs:243-262`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L243-L262), [`crates/rf-win/src/fastcopy.rs:287-310`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L287-L310), [`crates/rf-win/src/fastcopy.rs:706-713`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L706-L713), [`crates/rf-win/src/fastcopy.rs:778-794`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L778-L794), [`crates/rf-win/src/fastcopy.rs:901-926`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L901-L926), [`crates/rf-win/src/fastdelete.rs:100-123`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastdelete.rs#L100-L123) and [`crates/rf-app/src/status_center.rs:746-757`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L746-L757).
- **Fix and verify (M).** Track directory creation and walk results alongside file results, with ownership and explicit reasons for retained sources. Remove only successfully transferred directories that remain empty. Inject failed empty-directory creation, an entry iteration error, an existing non-directory and a held source after copy. Assert both trees, the reported residual list and the undo record. Keep a deliberately skipped child as a separate control.

### D06

**Fallback to the shell changes the transfer contract**

**Medium · Confirmed** loss of information at the handoff. Actual shell prompts depend on Windows and the provider.

When a single job fails, the engine retains only its source and destination parent. A user-selected alternative filename is lost. The shell gets a null new name and negotiates its own outcome. This child tracker forwards pause, cancel and progress but keeps results separate. A top-level failed job has already lost its fast-engine undo pair, so shell success can leave the application without an inverse. Whole-item shell transfers use the main tracker, but neither shell route enters the fast engine's byte comparison list. The README's byte verification capability needs a scope indicator wherever the app cannot provide it.

- Evidence includes [`README.md:240-242`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/README.md#L240-L242), [`crates/rf-win/src/fastcopy.rs:325-341`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L325-L341), [`crates/rf-win/src/fastcopy.rs:772-794`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L772-L794), [`crates/rf-win/src/fastcopy.rs:876-897`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L876-L897), [`crates/rf-win/src/fastcopy.rs:929-938`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L929-L938), [`crates/rf-win/src/fastcopy.rs:1410-1423`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1410-L1423), [`crates/rf-win/src/fileops.rs:120-145`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fileops.rs#L120-L145) and [`crates/rf-app/src/status_center.rs:1130-1162`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L1130-L1162).
- **Fix and verify (L).** Carry the intended full path, conflict decision, verification requirement and operation ID across adapters. Reconcile actual results without double-counting a parent directory. Ask before changing the agreed semantics. Inject one denied direct write with a successful fake shell response, for a top-level renamed copy and a merged child. Verify exact names, undo coverage and the absence of a Full claim for unchecked data. Validate actual COM behavior separately.

### D07

**An undo pair cannot describe a replacement, a renamed move or a changed file**

**High · Confirmed** inverse mismatch. Subsequent edits and shell recycle outcomes determine impact.

The application records path pairs for both fresh and replacing transfers. Copy undo requests recycling whatever now occupies the destination. It has no saved prior destination to reinstate and no identity check for intervening changes. A newly copied folder can have acquired unrelated children. Move undo retains only the old parent and sends the new path there, so a file renamed by Keep both can return with its numbered name. The same omission affects redo. Pairs can also be pushed before successful verification or source removal, including on partial runs. This is especially consequential when the user invokes Undo after an error.

- Evidence includes [`crates/rf-win/src/fastcopy.rs:314-342`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L314-L342), [`crates/rf-win/src/fastcopy.rs:781-794`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L781-L794), [`crates/rf-win/src/fastcopy.rs:863-867`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L863-L867), [`crates/rf-app/src/status_center.rs:1142-1163`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L1142-L1163), [`crates/rf-app/src/undo.rs:118-146`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/undo.rs#L118-L146), [`crates/rf-app/src/undo.rs:189-199`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/undo.rs#L189-L199) and [`crates/rf-app/src/status_center.rs:1810-1874`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L1810-L1874).
- **Fix and verify (L).** Store actual per-item effects, exact names, identity and change evidence. Preserve a displaced version under an explicit retention policy or mark that part irreversible before confirmation. Reject blind replay on changed contents. Test Copy → Replace → Undo, Move → Keep both → Undo → Redo, edits to an output tree and a failed verification. Compare the full original and resulting manifests, including unrelated items.

### D08

**Redo can leave the next Undo pointing to an obsolete Recycle Bin entry**

**Medium · Confirmed** stale history. A subsequent restore fails if the bin issues a different path.

Undo moves a record to Redo before its worker completes. Redo directly pushes the old record back and reissues recycle with recording disabled. Fast recycle generates a new bin name and returns the actual pair, but this record is discarded. A second Undo asks for the first bin name. Missing entries count as gone and a partial restore can still return success if at least one item was restored. The file can remain recoverable through the Recycle Bin itself. A related issue affects grouped renames, which execute a swap-safe plan but publish individual rename inverses.

- Evidence includes [`crates/rf-app/src/undo.rs:118-123`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/undo.rs#L118-L123), [`crates/rf-app/src/undo.rs:147-166`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/undo.rs#L147-L166), [`crates/rf-app/src/undo.rs:176-202`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/undo.rs#L176-L202), [`crates/rf-app/src/status_center.rs:1851-1874`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L1851-L1874), [`crates/rf-win/src/fastrecycle.rs:210-233`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastrecycle.rs#L210-L233), [`crates/rf-win/src/recycle.rs:213-248`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/recycle.rs#L213-L248), [`crates/rf-core/src/rename.rs:331-352`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-core/src/rename.rs#L331-L352) and [`crates/rf-app/src/bulk_rename.rs:246-277`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bulk_rename.rs#L246-L277).
- **Fix and verify (M).** Commit history transitions on completion using fresh receipts, with a pending state, a residual list for incomplete work and one inverse plan for swaps. A fake bin should issue different names on every recycle. Require Delete → Undo → Redo → Undo to recover the same bytes. Repeat with a cancelled restore, a partially missing batch and a two-name swap. Check labels and stack state after each callback.

### D09

**A queued organizer plan can outlive permission to run automatically**

**Medium · Strongly supported** ordering issue, limited to opt-in rules. Timing and intended treatment of pending work need validation.

Turning off automation updates watches and pending inputs. A task already computing a plan has cloned its rules. The completion callback filters against those old automatic rule IDs and can submit a fresh run without confirming the current switch or rule revision. Files still pass the runner's normal eligibility checks. A user can therefore disable a rule while it is planning and still see the resulting move or recycling operation begin.

- Evidence includes [`crates/rf-core/src/organize/store.rs:14-28`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-core/src/organize/store.rs#L14-L28), [`crates/rf-app/src/organizer/mod.rs:114-121`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/organizer/mod.rs#L114-L121), [`crates/rf-app/src/organizer/auto.rs:54-76`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/organizer/auto.rs#L54-L76), [`crates/rf-app/src/organizer/auto.rs:183-225`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/organizer/auto.rs#L183-L225), [`crates/rf-app/src/organizer/auto.rs:229-290`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/organizer/auto.rs#L229-L290) and [`crates/rf-app/src/organizer/mod.rs:443-466`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/organizer/mod.rs#L443-L466).
- **Fix and verify (M).** Add a configuration generation to the plan and revalidate it before dispatch. Discard stale plans, clear the running flag and recompute only for current rules. Define how active work stops separately. Pause a synthetic plan before completion, disable or change its rule, then release it. Expect zero old actions and successful later processing of new events.

### D10

**A stalled shell rename can be submitted twice**

**Medium · Strongly supported** duplicate dispatch. A second successful rename is not established.

The supervisor times out a quiet startup but leaves its worker alive. The first rename pass normally retries with shell error UI on failure. A startup timeout with no recorded in-use failure also falls through to that retry. The first request may still finish, causing conflicting results or unnecessary prompts. The 60-second limit only covers a silent startup and stops applying after the engine signals life. It does not bound an entire operation.

- Evidence includes [`crates/rf-win/src/engine_guard.rs:192-229`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/engine_guard.rs#L192-L229), [`crates/rf-win/src/engine_guard.rs:232-263`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/engine_guard.rs#L232-L263), [`crates/rf-win/src/fileops.rs:73-78`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fileops.rs#L73-L78), [`crates/rf-win/src/fileops.rs:229-256`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fileops.rs#L229-L256) and [`crates/rf-app/src/ops.rs:1165-1205`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/ops.rs#L1165-L1205).
- **Fix and verify (M).** Treat a live, timed-out worker as an unknown outcome. Never auto-retry until a terminal result or explicit reconciliation. Extend the fake delayed worker in [`crates/rf-win/src/engine_guard.rs:319-330`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/engine_guard.rs#L319-L330) to cover the rename caller, count submissions and release a late success. Keep the normal, conclusively failed permission retry as a control.

### D11

**Fast transfers can proceed without a usable recovery record**

**Medium · Confirmed** in source. Whether the user encounters an interruption during this degraded state is unknown.

The writer returns errors for create, record and sync. If initial creation or plan synchronization fails, the caller can still start the workers with no journal. Later completion writes and flushes ignore their errors. The final job state does not distinguish durable progress from a successful transfer whose recovery record failed. A later interruption can leave no resumable job or a stale replay point. Successful delivery remains possible. This is a recoverability limitation, independent of the correctness of CRC parsing.

- [`crates/rf-win/src/journal.rs:28-49,54-92`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/journal.rs#L28-L49), [`crates/rf-win/src/fastcopy.rs:682-700,737-760,966-997,1003-1039`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L682-L700) and [`crates/rf-app/src/status_center.rs:1289-1321`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L1289-L1321).
- **Fix and verify (M).** Define which operations require durable intent. Defer destructive steps if required records cannot be written, and show a clear limitation for a copy allowed to proceed. Inject failures at create, plan flush, item append, final flush and close. Compare the interrupted inventory with what recovery offers. Repeat successful and refused replays and retain the torn-tail test in [`crates/rf-win/src/journal.rs:105-129`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/journal.rs#L105-L129).

## Remote transfers, archives, previews and conversion

### F01

**A staged FTP cut can delete files that never arrived**

**High · Strongly supported · Windows FTP and virtual device moves · Static trace.** The deletion rule is confirmed. Permanent loss depends on the remote listing, the move of the temporary copy and server permissions.

- **Evidence.** [`crates/rf-app/src/folder_view.rs:10273-10275`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/folder_view.rs#L10273-L10275), [`crates/rf-app/src/ops.rs:306-325`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/ops.rs#L306-L325), [`crates/rf-app/src/shell_view.rs:141-214`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/shell_view.rs#L141-L214), [`crates/rf-win/src/ftp.rs:159-183,202-254,274-298`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/ftp.rs#L159-L183), [`crates/rf-win/src/listing.rs:183-204`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/listing.rs#L183-L204).
- **Mechanism and effect.** Cut downloads an FTP selection into a temporary folder. Recursive download deliberately skips child names unsuitable for Windows. Listing also stops on any next-entry error. After every top-level temporary copy disappears, the cut monitor invokes a fresh recursive delete on the original URLs. A child skipped on download, or a new child created before the paste finishes, can be deleted from the server without a destination copy. The one-hour limit and clipboard checks do not prove delivery. Virtual phone items use the same disappearance test with a permanent shell delete request ([`crates/rf-app/src/shell_view.rs:55-101,216-235`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/shell_view.rs#L55-L101)). The FTP-specific omission is not established for phones.
- **Action.** Offer copy only for staged exports immediately (S). Require an explicit, verified per-item transfer receipt and unchanged source identity before deleting anything (L). If a provider cannot prove these, leave the originals in place.
- **Validate.** Use a fake provider with a skipped name, interrupted listing, late addition, partial paste, inaccessible staging path and unrelated temporary cleanup. Assert zero delete requests for unproven items. Repeat with an isolated Windows clipboard and simulated device adapter.

### F02

**Archive rewrites assume ownership of a shared temporary name**

**High · Confirmed · Shared archive writing · Static trace.** An unrelated writable sibling can be removed even with just one job. Concurrent outcomes depend on timing and file sharing.

- **Evidence.** [`crates/rf-app/src/archive_view.rs:128-181,240-259`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/archive_view.rs#L128-L181), [`crates/rf-app/src/status_center.rs:618-641,698-707`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L618-L641), [`crates/rf-archive/src/edit.rs:283-287,304-358,369-405`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-archive/src/edit.rs#L283-L287), [`crates/rf-archive/src/lib.rs:1520-1575,1692-1702,1810-1817`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-archive/src/lib.rs#L1520-L1575), [`crates/rf-archive/src/zipwrite.rs:287-298`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-archive/src/zipwrite.rs#L287-L298).
- **Mechanism and effect.** The Windows writer count suppresses watcher reloads. It permits two operations on the same archive. Rewrite removes an existing `.part` sibling as stale. The shared creation helper also removes that path before exclusive creation, including on the new ZIP route. A legitimate file already there can be lost. Two edits may conflict in cleanup or publish a result based on an old version. The final rename alone cannot serialize those edits.
- **Action (M).** Reserve unique same-directory work files exclusively, tie cleanup to ownership, serialize edits by file identity, and reject a changed original before publication. Distinguish no-replace creation from intentional replacement.
- **Validate.** Keep an unrelated sibling byte-identical through success, failure and cancellation. Pause two edits after reading the same source and require both changes or an explicit conflict. Also change the original externally before publication. Exercise Windows sharing modes and macOS rename behavior. [`crates/rf-archive/src/edit.rs:748-755`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-archive/src/edit.rs#L748-L755) covers immediate cancellation only.

### F03

**FTP upload uses different move and failure rules for paste and drop**

**Medium · Confirmed · Windows transfer dispatch · Static trace.**

- **Evidence.** [`crates/rf-app/src/folder_view.rs:8647-8658`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/folder_view.rs#L8647-L8658), [`crates/rf-app/src/workspace.rs:7457-7488,7540-7558`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/workspace.rs#L7457-L7488), [`crates/rf-app/src/ops.rs:280-286,593-618,1921-1929`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/ops.rs#L280-L286), [`crates/rf-win/src/dnd.rs:314-339`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/dnd.rs#L314-L339), [`crates/rf-app/src/status_center.rs:886-890,1037-1105`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L886-L890), [`crates/rf-win/src/ftp.rs:258-272,320-330`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/ftp.rs#L258-L272), [`crates/rf-win/src/fileops.rs:191-219`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fileops.rs#L191-L219).
- **Mechanism and effect.** Clipboard paste ignores move intent, logs upload errors and refreshes. A move-capable drop can instead upload the tree and request recycling of the local roots. All remote directory-creation errors are logged and ignored. An empty subdirectory that failed to be created has no later file upload to report the failure. The worker ignores the tracker, bypasses local copy verification and discards the deletion Boolean before reporting success. Regular file upload errors do propagate on the drop route.
- **Action (M).** Route both entry points through one copy-only job pending verified moves. Verify an existing remote directory before accepting a creation error. Report cancellation, skipped items and source cleanup separately.
- **Validate.** Compare paste and Shift-drop against a simulated backend with a refused empty directory, an existing directory, failed file upload and aborted local recycle. No successful move may be reported with a missing directory or retained source.

### F04

**A usable archive can be reported as complete despite omissions**

**Medium · Confirmed · Compression and conversion · Static trace.**

- **Evidence.** [`crates/rf-archive/src/lib.rs:1334-1405,1471-1499,1534-1568`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-archive/src/lib.rs#L1334-L1405), [`crates/rf-archive/src/winrar.rs:177-198,221-235`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-archive/src/winrar.rs#L177-L198), [`crates/rf-app/src/status_center.rs:1531-1580,1612-1645`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L1531-L1580).
- **Mechanism and effect.** The native collector rejects some root errors but discards individual enumeration errors and skips descendants whose metadata cannot be read. It intentionally skips reparse points. Archive conversion also flattens directory-entry results. The external RAR route treats warning code 1 as success and counts planned items. The Windows job reduces successful statistics to a Boolean. A user relying on the result as a complete backup can miss omissions. These operations themselves retain their original inputs under ordinary conditions.
- **Action (M).** Return itemized exclusions, read failures and external warnings. Keep link exclusions and never convert a partial enumeration into unqualified success. Expose the actual destination and a partial status in the UI.
- **Validate.** Simulate one failed child metadata call, one skipped link, an unreadable directory entry and a RAR adapter returning warning status. Compare the expected and archived manifests and require an explicit explanation for each difference.

### F05

**Ferry retry checks current files but publishes a whole staging directory**

**Medium · Strongly supported · Shared nearby transfer · Static trace.**

- **Evidence.** [`crates/rf-nearby/src/transfer.rs:30-66,358-367,393-432,435-507,513-541,639-673`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-nearby/src/transfer.rs#L30-L66), [`crates/rf-nearby/tests/loopback.rs:229-266`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-nearby/tests/loopback.rs#L229-L266), [`README.md:351-353`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/README.md#L351-L353).
- **Mechanism and effect.** Resuming a folder reuses its unfinished top-level directory. File hashes cover the current offer, including resumed prefixes. Publication renames the entire directory without reconciling its membership. If a transfer stops, the sender removes a document and the folder is sent again, the old staged document may accompany the verified files. Separately, a later top-level rename failure leaves earlier roots published while the error result has an empty path list ([`crates/rf-nearby/src/transfer.rs:237-245`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-nearby/src/transfer.rs#L237-L245)).
- **Action (M).** Bind resume data to a transfer manifest and peer. Publish only current verified members and return per-root results on partial failure. Preserve unmatched prior work separately until ownership is resolved.
- **Validate.** Extend the isolated loopback test with a changed source tree between attempts, an empty directory, two senders with equal folder names and a failed second rename. Compare the exact final path set and hashes, plus the reported destinations.

### F06

**Ferry cancellation can miss a running transfer and leave progress tasks active**

**Medium · Confirmed · Windows progress bridge and shared runtime · Static control flow.** Frequency and resource cost remain unmeasured.

- **Evidence.** [`crates/rf-app/src/status_center.rs:386-395,434-440,2474-2488`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L386-L395), [`crates/rf-app/src/ferry.rs:285-300,346-374`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/ferry.rs#L285-L300), [`crates/rf-nearby/src/lib.rs:337-358,445-462,634-644`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-nearby/src/lib.rs#L337-L358), [`crates/rf-nearby/src/transfer.rs:96-155,219-245,370-440`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-nearby/src/transfer.rs#L96-L155).
- **Mechanism and effect.** The Windows bridge checks Cancel only after a 150 ms receive timeout. Progress can arrive every 100 ms and success takes precedence. Cancellation before connection registration records an ID but the sender proceeds from collection to connection without consulting it. On both sides a worker error can return before the ticker stop flag is set. That task retains shared state and wakes every 100 ms until runtime shutdown, even when unchanged counters suppress callbacks.
- **Action (M).** Signal cancellation independently of progress, observe it during collection and at connection registration, scope ticker shutdown to all exits and retire cancelled IDs after terminal delivery.
- **Validate.** Drive the bridge with steady progress, cancel before registration and mid-stream, inject reader and writer errors, then repeat. Require a single terminal result and a return to the baseline task count. The existing Status Center test checks flag setting and conflict replies.

### F07

**Windows Ferry download marking is best effort**

**Medium · Confirmed · Receiver policy and documentation · Static trace.**

- **Evidence.** [`README.md:351-353`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/README.md#L351-L353), [`crates/rf-app/src/settings.rs:2067-2072`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L2067-L2072), [`crates/rf-app/src/ferry.rs:290-300,569-608`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/ferry.rs#L290-L300), [`crates/rf-win/src/fileinfo.rs:144-150,325-334`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fileinfo.rs#L144-L150), [`crates/rf-nearby/src/transfer.rs:475-507`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-nearby/src/transfer.rs#L475-L507).
- **Mechanism and effect.** The README presents marking and a subsequent Windows prompt as assured. Ferry starts disabled. Once enabled it accepts trusted devices automatically by default. The Windows adapter starts a separate marking thread after successful transfer, without waiting for its result before notification. Mark failures are logged. The helper itself documents filesystems that cannot store this metadata. Transfer success cannot establish the marking result or a particular OS policy decision.
- **Action (M).** Describe the limitation explicitly. Track marking as a receiver-side outcome and surface incomplete or unsupported marking before offering to open received files.
- **Validate.** Use harmless documents and a fake marker returning success, delay or unsupported. Check ordering and communication for full and partial transfers. Separately verify metadata on disposable supported and unsupported volumes.

### F08

**Picture conversion and some preview handlers share the file manager's failure boundary**

**Medium · Confirmed · Windows crash containment · Static profile and call sites.** No crash was reproduced.

- **Evidence.** [`Cargo.toml:199-203`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/Cargo.toml#L199-L203), [`crates/rf-win/src/convert.rs:26-64,75-106`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/convert.rs#L26-L64), [`crates/rf-app/src/convert_documents.rs:107-130`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/convert_documents.rs#L107-L130), [`crates/rf-win/src/preview_host.rs:597-620,668-723,877-935`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/preview_host.rs#L597-L620), [`crates/rf-app/src/convert_video.rs:63-131`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/convert_video.rs#L63-L131).
- **Mechanism and effect.** The release profile aborts on panic. The picture pool and document worker use `catch_unwind`, which cannot isolate an abort in that profile. Preview activation prefers an external COM server and permits in-process fallback. Monitoring starts after handler load. A process-fatal failure there can end unrelated operations. Ordinary returned errors remain recoverable, and the video helper already models separate process supervision.
- **Action (M to L).** Measure how often each fallback is actually used. Prefer a separately supervised worker for high-risk or failure-prone decoders and a safe reduced preview if external activation fails. Keep fast built-in paths where evidence supports them.
- **Validate.** In an isolated release harness, inject a controlled worker exit and a stalled fake preview provider during unrelated synthetic work. Verify parent responsiveness, explicit failure and preservation of the other job. Record activation mode for each supported handler.

### F09

**Cancelling a table conversion can leave an incomplete final-looking file**

**Medium · Strongly supported · Windows conversion · Static trace.**

- **Evidence.** [`crates/rf-app/src/convert_table.rs:22-23,29-54,70-112`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/convert_table.rs#L22-L23), [`crates/rf-convert/src/table.rs:646-679`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-convert/src/table.rs#L646-L679), [`crates/rf-convert/src/lib.rs:337-361`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-convert/src/lib.rs#L337-L361), [`crates/rf-app/src/status_center.rs:1731-1763`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L1731-L1763).
- **Mechanism and effect.** Each sheet is written under a new final name. A returned write error attempts cleanup, but the parent can kill the helper during a write, before any completed paths are sent. The parent has no output list to reconcile. Completed sheets deliberately remain on later errors. A partial last file can look like a completed export, and a retry chooses another name. The original workbook is preserved.
- **Action (M).** Stage each output separately, publish with no-replace semantics after completion and send each committed result to the parent. Report completed sheets on cancellation.
- **Validate.** Pause a fake writer before its final flush, stop it and retry with an existing output and two completed sheets. Require no partial final file, no replaced data and an accurate list of retained results.

### F10

**Protected RAR creation has a different secret-handling contract**

**Medium · Confirmed · Optional external encoder · Static trace.**

- **Evidence.** [`crates/rf-app/src/ctx_menu.rs:1888-1908,1933-1946,1984-2016`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/ctx_menu.rs#L1888-L1908), [`crates/rf-app/src/status_center.rs:1547-1560`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L1547-L1560), [`crates/rf-archive/src/winrar.rs:1-9,75-113,120-131,197-203`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-archive/src/winrar.rs#L1-L9), [`crates/rf-mac/src/archive.rs:307-324`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/archive.rs#L307-L324).
- **Mechanism and effect.** Only the optional RAR writer requires the separately installed encoder. It receives a password as a process argument, a same-session visibility limitation acknowledged by the implementation. The reviewed Windows prompt warns about forgetting the password but does not distinguish this handoff from native ZIP or 7z. The encoder runs directly with separate arguments. No actual credential or disclosure incident was observed.
- **Action (S for disclosure, M for redesign).** Explain the restriction at format selection. Prefer the built-in protected formats unless a reviewed encoder interface can accept secrets privately.
- **Validate.** Test prompt selection and process-adapter behavior with a synthetic marker and a fake encoder. Verify no real secrets enter diagnostics or recorded test artifacts. Check the macOS front end separately.

## macOS and Linux

The Swift UI and native operation engine have their own correctness obligations. All entries below refer to the pinned A01 revision. The source establishes control flow. None of the OS outcomes below were tested on a live installation.

### M01

**Failed batches can strand changes outside Undo**

**macOS transfers and Trash · High · Confirmed · Static trace · L**

[`macos/Sources/RustyFiles/FileListController.swift:1306–1317,1362–1405`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/FileListController.swift#L1306-L1317) dispatches paste or Trash. [`macos/Sources/RustyFiles/Transfers.swift:190–226,259–332`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/Transfers.swift#L190-L226) accumulates inverses in a local array. Replace sends the existing target to Trash **before** trying the incoming item. If that copy throws, or a later move fails, the error exits without returning those inverses. The card reports failure and refreshes touched folders, but the user gets no Undo entry for the completed steps. A normal cancellation break can still return inverses. Separately, [`macos/Sources/RustyFiles/FileOps.swift:99–114`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/FileOps.swift#L99-L114) defers remembering Trash origins until the loop exits. A later unhandled error loses that batch's new mappings. These are recovery gaps. The old content may remain in system Trash.

Carry per-item outcomes on every exit, preserve each recoverable inverse as soon as the filesystem changes and stage replacements before switching names. Investigate platform-specific restore behavior and cleanup after restart. On disposable volumes, fail item two, fail immediately after a replacement's Trash step and cancel at the same points. Assert original bytes, location, explicit partial status and one safe inverse for every committed step.

### M02

**Cross-volume removal relies on a live, incomplete comparison**

**macOS transfer verification · High · Strongly supported · Static trace, loss unobserved · L**

[`macos/Sources/RustyFiles/SettingsAdvanced.swift:139–143,437–441`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/SettingsAdvanced.swift#L139-L143) defaults Check copies to off. [`macos/Sources/RustyFiles/Transfers.swift:202–206,280–324,392–460,473–490`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/Transfers.swift#L202-L206) still stops on reported copy errors other than extended attributes and requires a fast comparison before removing a source on the copy-based move path. The fast check compares link text or file size, plus dates where available with two seconds of tolerance. Directory rows are skipped. Full mode adds byte comparison but converts a read error and EOF alike to empty data. Two empty results end comparison without checking the byte count against the expected size. An ordinary one-sided error against nonempty bytes does fail.

A same-length source edit within tolerance can escape fast comparison. A new child arriving after enumeration can be included in recursive source removal without appearing in the comparison. Even a successful byte check is a point-in-time observation. Preserve uncertain sources, propagate read and walk errors, check exact lengths, include directories, and limit cleanup to verified, unchanged objects. Validate with an injected read failure on each side, missing empty directories, a same-length edit, and an arrival between check and cleanup on disposable APFS and exFAT volumes. Determine what each filesystem can guarantee for a writer still holding the source open.

### M03

**Search completion, hit count and visible rows can diverge**

**macOS search bridge · Medium · Confirmed · Static protocol review, scheduling frequency unknown · M**

[`crates/rf-mac/src/search.rs:14–15,34–64,91–132`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/search.rs#L14-L15) drains pending results with `take`. The 50,000 limit checks only the current undrained vector before appending a whole directory. A large batch can exceed it, drains reset the count, and reaching it can cancel walking without a distinct truncated result. Thread creation failure is discarded. [`macos/Sources/RustyFiles/BrowserWindowController.swift:1198–1239`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/BrowserWindowController.swift#L1198-L1239) drains first, then samples completion separately. A final batch published between those calls can go unread. Each update rebuilds all accumulated paths in a detached task. Two updates of one query share a load ID, so an older task can finish last and replace final rows. [`crates/rf-mac/src/lib.rs:144–162`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/lib.rs#L144-L162) also re-reads metadata on each rebuild.

Return batches with terminal state in a consistent snapshot, count lifetime hits, report truncation and start failures, and coalesce or sequence result applications. Force a final publication between poll steps, reverse two completion callbacks, deny worker creation and vary polling cadence across one large folder and many small ones. Require identical final membership below the cap, explicit limits above it and bounded concurrent rebuilds. The test in [`crates/rf-mac/src/search.rs:139–162`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/search.rs#L139-L162) waits for completion before draining, so it misses the Swift polling protocol.

### M04

**A settings export can carry machine-local history**

**macOS preferences · Medium · Confirmed · Static field mapping · M**

[`macos/Sources/RustyFiles/SettingsAdvanced.swift:198–233,460–466`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/SettingsAdvanced.swift#L198-L233) exports most of the bundle's persistent defaults domain. It excludes the last session, window keys and NS-prefixed keys. Named tab sets and original Trash paths use other keys in that domain ([`macos/Sources/RustyFiles/SettingsBehaviour.swift:287–317,330–357`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/SettingsBehaviour.swift#L287-L317), [`macos/Sources/RustyFiles/TrashSupport.swift:21–33`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/TrashSupport.swift#L21-L33)). An exported file can thus carry file locations. Import writes non-NS keys directly, followed by a generic notification. For example, the state listener observes a specific changed key ([`macos/Sources/RustyFiles/StateAPI.swift:74–84,116–133`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/StateAPI.swift#L74-L84)). Runtime behavior can depend on whether a service was already active or the app has restarted. No automatic transmission is implied.

Define a versioned list of portable settings, isolate local history and service choices, validate types and ranges before commit, and apply through the same lifecycle as manual changes. Round-trip a disposable profile containing synthetic folder names, inspect the exported keys, and compare live behavior with the next launch. Check migration of legacy files and ensure a rejected import leaves preferences intact.

### M05

**Linux checks establish a platform layer only**

**Linux readiness · Low today · Confirmed · Static build and interface review · M for a capability boundary, L for a product port**

[`crates/rf-app/Cargo.toml:16–70`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/Cargo.toml#L16-L70) declares Windows dependencies but no Linux adapter. [`crates/rf-app/src/lib.rs:705–721`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/lib.rs#L705-L721) calls Windows services directly. [`.github/workflows/ci.yml:72–83`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/ci.yml#L72-L83) scopes the Linux job to `rf-linux`. In [`crates/rf-linux/src/platform.rs:121–132,664–705,1537–1546,1622–1628`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-linux/src/platform.rs#L121-L132), general transfers and deletion reject requests while clipboard writes, recycle restoration and search can return success or defaults without doing the work. [`README.md:437–438,567–568`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/README.md#L437-L438) accurately labels Linux as future work. There is no evidence of a shipping Linux user encountering these stubs.

Keep unsupported commands unreachable and make capability checks explicit before connecting an interface. Gate a read-only prototype on an actual app-target build and tests for batching, cancellation, byte-preserving filename identity and symlinks. Require observable filesystem postconditions for every enabled mutation. Do not count crate CI as desktop acceptance.

### M06

**A restored search selection can identify a different file**

**macOS tab and search state · High · Confirmed · Static selection mapping, UI replay pending · M**

In [`macos/Sources/RustyFiles/BrowserWindowController.swift:662–706,1224–1235`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/BrowserWindowController.swift#L662-L706), switching tabs or publishing another search snapshot saves selected **names**. [`macos/Sources/RustyFiles/FileListController.swift:888–921,1049–1057`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/FileListController.swift#L888-L921) restores them through first-match lookup, then derives action URLs from the restored rows. [`crates/rf-mac/src/lib.rs:179–219`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/lib.rs#L179-L219) distinguishes full paths but `row_of` returns the first matching basename. With two reports named alike under different parents, a selection of the second can return as the first. Selecting both can collapse to one. Trash consumes those URLs and by default prompts only for permanent deletion ([`macos/Sources/RustyFiles/FileListController.swift:1377–1392`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/FileListController.swift#L1377-L1392), [`macos/Sources/RustyFiles/SettingsBehaviour.swift:201–207`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/SettingsBehaviour.swift#L201-L207)). A subsequent user action is required.

Preserve the working in-place sort logic ([`macos/Sources/RustyFiles/FileListController.swift:1010–1019`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/FileListController.swift#L1010-L1019), tested in [`crates/rf-mac/src/lib.rs:668–686`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/lib.rs#L668-L686)). Across snapshots, carry full parent-qualified identities and clear ambiguous selections. Verify the second and both entries across tab switches, reordering and incremental search updates. Assert the URLs sent to a recording action handler before enabling mutation.

### M07

**Automatic organization can run a rule reserved for manual use**

**macOS organizer · High when enabled · Confirmed · Static cross-platform comparison · M**

[`crates/rf-core/src/organize/rule.rs:232–245,344–350`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-core/src/organize/rule.rs#L232-L245) marks “older than” conditions manual-only because newly copied files can retain old dates. Windows applies and tests that policy in [`crates/rf-app/src/organizer/auto.rs:54–65,229–233,395–407`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/organizer/auto.rs#L54-L65). On Mac the master switch is opt-in. The editor allows age, Trash and automatic options together. A folder change schedules a rule after three seconds. Removing its watcher does not cancel work already queued or recheck the master switch before execution ([`macos/Sources/RustyFiles/Organizer.swift:69–77,114–190,382–416,459–495,544–553`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/Organizer.swift#L69-L77)).

The bridge selects by rule ID and gathers facts about the whole enabled scope ([`crates/rf-mac/src/organize.rs:91–164`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/organize.rs#L91-L164)). The general planner validates rules but has no automatic context ([`crates/rf-core/src/organize/plan.rs:296–329,363–383`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-core/src/organize/plan.rs#L296-L329)). An unrelated arrival can therefore cause pre-existing or just-imported matching files to move or enter Trash. The Swift executor records completed inverses, so recovery may be possible.

Centralize automatic eligibility and revalidate the current rule, switch, candidate identity and freshness at execution. Restrict arrival handling to changed items, with explicit behavior for lost events. Compare both platforms using an old-dated incoming file, an existing old file, an unrelated event, and disabling the switch during the delay. Verify zero unapproved changes and retain a manual preview path.

### M08

**Editing an organizer rule can walk the disk on the UI thread**

**macOS responsiveness · Medium · Confirmed · Static call chain, delay unmeasured · M**

[`macos/Sources/RustyFiles/Organizer.swift:96–109,271–282,324–330,506–540`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/Organizer.swift#L96-L109) dispatches Run now planning off the UI thread, but a field edit synchronously calls the same planner to show a validation problem. [`crates/rf-mac/src/organize.rs:91–151`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/organize.rs#L91-L151) walks enabled rules' folders, optionally recursively, before the shared planner returns its validation list. Slow storage can hold AppKit during typing. A second main-actor disk path is [`macos/Sources/RustyFiles/Transfers.swift:14–40,57–85`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/Transfers.swift#L14-L40), where undo performs filesystem operations inline.

Separate metadata-free rule validation from background preview. Sequence previews and serialize undo work off the main thread while preserving UndoManager ordering. Measure key-to-paint delay and main-thread stalls on a slow synthetic tree and during a delayed undo. Assert that validating syntax performs zero directory walks and only the current rule revision can update the preview.

## Windows views, indexing and measurement

All P findings refer to `6a651b90f1187b660f433f1b483a3bb721ac860e`. In this section `A/` means `crates/rf-app/src/`, `W/` means `crates/rf-win/src/` and `C/` means `crates/rf-core/src/`. E/ means `crates/rf-win/examples/`. See [performance](PERFORMANCE.md) for benchmark provenance and measurement design.

### P01

**The periodic rescan can disable itself before it is due**

**Medium · Confirmed · Source and independent control-flow model · S**

[`crates/rf-win/src/indexer.rs:144–148,203–219,334–350,373–385,400–416,503–540`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/indexer.rs#L144-L148). For a selected non-journal network or cloud drive, the one-second loop sets `rescanning` with an atomic swap **before** testing whether 30 minutes have elapsed. On an ordinary early tick it sets the flag, starts no worker and never reaches the worker's reset. Future periodic checks see a busy slot. This does not disable journal tracking or ordinary watch notifications. A missed change on a share can persist in results until another refresh or rebuild. Network drives are opt-in ([`crates/rf-app/src/settings.rs:1374–1382`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L1374-L1382)).

Check elapsed time before claiming the slot, release it on launch failure and every worker exit, and make the refresh timestamp meaningful on failure. Inject a clock and a silent watcher. Verify zero scans before the deadline, one at each successive period, no overlap, retry after spawn failure and recovery of a missing rename. Confirm behavior on a disposable mapped test volume.

### P02

**A failed background refresh can present a folder as empty**

**Medium · Confirmed · Source only · M**

[`crates/rf-win/src/listing.rs:16–34,70–112`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/listing.rs#L16-L34), [`crates/rf-app/src/folder_view.rs:2291–2299,2472–2506,2550–2556,3004–3018,3036–3043,3264–3292,3357–3378,8294–8302`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/folder_view.rs#L2291-L2299). A soft reread accumulates batches separately. Only an error containing a particular Turkish “not found” string has special handling. The catch-all completion includes access denial, disconnected drives and mid-scan errors. It installs the accumulated entries, possibly none, with no corresponding error. The ordinary load path explicitly surfaces errors ([`crates/rf-app/src/folder_view.rs:3078–3115`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/folder_view.rs#L3078-L3115)). This misrepresents the display, with no evidence that the refresh deletes files.

Carry typed completion reasons across the worker boundary. Only commit a complete success, mark the previous view stale on failure, revalidate before acting and offer retry. Inject denial before the first batch and disconnect after the first batch, verify selection and feedback, then recover. Keep a separate genuine-removal test for the intended parent navigation.

### P03

**The large-list streaming shortcut can expose filtered and repeated rows**

**Medium · Confirmed · Source and independent index model · S**

[`crates/rf-app/src/settings.rs:1722–1727`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L1722-L1727), [`crates/rf-core/src/entry.rs:111–136`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-core/src/entry.rs#L111-L136), [`crates/rf-app/src/folder_view.rs:741–745,1403–1415,3004–3016,3021–3056,3119–3135,3574–3605,7876–7881,10207–10211`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/folder_view.rs#L741-L745). Above 20,000 ungrouped entries before completion, the shortcut appends raw indices starting at the **visible** length without evaluating the filter. A hidden item in the old prefix can cause an already visible index to repeat. A rejected item in the new batch can become selectable. Final view installation reapplies filtering and prunes selection. A single drain including completion can mask the defect.

Track the prior raw count independently and apply the current filter to the incoming range. Force separate UI drains across 19,968 → 20,480 rows, with hidden rows, a query, picker patterns and a selection change. Assert accepted, unique IDs at every drain and final equality with a full rebuild. [`crates/rf-app/src/folder_view.rs:9432–9454`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/folder_view.rs#L9432-L9454) tests complete-view equality, leaving the streaming transition open.

### P04

**Speed test can change another file manager's session and close unowned windows**

**Medium · Confirmed · Source only · M**

[`crates/rf-win/src/bench.rs:96–106,267–285,845–867`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/bench.rs#L96-L106), [`crates/rf-app/src/bench_view.rs:49–58,170–177,824–866`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bench_view.rs#L49-L58), [`crates/rf-app/src/bench.rs:403–478,551–556`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bench.rs#L403-L478). Starting the optional test includes detected competitors unless deselected. For Files, the harness finds the first matching package settings file, disables session continuation, restores three keys on drop, then schedules three more restores at five-second intervals. A process crash bypasses drop. A later legitimate session change can be overwritten. Independently, cleanup sends close requests to visible windows from other processes whose titles contain `rf-bench`, without tying them to this run. A close request need not force a close.

Limit comparisons to disposable profiles and owned windows. Omit unsupported comparators. Add mock settings and window tests covering two package variants, interrupted runs, edits during the retry window and a pre-existing unrelated matching title. Existing normal restore and title tests ([`crates/rf-app/src/bench.rs:664–687`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bench.rs#L664-L687), [`crates/rf-win/src/bench.rs:670–684`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/bench.rs#L670-L684)) do not establish ownership. Do not test with a live user's session.

### P05

**A changed exclusion list can reuse an index built under the previous policy**

**Medium · Strongly supported · Source only · M**

[`crates/rf-app/src/settings_view.rs:6171–6174,6199–6219`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_view.rs#L6171-L6174), [`crates/rf-app/src/settings.rs:2559–2563,2743–2758,3333–3399`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L2559-L2563), [`crates/rf-win/src/indexer.rs:192–209,280–317`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/indexer.rs#L192-L209), [`crates/rf-win/src/nameindex.rs:431–454,810–859,1040–1063,1255–1286`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/nameindex.rs#L431-L454). Updating exclusions changes the walk filter and restarts indexing. A saved file is keyed by root, with no exclusion fingerprint in the serialization shown. When the journal still covers the saved position, catch-up can succeed without a full walk. Unchanged excluded descendants can remain in an older root-wide index, or newly included ones remain absent. A query starting inside an excluded subtree has a separate fallback. This is a freshness and settings-contract issue. Exclusion is not access control.

Version the effective walk policy, reject stale snapshots before publication and rebuild or reconcile affected subtrees. On a journal-capable fixture, save an index, add and remove an exclusion without other subtree edits, then compare root-wide, ranked and directly scoped searches immediately and after restart with a fresh build. Verify separate cloud-root choices and startup settings changes.

### P06

**The speed ranking admits incomplete observations**

**Medium · Confirmed · Source only · S for sample handling, M for readiness validation**

[`crates/rf-win/src/bench.rs:325–339,515–566`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/bench.rs#L325-L339), [`crates/rf-app/src/bench.rs:68–74,529–541`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bench.rs#L68-L74), [`crates/rf-app/src/bench_view.rs:127–132,161–166,1054–1070`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bench_view.rs#L127-L132). A capture timeout after finding a window returns an ordinary result with a flag and last-change timestamp, even if no hash succeeded. The median and ranking use that timestamp. A table marks the median timeout but can still award it best time. Missing-window failures are separate errors. The logic permits misleading rankings. There is no evidence that a published run actually timed out.

Require valid captures, a completed quiet interval and sufficient valid samples. Report errors and timeouts separately. Check fixture readiness independently where possible. Feed simulated missing captures, a static placeholder followed by delayed rows, an animated window and mixed successful and timed-out runs through every display/export path. Verify no failed sample can win.

### P07

**File distribution changes copy planning and completion costs by orders of magnitude**

**Medium · Confirmed · Operation counts · Analytical, runtime impact unmeasured · S**

[`crates/rf-win/src/fastcopy.rs:46–48,237–251,388–415,682–699,778–794,848–865`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L46-L48), [`crates/rf-app/src/status_center.rs:1130–1163`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/status_center.rs#L1130-L1163), [`crates/rf-app/src/bench.rs:262–278,351–354`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bench.rs#L262-L278). For small jobs, round-robin planning visits all destination queues until the longest empties, including a final empty round. For F folders and longest queue L this costs F(L+1) visits. Independently, after transfer a worker checks a growing vector for each top-level result. N distinct flat outputs imply N(N−1)/2 membership comparisons. The built-in balanced source and direct engine call miss the worst shapes. These are worker costs, with no demonstrated frame stall.

Profile planning and post-copy time separately before changing them. Retire exhausted queues while retaining deterministic order and use a membership set alongside the ordered output list. Compare balanced, heavily skewed, flat, merged and cancelled transfers. Require identical result order, undo records and arrival notifications. Retain [`crates/rf-win/src/fastcopy.rs:1890–1896`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1890-L1896).

### P08

**Pending rename can put filesystem checks back into rendering**

**Medium · Confirmed · Synchronous call · Source only, stall duration unknown · M**

[`crates/rf-app/src/ops.rs:1121–1158`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/ops.rs#L1121-L1158), [`crates/rf-app/src/folder_view.rs:6590–6607,6753–6761,7135–7174,7808–7814,8153–8154,8336–8345`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/folder_view.rs#L6590-L6607). Optimistic rename state is set before asynchronous validation. Details rendering builds a drop target via `path_of`, which calls `exists()` for that renamed item. Immediate open also polls existence. The timer separates checks but cannot bound any one synchronous metadata call. A delayed filesystem can stall the window in this narrow interval.

Use an operation ID and a worker-produced rename outcome for path resolution. Keep the optimistic label, gate actions until completion, and discard callbacks after navigation. Simulate slow and failed metadata on a test adapter, measuring frame gaps while scrolling and pressing Enter. Verify old and new item identity after rapid navigation and collisions.

### P09

**Search can finish without communicating missing results**

**Medium · Confirmed · Source only · M**

[`crates/rf-app/src/workspace.rs:3211–3228,6841–6846`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/workspace.rs#L3211-L3228), [`crates/rf-app/src/folder_view.rs:2853–2877,2939–2969,3078–3096,11006–11030`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/folder_view.rs#L2853-L2877), [`crates/rf-win/src/search.rs:202–227,315–322`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/search.rs#L202-L227). All-drive search visits ready slots with a shared 50,000-path budget. An empty or still-building set can finish as zero hits. In a scoped walk the engine counts skipped directories and truncation, but the UI completion maps the result to just its hit count. Failed indexed metadata reads are silently omitted. A user cannot reliably distinguish “no match” from incomplete coverage through this completion state.

Propagate scope, skipped roots/directories, index age, failed stats and truncation separately. Offer explicit scoped retry where appropriate. Test no ready roots, partial readiness, access denial, missing metadata and 49,999/50,000/50,001 valid matches against a generated oracle. Distinguish true truncation from exactly reaching the limit. Recheck wildcard and Windows provider combinations.

### P10

**A watcher event during initial load can be consumed without a follow-up**

**Medium · Strongly supported · Source only · S**

[`crates/rf-app/src/folder_view.rs:2266–2268,2291–2299,2329–2356,2472–2510,2751–2757,3078–3082,3128–3135`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/folder_view.rs#L2266-L2268), [`crates/rf-win/src/watch.rs:72–115`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/watch.rs#L72-L115). If a watcher message is delivered after a row has been enumerated but before the initial load completes, the patch guard fails and `soft_reload` returns immediately while loading. This path carries no dirty bit into completion. The separate operation-completion retry can also skip a local folder with an active watcher. A later event or manual refresh may correct the list. Actual stale display depends on notification timing and enumeration behavior.

Accumulate a generation-scoped dirty flag or pending names and reconcile once after the initial load. Gate a synthetic enumeration after batch one, report a change to an earlier row, release the final batch without another event, then compare against disk. Repeat across navigation and burst overflow. Preserve the existing watcher delivery tests in [`crates/rf-win/src/watch.rs:126–194`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/watch.rs#L126-L194).

## Windows integration and recovery

### W01

**Uninstall can remove the guard while Windows still names it for the next sign-in**

**High · Confirmed omission, conditional impact · Effort L**

The documented PowerShell alternative can copy the guard next to the program. With the guard present and the program unpackaged, opting into the experimental shell and accepting the second prompt can make that path the per-user sign-in shell. This is independent of the script's `-Default` option. Between opting in and signing out, the guard need not even be running.

The script removes the installation directory without checking or restoring that shell setting. It suppresses removal errors and announces success. Its optional folder-verb backup is inside the directory being removed. Installation and removal also target processes by name, without checking which installation owns each one or whether work has drained. A successful removal can leave Windows pointing at an absent guard, depriving the user of the guard's own Explorer recovery path. The resulting sign-in experience was not tested.

The Velopack hook does attempt recovery. It recognizes the guard filename anywhere in the value, while the normal on-state check compares a specific installation path. Its helper returns true when it recognized the value even if clearing it or starting Explorer failed. The caller then logs successful restoration. Both paths need a verified condition for proceeding.

**Evidence.** [`README.md:459-467`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/README.md#L459-L467), [`scripts/install.ps1:26-58`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/scripts/install.ps1#L26-L58), [`scripts/install.ps1:67-99`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/scripts/install.ps1#L67-L99), [`scripts/install.ps1:126-145`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/scripts/install.ps1#L126-L145), [`crates/rf-app/src/settings_view.rs:5321-5368`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_view.rs#L5321-L5368), [`crates/rf-win/src/shell_switch.rs:17-60`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/shell_switch.rs#L17-L60), [`crates/rf-win/src/shell_switch.rs:146-169`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/shell_switch.rs#L146-L169) and [`crates/rf-app/src/installer.rs:94-118`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/installer.rs#L94-L118).

**Repair and follow-up.** Gate removal on an installation-specific ownership check, graceful shutdown, verified restoration of the prior sign-in value and a clear outcome for the current desktop. Preserve recovery files outside the directory until verification succeeds. Keep the guard available and surface a repair path when restoration is uncertain. Check whether each packaging system can actually defer deletion before promising this behavior.

**Regression.** Model pending activation, active replacement, a second installation, denied restoration, unreadable state, an interrupted removal and a retry using fake process, registry and filesystem adapters. Assert that a referenced guard and its recovery record survive. Require a distinct partial-failure outcome.

### W02

**Disabling folder and dialog integration cannot reconstruct earlier per-user registrations**

**High · Confirmed source behavior · Effort L**

The two defaults have separate triggers. A fresh Velopack installation attempts to enable both Open and Save overrides. Updates follow enabled registrations. Independently, the first ordinary window can set folder verbs and Win+E and then enable catching Explorer windows. This requires a zero first-start timestamp, no configuration-directory override, a nonportable installation and no recognized alternate Directory handler with a present executable. The latter check covers one handler and leaves other target values unchecked. The first-window decision does not require proof of installation.

The explicit Directory takeover saves selected original strings. Ordinary registration instead writes Folder commands, delegation values and Win+E overrides directly. Disable removes trees, with one command's product-name match serving as the installed-state check. For Open and Save, enabling writes both in-process servers and threading models in sequence. Disabling removes matching class trees based on the DLL filename suffix. Neither path keeps a complete before-image for those changes.

This matters when a user already has a custom value, when only one write succeeds, or when another program updates one of the keys later. Returning to system defaults can lose the user's previous customization or unrelated values. The optional language and broad reversal promise in the documentation need qualification.

**Evidence.** [`README.md:292-295`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/README.md#L292-L295), [`README.md:440-444`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/README.md#L440-L444), [`PRIVACY.md:26-30`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/PRIVACY.md#L26-L30), [`crates/rf-app/src/installer.rs:50-101`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/installer.rs#L50-L101), [`crates/rf-app/src/lib.rs:1238-1247`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/lib.rs#L1238-L1247), [`crates/rf-app/src/installer.rs:595-650`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/installer.rs#L595-L650), [`crates/rf-win/src/default_fm.rs:18-34`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/default_fm.rs#L18-L34), [`crates/rf-win/src/default_fm.rs:167-248`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/default_fm.rs#L167-L248) and [`crates/rf-win/src/dialog_reg.rs:16-70`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/dialog_reg.rs#L16-L70).

**Repair and follow-up.** Make each integration an explicit choice. Persist prior values, types, absence and the exact installed values before writing. Change only the intended values, verify the set, and restore only values the installation still owns. Keep unresolved changes visible to the user. Reconcile the installer, first-run and uninstall copy with the behavior actually delivered.

**Regression.** Extend the selective restoration and foreign-server cases in [`crates/rf-win/src/default_fm.rs:326-341`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/default_fm.rs#L326-L341) and [`crates/rf-win/src/dialog_reg.rs:84-120`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/dialog_reg.rs#L84-L120) with an in-memory registry. Cover pre-existing custom Folder and Win+E values, one pre-existing dialog class, failure midway, replacement by another product, two builds and repeated disable. Compare the complete resulting state.

### W03

**Dialog registration can mutate shared copies after losing serialization**

**High · Confirmed fallback, race impact unverified · Effort M**

The application keeps versioned dialog DLLs outside the install directory, stages a copy by rename, records a launcher path and retains currently registered copies. A no-sharing file lock is intended to keep these steps together across processes. After 60 unsuccessful attempts with 50 ms sleeps, the caller receives an empty lock and continues through registration, reading the keep list and deleting old copies. Manual disable and uninstall also call registry removal directly. The launcher sidecar write and package access grant are best effort.

Two overlapping operations can therefore make a cleanup decision from stale state. A missing or unusable registered DLL can interrupt Open or Save in another application before any in-DLL fallback is available. The timeout behavior is explicit in source. No such host failure was reproduced.

Settings import adds a responsiveness concern. Newly enabling the dialogs requires accepting the program changes prompt. Disabling can proceed without that prompt when no program changes require it. When the requested state differs, the import applies the COM change on the app context before parsing the replacement settings. An approved enable can spend roughly three seconds in lock sleeps alone, in addition to file and process work.

**Evidence.** [`crates/rf-app/src/lib.rs:229-281`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/lib.rs#L229-L281), [`crates/rf-app/src/lib.rs:313-363`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/lib.rs#L313-L363), [`crates/rf-win/src/dialog_reg.rs:24-70`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/dialog_reg.rs#L24-L70), [`crates/rf-app/src/settings_view.rs:5398-5421`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_view.rs#L5398-L5421), [`crates/rf-app/src/settings_view.rs:5925-5941`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_view.rs#L5925-L5941), [`crates/rf-app/src/settings_view.rs:5961-5969`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_view.rs#L5961-L5969), [`crates/rf-app/src/settings_transfer.rs:107-122`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_transfer.rs#L107-L122) and [`crates/rf-app/src/installer.rs:94-101`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/installer.rs#L94-L101).

**Repair and follow-up.** Route all transitions through one background operation. On contention or an inconclusive registry read, leave the current registration and all copies intact and report a deferred change. Validate settings first, verify required files and access before publishing, then verify both classes before considering cleanup. Surface partial failures separately from an accepted settings import.

**Regression.** Extend [`crates/rf-app/src/lib.rs:286-310`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/lib.rs#L286-L310) with a fake clock and two simulated builds. Interleave enable, follow, disable and cleanup. Force timeout, failed sidecar write, unreadable registration and partial update. Assert that every published path remains usable, the previous pair survives failure, and the UI keeps processing events.

### W04

**A temporary Explorer timeout can discard the user's taskbar restoration record**

**Medium · Confirmed source behavior · Effort S**

The Dock starts disabled. With the Dock enabled and its default taskbar options retained, the app separately asks Explorer to enable auto-hide. It records the previous preference first. This thread starts before the direct taskbar hider has reported success. Direct hiding has its own guard and recovery state.

On release, an unsuccessful state query can mean Explorer is missing, busy or unlikely to answer before timeout. If the first query returns no value, the condition skips the write and falls through to deleting the record. A later attempt then has no original value to restore. Auto-hide may persist after exit or removal even when the user previously had it off.

**Evidence.** [`crates/rf-app/src/settings.rs:1984-1985`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L1984-L1985), [`crates/rf-app/src/settings.rs:2047-2054`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L2047-L2054), [`crates/rf-app/src/shell/taskbar_hide.rs:201-239`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/shell/taskbar_hide.rs#L201-L239), [`crates/rf-app/src/shell/taskbar_hide.rs:261-289`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/shell/taskbar_hide.rs#L261-L289), [`crates/rf-app/src/installer.rs:109-112`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/installer.rs#L109-L112), [`crates/rf-win/src/taskbar_autohide.rs:31-94`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/taskbar_autohide.rs#L31-L94) and [`crates/rf-win/src/dock/system.rs:665-682`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/dock/system.rs#L665-L682).

**Repair and follow-up.** Read the state once, distinguish unknown from restored, and retain the note until the saved value is observed or a write is verified. Retry after Explorer becomes available. Coordinate pending enable work with disable so a delayed worker cannot reinstate auto-hide.

**Regression.** Fake a preference initially off, a successful engage, an unavailable Explorer on release and a later successful retry. Repeat with an initially enabled preference, failed readback and repeated release. The note test and ignored live test in [`crates/rf-win/src/taskbar_autohide.rs:97-141`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/taskbar_autohide.rs#L97-L141) leave this failure branch open. Keep the live test outside the initial gate because it changes desktop state and a scheduled task.

### W05

**The packaged app and optional administrator helper have separate removal paths**

**Medium · Strongly supported, installed outcome unverified · Effort M**

When the user opts in and approves setup, a separate executable copies itself into Program Files and creates a per-user task. The task runs on demand at the account's highest available level. It has no sign-in trigger. The normal off switch uses the adjacent helper to request removal, with provision for other users sharing the binary. The switch reports task presence. The setup probe recognizes whether the response reports elevation but discards the version number when deciding readiness.

The reviewed Velopack uninstall callback handles several user integrations but never invokes this helper removal path. Removing the adjacent programs while the switch is on could leave the task and shared copy behind and remove the UI the user would ordinarily use to retire them. This is a lifecycle gap. The source alone cannot establish whether an external package action also cleans up, or whether any helper runs after removal.

**Evidence.** [`.github/workflows/release.yml:54-65`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/release.yml#L54-L65), [`crates/rf-app/src/admin_helper.rs:1-35`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/admin_helper.rs#L1-L35), [`crates/rf-app/src/admin_helper.rs:71-99`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/admin_helper.rs#L71-L99), [`crates/rf-app/src/admin_helper.rs:198-213`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/admin_helper.rs#L198-L213), [`crates/rf-elevate/src/lib.rs:30-60`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-elevate/src/lib.rs#L30-L60), [`crates/rf-elevate/src/lib.rs:87-143`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-elevate/src/lib.rs#L87-L143), [`crates/rf-elevate/src/win.rs:76-83`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-elevate/src/win.rs#L76-L83), [`crates/rf-elevate/src/win.rs:139-199`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-elevate/src/win.rs#L139-L199) and [`crates/rf-app/src/installer.rs:50-118`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/installer.rs#L50-L118).

**Repair and follow-up.** Inventory the actual package actions. Give helper removal an explicit owner and a consent-aware path that remains available if the main app is gone. Verify task removal, retain the file while another owner needs it, distinguish deferred cleanup from completion, and check helper version and capability before reporting readiness.

**Regression.** Use a fake scheduler and package inventory with two users, declined consent, stale binary, unavailable scheduler, deferred file removal and an already absent task. Verify that removal for one user leaves the other's task usable and that residual state is visible.

### W06

**A desktop folder-open request can disappear during main-window shutdown**

**Medium · Strongly supported, timing unverified · Effort M**

A desktop double-click can hand a folder to the main process from a worker. With a supported location and pipe forwarding enabled, the sender treats a successful write as delivery and closes the handle. The receiver reads the request before it checks its shutdown gate. Once leaving, it refuses admission and replies accordingly. The desktop sender never reads that reply, so its fallback launch need not run.

Shutdown still saves settings and can wait up to two seconds for index shutdown after closing the gate. A double-click during that interval could appear to do nothing. This concerns opening a window and does not imply file loss.

**Evidence.** [`crates/rf-app/src/shell/desktop/input.rs:191-197`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/shell/desktop/input.rs#L191-L197), [`crates/rf-app/src/shell/desktop/operations.rs:100-112`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/shell/desktop/operations.rs#L100-L112), [`crates/rf-app/src/shell/desktop/open.rs:60-73`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/shell/desktop/open.rs#L60-L73), [`crates/rf-app/src/shell/desktop/open.rs:101-128`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/shell/desktop/open.rs#L101-L128), [`crates/rf-win/src/single_instance.rs:290-326`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/single_instance.rs#L290-L326), [`crates/rf-app/src/lib.rs:517-544`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/lib.rs#L517-L544) and [`crates/rf-win/src/handover.rs:444-486`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/handover.rs#L444-L486).

**Repair and follow-up.** Share the normal acknowledged launch protocol in [`crates/rf-win/src/handover.rs:523-590`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/handover.rs#L523-L590) and [`crates/rf-win/src/handover.rs:647-707`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/handover.rs#L647-L707). Retain the worker. Distinguish definite refusal, accepted work and indeterminate results before deciding to start another instance.

**Regression.** Join the modeled delivery and handshake cases in [`crates/rf-app/src/shell/desktop/open.rs:161-193`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/shell/desktop/open.rs#L161-L193), [`crates/rf-win/src/handover.rs:854-885`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/handover.rs#L854-L885) and [`crates/rf-win/src/handover.rs:957-972`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/handover.rs#L957-L972) with a fake closing primary. Exercise acceptance immediately before quit, refusal after reading, delayed acknowledgement and unavailable primary. Require one visible result or a surfaced unresolved outcome without a duplicate window.

### W07

**A failed shell switch still turns on the Dock**

**Medium · Confirmed source behavior · Effort S**

After the user confirms shell replacement, an error writing the sign-in choice is logged. Execution then continues into `switch_on_for_shell`, which sets the persistent Dock preference. Settings changes can start the ordinary Dock alongside Explorer. The default component flags include desktop cover, key handling, switcher, tray and taskbar hiding. Actual startup depends on the host and current settings. A user can therefore get changes in this session even though the requested next sign-in change failed.

**Evidence.** [`crates/rf-app/src/settings_view.rs:5346-5367`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_view.rs#L5346-L5367), [`crates/rf-app/src/dock_page.rs:96-101`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/dock_page.rs#L96-L101), [`crates/rf-app/src/settings.rs:2047-2054`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L2047-L2054), [`crates/rf-app/src/settings.rs:2761-2769`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L2761-L2769), [`crates/rf-app/src/dock/control.rs:284-315`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/dock/control.rs#L284-L315), [`crates/rf-app/src/dock/control.rs:415-431`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/dock/control.rs#L415-L431) and [`crates/rf-app/src/dock/parts.rs:117-140`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/dock/parts.rs#L117-L140).

**Repair and follow-up.** Surface a failed write or failed verification to the user and stop before the dependent change. Only synchronize Dock state once the requested sign-in value is confirmed. Preserve any independently enabled Dock.

**Regression.** Use fake settings, shell and process adapters for cancellation, denied write, inconclusive readback, success and an already running Dock. Check both persisted preference and launch count.

## Software acquisition, product identity and privacy

The following entries describe inherited behavior at `6a651b90f1187b660f433f1b483a3bb721ac860e`. [Independence](INDEPENDENCE.md) traces the call sites, variants and activation conditions. Severity reflects what would happen if the fork shipped with that behavior.

### I01

**A fork package can still select the original project's releases**

**High · Confirmed · Static trace, external updater and install outcome unverified · L**

Windows and Mac point at the upstream release feed and enable background downloads by default. Both request startup application of eligible cached updates separately from the polling setting. The root Windows launcher also delegates to an external updater. A fork could therefore stage a version outside its release policy. Loose builds without a locator and the Windows Store path have different behavior.

**Evidence.** [`crates/rf-app/src/installer.rs:13-21,39-61,262-273,361-424,480-513,528-551`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/installer.rs#L13-L21), [`crates/rf-app/src/settings.rs:1780-1781`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L1780-L1781), [`crates/rf-launcher/src/main.rs:18-30`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-launcher/src/main.rs#L18-L30), [`macos/Sources/RustyFiles/Updater.swift:8-18,41-67`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/Updater.swift#L8-L18), [`crates/rf-mac/src/updates.rs:10-47,57-98`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/updates.rs#L10-L47), [`vendor/velopack/src/app.rs:140-194`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/vendor/velopack/src/app.rs#L140-L194), [`vendor/velopack/src/locator.rs:131-164,595-614`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/vendor/velopack/src/locator.rs#L131-L164).

**Action and test.** Isolate application ID, caches, origin, signing identity, launcher and manual actions as one change in policy. Preserve download verification. With inert packages and fake apply/transport adapters, cover empty and foreign pending state, polling off, manual checks, beta, packaged, portable and non-writable layouts, explicit restart and offline start. Require zero foreign apply or cleanup decisions. Separately establish the external updater's actual signer and rollback behavior.

### I02

**First launch and maintenance can alter the other installation's environment**

**High · Confirmed · Static defaults and naming, side-by-side effects untested · L**

First ordinary Windows start can take folder handling and turn on Explorer catching without requiring a Velopack install. A config override skips that first-start routine. A fresh Velopack install separately enables Open/Save integration. Roaming settings, job recovery, registration follow-up, IPC, portable seeding and uninstall ownership use inherited names. Mac also shares bundle, support and updater identities. A new executable name alone cannot prevent cross-installation effects.

**Evidence.** [`crates/rf-app/src/lib.rs:957-993,1202-1209,1238-1247`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/lib.rs#L957-L993), [`crates/rf-app/src/installer.rs:50-118,595-650`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/installer.rs#L50-L118), [`crates/rf-app/src/settings.rs:3046-3069`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L3046-L3069), [`crates/rf-win/src/portable.rs:48-115`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/portable.rs#L48-L115), [`crates/rf-win/src/single_instance.rs:45-63,254-262`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/single_instance.rs#L45-L63), [`macos/Info.plist:99-104`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Info.plist#L99-L104), [`macos/Sources/RustyFiles/Addons.swift:43-46`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/Addons.swift#L43-L46). See W01, W02 and W05 for rollback boundaries.

**Action and test.** Require affirmative OS integration, unique product identities and exact ownership checks. Use two simulated install roots and an in-memory registration store. Exercise first start, upgrade, portable seed, repair and removal in both orders. The other product's state, jobs and companion processes must stay unchanged. Validate current registrations later only in an approved disposable environment.

### I03

**A mutable upstream catalog remains the add-on authority**

**High · Confirmed · Static trace, remote payloads uninspected · M**

Both clients default to upstream main for the catalog containing program URLs and expected hashes. Digest verification is useful but does not establish fork approval. HyperDownload can register a browser host and run independently. On Windows, its presence triggers catalog polling even when automatic add-on installation is off. The setting controls installation after a check. Avoiding the page does not stop that poll as [`PRIVACY.md:11-12`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/PRIVACY.md#L11-L12) suggests. A HyperTask-only installation misses this background path.

**Evidence.** [`crates/rf-app/src/addons.rs:21-48,235-250,374-433`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/addons.rs#L21-L48), [`crates/rf-app/src/addons_page.rs:76-102,123-170`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/addons_page.rs#L76-L102), [`crates/rf-app/src/settings.rs:1943`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L1943), [`crates/rf-app/src/hyperdownload.rs:19-92,287-318`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/hyperdownload.rs#L19-L92), [`macos/Sources/RustyFiles/Addons.swift:16-53,79-123`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/Addons.swift#L16-L53), [`macos/Sources/RustyFiles/HyperDownload.swift:19-61`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/HyperDownload.swift#L19-L61).

**Action and test.** Begin with a closed catalog. Introduce independently approved artifact metadata and browser integration with separate consent. Test absent, HyperTask-only, HyperDownload-only and combined states with a fake clock, transport and process launcher. Reject unexpected publisher, platform or digest without starting a process. Verify privacy disclosures against recorded requests. Review each external program before enabling.

### I04

**Add-on version records can diverge from the artifact or a completed switch**

**Medium · Confirmed · Snapshot comparison and source trace, failure frequency unresolved · M**

The checked-in HyperDownload version is 0.2.1 while both Mac URLs name 0.2.0. The Mac installation record uses the common label, so a later artifact update under that label may not appear newer. This proves a metadata discrepancy only. Separately, Windows stages the executable but directly writes the active record. An interrupted record write can leave the old folder present without a readable selector. The optional extension refresh may fail after the program is active.

**Evidence.** [`addons.json:4-35`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/addons.json#L4-L35), [`macos/Sources/RustyFiles/Addons.swift:30-41,68-76,89-116`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/Addons.swift#L30-L41), [`macos/Sources/RustyFiles/AddonsPage.swift:59-79`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/AddonsPage.swift#L59-L79), [`crates/rf-app/src/addons.rs:83-88,397-433,631-662`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/addons.rs#L83-L88).

**Action and test.** Require a version per platform artifact or enforce one validated version across all. Atomically replace the Windows selector, retain the last usable version until validation and report extension mismatch explicitly. Validate the release manifest and use synthetic files to interrupt extraction, switch and cleanup. After restart exactly one known-good version must remain selectable. The current Windows test checks wrong digest and ordinary version switching.

### I05

**Release destinations and signing rules still mix two publishers**

**High · Confirmed · Workflow and script inspection, activation unresolved · M**

The Windows tag workflow targets the running repository for releases, yet keeps the original package ID, optional signing project and conditional original WinGet identifier. Publication can proceed without signing configuration. Mac packaging pulls an upstream delta base and selects an available Developer ID. Store defaults name the original product. This can yield an unsigned or misidentified release even if source control is isolated.

**Evidence.** [`.github/workflows/release.yml:75-89,144-155,164-184,229-257,267-291`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/release.yml#L75-L89), [`scripts/msix-pack.ps1:13-17`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/scripts/msix-pack.ps1#L13-L17), [`macos/tools/release.sh:18-38`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/tools/release.sh#L18-L38), [`macos/tools/make-dmg.sh:20-57`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/tools/make-dmg.sh#L20-L57).

**Action and test.** Require fork-controlled identities, explicit approved destinations, verified signer and chain, matching package and tag versions, and owned delta ancestry. Use a no-publish dry run with fake destinations and missing, test or wrong-project signing conditions. Each must block public distribution. Verify actual workflow permissions and release protections before activation.

### I06

**Copying benchmark text can send results to the original site**

**Medium · Confirmed · Static request trace, no live submission · S**

Copy text calls the same short-link logic used for sharing. On a cache miss it attempts to POST timing, hardware, OS and version data to `rustyfiles.com/api/r` before writing the clipboard. The privacy table only describes opening a browser. This is user-triggered and distinct from passive telemetry.

**Evidence.** [`crates/rf-app/src/bench_view.rs:22-23,305-342,386-448,785-790,1244-1256`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bench_view.rs#L22-L23), [`PRIVACY.md:6-16`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/PRIVACY.md#L6-L16).

**Action and test.** Make copying strictly local. Offer hosted sharing as a separate, disclosed choice only after service ownership and retention are reviewed. With a recording transport and synthetic measurements, assert no request on copy, explicit allowed fields on share and useful offline results.

### I07

**Portable settings can carry a private calendar subscription**

**Medium · Confirmed · Static serialization and migration trace, no personal settings accessed · M**

The calendar UI describes a local subscription address. Configured values are serialized. The export removes selected private keys but leaves this one, and portable first-fill can copy settings and the local calendar cache under its ordinary file rules. An export shared for troubleshooting or copied to removable storage could disclose private information. The calendar is empty by default. No actual disclosure is established.

**Evidence.** [`crates/rf-app/src/dock_page.rs:989-997`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/dock_page.rs#L989-L997), [`crates/rf-app/src/settings.rs:1492-1495,2007`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings.rs#L1492-L1495), [`crates/rf-app/src/settings_view.rs:5914-5923`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_view.rs#L5914-L5923), [`crates/rf-app/src/settings_transfer.rs:17-33,72-96,120-149,157-171`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_transfer.rs#L17-L33), [`crates/rf-app/src/dock/cal_feed.rs:47-73,100-124`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/dock/cal_feed.rs#L47-L73), [`crates/rf-win/src/portable.rs:31-46,70-96`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/portable.rs#L31-L46).

**Action and test.** Keep subscriptions and cached events local by default. Use an allowlist of transferable preferences and preserve local choices on import. Test export, import and both portable seed paths with inert marker values. Verify no markers or event cache travel, while ordinary appearance preferences still round-trip. Review other account-specific settings before enabling automatic migration.

### I08

**Locked source revisions coexist with different cross-platform dependency sets**

**Medium · Confirmed · Lockfile and manifest inspection, behavioral divergence unresolved · M**

All resolved Git records are revision-pinned. The GPUI patch still depends on a repository under the original account for a fresh restore. The shared RAR library resolves to different registry versions in the two workspaces. Mac compilation and Windows x64 CI do not consistently enforce the locks. A clean rebuild needs independent verification before claiming parity.

**Evidence.** [`Cargo.toml:21-29,217-221`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/Cargo.toml#L21-L29), [`Cargo.lock:2391-2631,3696-3698,7143-7146`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/Cargo.lock#L2391-L2631), [`crates/rf-archive/Cargo.toml:18-19`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-archive/Cargo.toml#L18-L19), [`crates/rf-mac/Cargo.lock:1740-1743`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/Cargo.lock#L1740-L1743), [`crates/rf-app/src/lib.rs:633-650`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/lib.rs#L633-L650), [`macos/build.sh:12-33,59-74`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/build.sh#L12-L33), [`.github/workflows/ci.yml:11-22,24-42,44-58`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/ci.yml#L11-L22).

**Action and test.** Preserve pinned revisions. Record a verified restore cache, enforce both lockfiles in clean builds and compare the same archive corpus before deciding whether to align versions. Verify the single GPUI backend and confirm the release build can use previously approved inputs without new network fetches.
