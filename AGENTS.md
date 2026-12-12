# For AI coding agents working on rustyfiles

Short rules for a tool that writes code here (and for the person driving it). The human version is
[CONTRIBUTING.md](CONTRIBUTING.md); where the two differ, this file is the stricter one.

## Before you write anything

1. **Work from the assigned branch of `Krazzioso/rustyfiles`.** This is an independently maintained fork.
   Do not fetch and merge, rebase onto, or synchronize with `gelenmedya/rustyfiles` unless the owner
   explicitly authorizes a particular upstream import. The upstream repository may be read for research;
   it is not the source of truth for this fork. Do not open upstream pull requests or issues without approval.
2. **Check that the work is still needed in this fork.** Read relevant issues and comments, inspect the
   assigned branch, and check existing local pull requests for duplicate work. Upstream fixes can inform
   the investigation but are not automatically incorporated.
3. **Find the cause before the fix.** Reproduce the problem, or measure it, and say in the pull request
   what the cause was. A change that makes the symptom go away without a named cause is not taken.

## Fork development controls

- Frozen source baseline: `de17f27a978006527ae471cc26259fee708a058c`
  (`baseline/upstream-2026-12-12`). Preserve it; do not rewrite or synchronize this branch.
- Keep `main` unchanged until the owner approves an integration. Use a task branch from
  `development` and review changes there before merging. Do not force-push or publish releases.
- Initial gate: audit upstream-controlled app updates (Windows and macOS), pending update
  application, add-on catalogues, package identities, release workflows and external dependencies.
  Do not install or publish a modified build until the applicable update and installation paths
  are isolated and the owner has approved testing. Keep dependencies pinned; do not blindly
  replace third-party source URLs or disable security checks.
- Verify the unchanged baseline with a locked build and tests before attributing failures to
  changes. Use disposable folders and settings, not personal files. No real shell replacement
  or registry takeover during initial testing. A static review or an unexecuted test is not a pass.
- Retain the MIT license, upstream copyright and applicable third-party notices. Be explicit
  about what is inherited and what this fork changes.

## What goes into a pull request

- **One change.** No refactoring, renaming or tidying beside it.
- **Never run `cargo fmt`** and do not reformat lines you did not change: the tree is not formatted
  with rustfmt, and a reformatted file cannot be reviewed.
- **Only the files of the change.** Keep your own files out: screenshot folders
  (`.agent-screenshots/`), plans, notes, tool settings. No version bumps, no edits to
  `.github/workflows/`, `vendor/` or `Cargo.lock` unless the change is about exactly that.
- **No new dependency** without asking in the issue first.
- **A new setting is off by default** (unless it fixes something) and has its own switch in Settings.

## The code

- **Layout.** `crates/rf-app` is the interface (GPUI), `rf-win` everything that talks to Windows,
  `rf-core`, `rf-archive` and `rf-nearby` are shared with the macOS app, `rf-dialog` is the DLL that
  runs inside other programs for Open/Save, `rf-shellguard` watches the Explorer replacement,
  `rf-convert` is the converter's core (pure Rust: what turns into what, and the writing). The
  macOS app (`macos/`, `crates/rf-mac`) is outside the Windows workspace and builds on a Mac only:
  if you change a public type in a shared crate, search `crates/rf-mac` for its uses.
- **Nothing waits on the interface thread.** Disk, shell and network calls run on a background
  executor; a slow or failing part must not freeze or take down another one.
- **Comments say why**, in plain English, with the issue number, the way the code around them does.
- **Interface texts** are written in Turkish inside `t!("...")`, with the English in
  `crates/rf-app/src/i18n_en.rs`. If you do not know Turkish, put the English in both places and say
  so in the pull request. Do not edit `crates/rf-app/locales/*.json`: the maintainer runs the
  translations.

## Building and trying

```
cargo test -p rf-app -p rf-win -p rf-core
cargo run -p rf-app --bin rustyfiles -- C:\some\folder
```

- **Try it in a copy with its own settings**, never on the user's real ones:
  `RUSTYFILES_CONFIG_DIR=<empty folder>` and `RUSTYFILES_MULTI_INSTANCE=1`.
- Do not end `explorer.exe`, change the shell in the registry, or do anything that asks for
  administrator rights as part of a test.
- Add a test for logic that can break (parsing, sorting, file operations). Tests that measure speed
  depend on the machine: if one fails, run it alone before believing it, and never loosen its limit.
- **A test fails?** Run it on the frozen baseline or the unchanged task base first. If it fails there too it is not yours: say so in
  the pull request, and do not "fix", skip or delete it on the way.
- **What CI runs on a pull request:** `cargo test --workspace`, a release build
  (`cargo build --release -p rf-app -p rf-dialog`), and a release build for Windows on ARM with
  `--locked` (`--target aarch64-pc-windows-msvc`). So the code has to compile for ARM64 too (no
  x86-only code without a `cfg`), and `Cargo.lock` has to be committed whenever a dependency changed.

## Commits and the pull request's text

- **Every commit of the branch lands in the history as it is** (branches are merged, not squashed).
  So each commit title is short, plain English, under 72 characters, and says what changed for the
  person using the program: "The tab menu has Open in terminal", not "feat: add menu item" or "fix
  review comments". Squash work-in-progress commits before asking for review.
- **Title of the pull request:** the same style.
- **Body:** what was wrong and why, what you changed, and how you tried it (Windows version, the
  steps, a picture for anything visible). Link the issue.
- **Say what you did not try.** "Compiles and the tests pass" is not "works": if the change was never
  run on a real window, write that. An honest "untested on Windows 10" is worth more than a
  confident summary.
