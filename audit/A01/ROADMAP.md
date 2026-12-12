# A01 | Engineering roadmap

[Krazzioso/rustyfiles @ 6a651b90f1187b660f433f1b483a3bb721ac860e](https://github.com/Krazzioso/rustyfiles/tree/6a651b90f1187b660f433f1b483a3bb721ac860e) · [Findings](FINDINGS.md) · [Test protocol](TESTING.md) · [Preservation criteria](PRESERVE.md)

**First decision point**

Can an isolated build browse a synthetic tree, perform a two-file Shelf move, survive an interruption, explain the result and undo only what it owns? This is the first useful demonstration of the fork. A successful demo is one case within a larger release gate.

The order below is a recommendation. A disabled feature can wait for its own gate if every entry point really is unavailable, including startup, retries, import, shortcuts and background tasks. The roadmap does not authorize installation, registry changes, shell replacement, publication or changes to the protected branches. Keep the original unchanged. Use separate, reviewable changes from development for future approved work.

## Phase 0 | Establish control before starting the application

Start **01**, **02** and the model design for **04** in parallel. Only static review, isolated compilation and inert fixtures belong in the initial environment. A missing prerequisite is a recorded block. Use S, M and L as defined in the [register](FINDINGS.md). Risk describes what the proposed work could break.

### 01 · Produce a trustworthy unchanged baseline

**Reason and benefit.** [R06](FINDINGS.md#r06), [I08](FINDINGS.md#i08). Separate inherited behavior from regressions, skipped capabilities and runner mistakes. **Depends on** clean disposable runners and reviewed offline inputs. **L. Risk** of touching a real profile or confusing cold caches with compiler failures.

**Accept when** both pinned revisions have an explicit per-target build and test ledger, locks unchanged, commands and prerequisites recorded, and no unclassified skip or early success in the required lanes. Demonstrate a missing fixture and a provisioned fixture. Require actual locked compilation and passing mandatory cases on each claimed target before declaring it supported. Keep unprovisioned lanes visibly blocked. Follow [Testing](TESTING.md).

### 02 · Separate software authority and product identity

**Reason and benefit.** [I01](FINDINGS.md#i01), [I02](FINDINGS.md#i02), [I03](FINDINGS.md#i03), [I04](FINDINGS.md#i04), [I05](FINDINGS.md#i05), [I08](FINDINGS.md#i08), [W02](FINDINGS.md#w02), [W05](FINDINGS.md#w05). Prevent foreign package selection, shared installation changes and publication under inherited identities. **Depends on** the [identity inventory](INDEPENDENCE.md) and an owner-selected namespace before packaging. **L. Risk** of breaking legitimate upgrades, licensing obligations, provider checks or recovery of earlier settings.

**Accept when** a recording transport and fake process host see no acquisition or application in the development profile, including a foreign cached update at startup. Test manual, automatic, delta, full, offline and add-on paths on Windows and Mac. Compare two synthetic installations before and after every simulated maintenance operation. Require zero foreign writes, no implicit association changes, no inherited publication destination and accurate installed versions. Keep authorized downloads off until independently validated publisher, channel, product, architecture, digest and rollback rules pass negative and positive fixtures. Preserve attribution and checks. Inspect proposed packages without executing them.

### 03 · Make browsing and diagnostics genuinely local

**Reason and benefit.** [I06](FINDINGS.md#i06), [I07](FINDINGS.md#i07), [M04](FINDINGS.md#m04), [P04](FINDINGS.md#p04), [R05](FINDINGS.md#r05). A user should be able to copy benchmark text, export preferences or inspect a selection without sending data, exporting private history, or disturbing another application. **Depends on** 02 for integration tests. **M. Risk** of losing legitimate preferences or breaking automation clients.

**Accept when** local copy causes zero requests, any optional submission has a separate reviewed preview, and benchmark cleanup touches only its own disposable processes and files. Export an allowlisted synthetic profile on each platform. Verify no calendar credentials, local history or external activation by default. Reject malformed imports without partial changes. Exercise 9,999 through 100,000 selected rows and require bounded enumeration, clear truncation and no action derived from incomplete state.

## Phase 1 | Establish one safe Windows operation from end to end

### 04 · Define an item result and prove the planner

**Reason and benefit.** [D01](FINDINGS.md#d01), [D05](FINDINGS.md#d05), [D06](FINDINGS.md#d06), [R07](FINDINGS.md#r07). Give the planner, worker, status card and history a common description of each output. **Depends on** 01 for the unchanged comparison. **L. Risk** of treating provider-specific behavior as interchangeable or slowing large plans.

**Accept when** one resolved output has at most one writer, even with nested merges, name collisions and Replace applied to all. Record original observation, intended action, resolved name, existing occupant and decision, engine, publication, verification, cleanup, inverse eligibility and errors. Count empty directories as separate obligations. Prove the following cases before moving beyond one local volume.

| Fixture | Required result |
|---|---|
| Two same-name inputs, free target | Two distinct outputs or an explicit skip with the skipped original retained. |
| Same inputs, existing target, both replacements requested | Resolve the competing inputs explicitly. No incoming object may silently replace another. Assert all independent payload digests. |
| Late occupant during Flatten or rollback | Preserve the occupant exactly. Refuse, replan or ask again. |
| Empty directory denied or fallback to a different provider | Name the omission or reduced guarantee. Never mark an unverified shell result Fully verified. |

### 05 · Make recovery, verification and cleanup agree

**Reason and benefit.** [D02](FINDINGS.md#d02), [D03](FINDINGS.md#d03), [D04](FINDINGS.md#d04), [D05](FINDINGS.md#d05), [D06](FINDINGS.md#d06), [D11](FINDINGS.md#d11). A user can retry after disconnect or interruption without approving a new overwrite or sacrificing an unseen original. **Depends on** 04. **L. Risk** of incompatible journals, more storage or slower transfers. Keep older records readable and treat ambiguous ownership as a pending decision.

**Accept when** required journal failures block destructive stages, a clearly labelled copy can report reduced recovery protection, and every stage survives interruption and two successive resumes. Use two disposable volumes and a simulated provider that disconnects, returns access errors, changes identity or changes bytes while preserving size and time. A changed source, unavailable volume, uncertain destination or failed verification must never permit silent source deletion. Preserve unrelated siblings, links and newly added directory children. Declare the scope of metadata and stream preservation. Measure the cost of each check separately.

### 06 · Bind history, bulk actions and exit to real outcomes

**Reason and benefit.** [D07](FINDINGS.md#d07), [D08](FINDINGS.md#d08), [D09](FINDINGS.md#d09), [D10](FINDINGS.md#d10), [R01](FINDINGS.md#r01), [R02](FINDINGS.md#r02), [R07](FINDINGS.md#r07). Keep a user's next Undo, restart or cleanup decision tied to the observed object. **Depends on** 04 and 05. **L. Risk** of more prompts, excessive retention or a window waiting indefinitely for a lost worker.

**Accept when** two Undo/Redo cycles recover exact payloads or explain an irreversible step before it is approved. Recreated names, changed keepers and superseded rules block stale actions. A late shell completion has one dispatch and one outcome. Exercise ordinary close, manual restart, update restart and failed successor launch with jobs paused, awaiting input or outside the operation center. Require an accessible current process or a confirmed successor and a recoverable record for interrupted work. No automatic retry while the first worker can still commit.

### 07 · Restore the view and the user's intent

**Reason and benefit.** [P01](FINDINGS.md#p01), [P02](FINDINGS.md#p02), [P03](FINDINGS.md#p03), [P05](FINDINGS.md#p05), [P09](FINDINGS.md#p09), [P10](FINDINGS.md#p10), [R03](FINDINGS.md#r03), [R04](FINDINGS.md#r04). Protect decisions based on search, folder contents and preferences. **Depends on** 01, with 02 before UI runs. **M. Risk** of unnecessary rereads, selection loss or increased writes.

**Accept when** an injected clock produces periodic scans without overlap. Replaying a watcher event during listing converges with a fresh independent inventory. An unavailable folder stays visibly stale or failed. Every displayed batch respects filters, identity and uniqueness. Search distinguishes zero matches from incomplete coverage and uses current exclusions. Reverse the order of two saves, edit a different key in another process and restore multiple windows and panes. Require newest intended values, unrelated settings intact and no lost window.

**First milestone.** After 01–03 and the browsing part of 07, review a read-only lab build. After 04–07, review the smallest mutation-capable lab build. Require release-profile behavior, isolated failure fixtures, documented exclusions and a separately approved environment before any installation trial. A passing local disk case cannot qualify remote moves or the shell.

## Phase 2 | Required before enabling the affected feature

Each row is an independent work item. The corresponding register entries identify the code, proposed changes and test cases. A limited Windows product need not ship any of these integrations.

| Item and reason | Dependencies and engineering risk | Expected benefit and acceptance criteria |
|---|---|---|
| **08 · Remote cut and upload** ([F01](FINDINGS.md#f01), [F03](FINDINGS.md#f03)). Bind each deletion to the delivered item. | 04–06. L. Providers may lack reliable identity or a complete listing. | Prevent loss of skipped, changed or new children. Use a recording provider with partial enumeration and a new remote child. Paste and drop must report the same delivered, retained and failed sets. Keep copy-only behavior when removal cannot be justified. |
| **09 · Archive and conversion outputs** ([F02](FINDINGS.md#f02), [F04](FINDINGS.md#f04), [F09](FINDINGS.md#f09), [F10](FINDINGS.md#f10)). Make temporary ownership, warnings and secret handling explicit. | 04, 05. M. A new staging policy can consume disk space or change compatibility. | A pre-existing sibling survives concurrent edits, full disk, cancellation and rename denial. Only complete sheets appear under final names. Compare input and output inventories. Surface every omission. Keep protected formats unavailable when a private encoder interface cannot be provided. |
| **10 · Ferry** ([F05](FINDINGS.md#f05), [F06](FINDINGS.md#f06), [F07](FINDINGS.md#f07)). Bind retries to a peer and exact manifest, and give cancellation one owner. | 04, 05. L. Protocol changes can break older peers or discard useful partials. | Two local peers with the same root name cannot mix output. A changed retry publishes exactly the approved set. Success, failure and cancel each deliver one terminal event and return task counts to baseline. Show unsupported origin marking before opening. |
| **11 · Preview and media** ([F08](FINDINGS.md#f08), [R06](FINDINGS.md#r06)). Separate failure-prone handlers from unrelated jobs. | 01, 02, 06. L. Extra processes can increase startup time and memory. | Inject a stalled handler and an exited worker in a release build. The parent, another transfer and cancellation must remain usable. Record activation mode, compared frames, process cleanup, peak memory and time to first preview. Require a reduced preview on failure. |
| **12 · Folder and dialog integration** ([W02](FINDINGS.md#w02), [W03](FINDINGS.md#w03), [W06](FINDINGS.md#w06)). Give registration and requests a verifiable owner. | 02, 06. L. Prior preferences, unrelated programs and multiple builds can interact. | Use a simulated registry and launcher. A lost lock causes no mutation. Partial writes preserve the last usable DLL and launcher pair. Disable restores owned values while preserving later foreign changes. Each forwarded open is acknowledged once or visibly unresolved. |
| **13 · Shell, taskbar and elevated helper** ([W01](FINDINGS.md#w01), [W04](FINDINGS.md#w04), [W05](FINDINGS.md#w05), [W07](FINDINGS.md#w07)). Design removal before activation. | 02, 06, 12. L. A failed rollback can affect the next sign-in. | In a fake OS, uninstall never removes the selected sign-in target, a taskbar timeout preserves retry state, denied changes leave Dock alone and removal identifies residual tasks per user. Check all install paths. Keep these features off pending specialist review and separately approved disposable OS trials. |
| **14 · macOS correctness** ([M01](FINDINGS.md#m01), [M02](FINDINGS.md#m02), [M03](FINDINGS.md#m03), [M04](FINDINGS.md#m04), [M06](FINDINGS.md#m06), [M07](FINDINGS.md#m07), [M08](FINDINGS.md#m08)). Establish independent Swift and bridge behavior. | 01–05 for policy and fixtures. L. Sharing Windows implementation details would obscure Mac semantics. | Preserve exact URL selection for duplicate basenames, match search results across poll rates, exclude local history, retain partial inverses and refuse cleanup on changed or incomplete copies. Use identical manual-only rule fixtures on both platforms. Require no disk scan on the UI thread during syntax checks and only current previews after delayed results. |

## Phase 3 | Discretionary investment after the relevant safety gates

| Item and objective | Justification, benefit and dependency | Risk, effort and decision rule |
|---|---|---|
| **15 · Measure real navigation and transfer latency** | [P04](FINDINGS.md#p04), [P06](FINDINGS.md#p06), [P07](FINDINGS.md#p07), [P08](FINDINGS.md#p08). After 01, 03, 04 and 07, compare first usable, complete and verified outcomes. Target skewed planning, repeated membership checks and render-time path probes. | M. Faster partial results can hide errors or consume more memory. Suppress invalid rankings immediately. Use the [measurement plan](PERFORMANCE.md). Require matching manifests and work counts, no unowned state changes, repeatable improvement beyond measured noise and no regression outside predeclared latency or memory budgets. |
| **16 · Make completed jobs inspectable** | [D01](FINDINGS.md#d01)–[D07](FINDINGS.md#d07), [F04](FINDINGS.md#f04). After 04–07, combine Shelf, previews, destination choices and item outcomes into one readable transfer report. Help users resolve only the exceptions. | M. Extra prompts and persistent paths can create friction and privacy cost. Test a clean transfer and a mixed batch with fresh users. Require correct identification of delivered, retained, unverifiable and reversible items without logs. Keep clean batches concise, retention bounded and sharing explicit. |
| **17 · Evaluate Linux only against demonstrated demand** | [M05](FINDINGS.md#m05). After 01 and 07, validate the adapter with a real read-only UI target before promising a port. Reuse the core without overextending platform claims. | L. Parallel UI maintenance can displace safety work. Proceed only with a platform owner, a working target and passing native fixtures for cancellation, symlinks, arbitrary native names, unavailable operations and incomplete results. |
| **18 · Test whether assisted organization adds value** | [R05](FINDINGS.md#r05), [D09](FINDINGS.md#d09), [M06](FINDINGS.md#m06), [M07](FINDINGS.md#m07), [I07](FINDINGS.md#i07). After 03, 04, 07 and 16, compare local rule suggestions with the existing deterministic organizer for a selected set of files. | M for a prototype. Selection leakage, stale proposals and unnecessary automation are the main risks. Require an explicit session grant, bounded metadata, zero ambient access or transmission, no mutation and rejection of stale or truncated selections. Continue only if users finish representative tasks faster without increasing wrong choices. |

### Limits for AI and MCP

Start with ordinary rule preview as the control. A model could translate a request into an existing filter or explain why some items were excluded. If an MCP interface is justified, give it a short-lived handle to an explicitly selected snapshot and a read-only proposal method. Treat filenames and document text as data. Do not inherit the script endpoint's entire cross-window view. No arbitrary filesystem path, command execution, background indexing or automatic acceptance. Render the exact proposed changes in the existing UI. Revalidate identities, rules and consent in the ordinary operation engine if the user later chooses to act. Drop the experiment if the deterministic workflow is as good.

## Dedicated investigations and order

| Owner | First assignment and handoff |
|---|---|
| Baseline and release engineer | Start 01 immediately. Produce capability-aware results and a reviewed input inventory for 02. |
| Distribution and identity engineer | Start 02 in parallel. Deliver an inert two-product coexistence test and a channel decision matrix before any launch review. |
| Filesystem and recovery engineer | Own 04–06. First deliver [D01](FINDINGS.md#d01) and [D02](FINDINGS.md#d02) as failing deterministic cases with an independent content inventory. Retain explicit refused and unknown outcomes. |
| Windows view and performance engineer | Start with 07 and a synthetic clock. Prove correctness before reporting on 15. |
| Protocol and archive reviewers | Once 04 is specified, test 08–10 separately. Return the guarantees each provider can actually meet. |
| Windows integration and native-code specialists | Review 11–13, including unsafe ownership, COM lifetimes, cancellation and cleanup. Keep shell and privileged operations simulated initially. |
| Mac engineer | Use 14 to challenge the shared outcome model on a second platform. Return concrete incompatibilities before changing shared types. |

If the first implementation cannot keep the official installation untouched or preserve every unapproved object in the 04–06 fixtures, stop adding features. Decide whether to ship a narrower browser or retain only the reusable engines. Do not trade these criteria for an attractive speed result.
