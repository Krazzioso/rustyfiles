# A01 | Should we build on RustyFiles?

[Krazzioso/rustyfiles @ 6a651b90f1187b660f433f1b483a3bb721ac860e](https://github.com/Krazzioso/rustyfiles/tree/6a651b90f1187b660f433f1b483a3bb721ac860e) · 12 December 2026 · [Findings](FINDINGS.md) · [Roadmap](ROADMAP.md)

**Keep the codebase. Hold installation and distribution.** Start with an independent Windows file browser in a disposable lab. Treat file mutations, system integration and each additional platform as separate release decisions. I would not entrust the inherited build with personal files.

The fork is one commit ahead of [the frozen baseline](https://github.com/Krazzioso/rustyfiles/tree/de17f27a978006527ae471cc26259fee708a058c). Only `AGENTS.md` changed. The operational behavior reviewed here is inherited. A change pushed to the original repository does not edit this branch. A packaged application can still obtain software from the original publisher.

## The decision that matters most

Consider moving two different files called `report.txt` from two folders on the Shelf into a third folder that already contains `report.txt`. Choose Replace for both conflicts. The planner can assign **both incoming files to the very same output**. If both Windows renames succeed, the second replaces the first, both source names disappear and only the second incoming file remains at the destination. No timing race is necessary. With an initially empty destination the planner already reserves the first name. That difference makes this a focused, testable defect ([D01](FINDINGS.md#d01)).

This exposes a broader weakness. Different parts of RustyFiles decide what the user approved, what arrived, what can be removed and what Undo can reverse. A folder refresh or a list of paths cannot answer all four questions.

| Decision to hold | Evidence that changes the decision |
|---|---|
| Trust Resume, Move or Undo with originals | Resume can promote a formerly free destination to Replace. The default quick cross-volume check compares metadata before later source cleanup. History cannot restore every overwritten object. [D02](FINDINGS.md#d02), [D04](FINDINGS.md#d04), [D07](FINDINGS.md#d07) |
| Treat all writers as equivalent | FTP cut can remove remote children absent from the delivered copy. Archive editing can remove an unrelated sibling temporary file. Manual and update restart bypass the ordinary wait for jobs. [F01](FINDINGS.md#f01), [F02](FINDINGS.md#f02), [R01](FINDINGS.md#r01) |
| Install a renamed build | Pending updates can run outside the polling preference. The add-on catalog and release paths retain inherited authority. Local identifiers overlap. An optional uninstall route can remove a guard still named for sign-in. [I01](FINDINGS.md#i01), [I02](FINDINGS.md#i02), [I03](FINDINGS.md#i03), [I05](FINDINGS.md#i05), [W01](FINDINGS.md#w01) |
| Promise platform parity or speed leadership | Mac has its own transfer and selection logic. Linux has a partial adapter. Windows rankings can admit incomplete samples, and the built-in test can interfere with another application's state. [M01](FINDINGS.md#m01), [M06](FINDINGS.md#m06), [M05](FINDINGS.md#m05), [P04](FINDINGS.md#p04), [P06](FINDINGS.md#p06) |

## What is worth the investment

Engineering quality is uneven. The code contains serious work on virtualized browsing, background enumeration, file identity, staged renames, recovery records, process handover and testable shell recovery. It is strongest where a decision can be tested independently of Windows. It is weakest where several successful local steps are assumed to imply a safe end-to-end outcome. Source size and reported AI assistance do not establish why this happened.

The best product opportunity is to let someone **collect files from many locations, preview the exact plan, then see what arrived, what was verified, what stayed behind and what can be undone**. Shelf, previews, an operation center and the journal already provide much of the interface and plumbing. These ingredients justify investment. There is no evidence here that competitors cannot offer the same workflow.

## What to fund first

1. Run the frozen and development builds in isolation with locked dependencies. In parallel, separate product identity, cached updates, add-ons and publishing. Keep shell registration, updater execution and live integrations out of the lab.
2. Demonstrate D01 and D02 with synthetic files. Carry a per-item record of authorization, identity, verification, publication and cleanup through one local transfer, recovery and Undo. Make every incomplete result visible. Require the same evidence from each additional provider or keep its destructive actions unavailable.
3. Prove view freshness and selection identity before tuning speed. Give Windows integration, macOS and media isolation their own reviews. Defer shell replacement, a full Linux UI and automated AI actions.

**Reconsider the fork** if the team cannot isolate it from an official installation or prove that this first transfer preserves unrelated files and accounts for every source. In that case, narrow the product to browsing or reuse selected crates in a smaller host. The current evidence does not justify a wholesale rewrite.

## Evidence and reading order

The [register](FINDINGS.md) contains 61 findings, including 21 rated high for the stated conditions. These are not 61 reproduced incidents. Repository checks and four independent decision models ran. Native builds, tests and benchmarks did not run because the local process host failed to start. OS outcomes, package behavior and real performance remain open.

- [Architecture](ARCHITECTURE.md) and [what to preserve](PRESERVE.md) identify where to start changing the code.
- [Security and data integrity](SECURITY_AND_DATA_INTEGRITY.md) and [independence](INDEPENDENCE.md) explain the release blockers.
- [Performance](PERFORMANCE.md), [testing](TESTING.md) and [coverage](COVERAGE.md) separate evidence from follow-up work.
- [Roadmap](ROADMAP.md) gives investigation owners, dependencies and acceptance criteria.
