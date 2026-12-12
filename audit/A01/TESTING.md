# A01 | Evidence and verification plan

[Krazzioso/rustyfiles @ 6a651b90f1187b660f433f1b483a3bb721ac860e](https://github.com/Krazzioso/rustyfiles/tree/6a651b90f1187b660f433f1b483a3bb721ac860e)

**Native status is unverified.** No Cargo command, Swift build, application binary, external executable, benchmark, install, shell switch, OS registration or third-party service test ran. No pass or failure is attributed to the inherited application. All recommended test procedures below are future work.

## What ran in this audit

| Check | Observed result | Limit |
|---|---|---|
| GitHub branch, comparison and tree reads | Development had the requested SHA. The frozen and main refs matched `de17f27a978006527ae471cc26259fee708a058c`. One commit ahead, zero behind, only `AGENTS.md` changed (+25, −8). The recursive tree was untruncated, 1,489 entries, 1,366 blobs. | A snapshot, independent of any installer. |
| Fork activity | The all-state issues and pulls listings were empty. Exact head-SHA workflow run queries for the base and development both returned zero records. | Cannot infer the status of a maintainer's PC, another repository or a disabled job. |
| Text assertions on the pinned tree | All ten structural assertions below completed. 16 members, 19 manifests including root, Mac and vendor, 38 direct files at member `tests/*.rs` roots. The two fixture names checked exist. | Counts are file and package records, never test counts. No compilation, resolver execution or binary fixture inspection. |
| Root and Mac lock scans | Root had 1,093 package blocks, 1,049 registry, 27 Git and 17 local. Mac had 348, 343, zero and five respectively. All registry blocks had a 64-hex checksum field. All 27 Git requests had matching full resolved revisions. The single GPUI platform patch matched the root revision. | Checks field structure and internal agreement. No remote content or cryptographic verification. The Mac Git predicate has zero inputs. |
| Catalog shape | Seven SHA-256 strings had the expected hexadecimal length. Mac URL labels and the shared available version differ ([I04](FINDINGS.md#i04)). | No retrieval or comparison of package bytes. |
| Independent decision models | [D01](FINDINGS.md#d01) ended with T containing only the second value. [P01](FINDINGS.md#p01) started zero periodic workers over 3,601 ticks. [R03](FINDINGS.md#r03) ended on A after B saved first. [P03](FINDINGS.md#p03) produced 20,480 visible indices instead of 20,478, one duplicate and one filtered index. | In-memory JavaScript translations of specific decisions. No Rust execution, UI simulation, OS calls or timing measurement. |
| Local execution preflight | The Windows command host failed during process creation, including error 1920. No usable local build shell was established. | Does not establish that Rust is missing or that a build would fail. |

<details>
<summary>Reproduce the ten metadata assertions</summary>

Supply `read(path)` with UTF-8 text and `paths` with repository-relative blob paths from the unmodified audit base. The script is self-contained logic for that data, without network or filesystem operations. The root members are a single JSON-compatible list at this revision.

```js
(read,paths) => {
 const checks=[],ok=(k,v)=>{if(!v)throw Error(k);checks.push(k)};
 const root=read("Cargo.toml");
 const members=JSON.parse(root.match(/^members = (.*)$/m)[1]);
 const mans=paths.filter(p=>p.endsWith("Cargo.toml"));
 ok("workspace",members.length===16&&mans.length===19&&members.every(x=>mans.includes(x+"/Cargo.toml")));
 const packages=p=>read(p).split(/^\[\[package\]\]$/m).slice(1);
 const locks=["Cargo.lock","crates/rf-mac/Cargo.lock"].map(p=>{
   const all=packages(p),registry=all.filter(c=>c.includes('source = "registry+'));
   const git=all.filter(c=>c.includes('source = "git+'));
   ok("checksum shape "+p,registry.every(c=>/^checksum = "[a-f0-9]{64}"$/m.test(c)));
   ok("git revision "+p,git.every(c=>/\?rev=([a-f0-9]{40})#\1"/.test(c)));
   const local=all.filter(c=>!c.includes('source = "')).map(c=>c.match(/name = "(.*?)"/)[1]).sort();
   return [all.length,registry.length,git.length,local];
 });
 ok("root locals",locks[0][3].join()===[...members.map(x=>x.split("/")[1]),"velopack"].sort().join());
 ok("Mac locals",locks[1][3].join()==="rf-archive,rf-core,rf-mac,rf-nearby,velopack");
 const layer=packages("Cargo.lock").filter(c=>c.includes('name = "gpui-pre-windows"'));
 ok("GPUI",layer.length===1&&layer[0].includes("gelenmedya/gpui-pre-windows")&&layer[0].includes(root.match(/gpui-pre-windows = .*rev = "(.*?)"/)[1]));
 const tests=paths.filter(p=>/^(?:crates|tools)\/[^/]+\/tests\/[^/]+\.rs$/.test(p));
 ok("fixtures",["h264.mp4","silent.mp3"].every(f=>paths.includes("crates/rf-player/tests/data/"+f)));
 const ci=read(".github/workflows/ci.yml").split("\n").filter(l=>/run: cargo /.test(l));
 ok("CI recipes",ci.length===5&&ci.filter(l=>l.includes("--locked")).length===3);
 return {checks,locks:locks.map(([a,r,g,l])=>[a,r,g,l.length]),testRoots:tests.length};
}
```

</details>

<details>
<summary>Reproduce the four decision models</summary>

[D01](FINDINGS.md#d01) assumes two approved same-target replacements succeed in order. [P01](FINDINGS.md#p01) holds the ordinary worker loop active without external resets. [R03](FINDINGS.md#r03) isolates one key with the older worker delayed. [P03](FINDINGS.md#p03) assumes 39 batches of 512 entries with index 0 hidden, then another 512 containing hidden index 19,968. The append branch starts at visible length. The final resort is outside the model.

```js
function scenarios() {
  const current = new Map([["A","one"],["B","two"],["T","old"]]);
  const taken = new Set(), conflicts = [];
  for (const src of ["A","B"]) {
    if (taken.has("T")) throw Error("target was reserved");
    if (current.has("T")) conflicts.push([src,"T"]);
    else taken.add("T");
  }
  for (const [src,dst] of conflicts) {
    current.set(dst,current.get(src));
    current.delete(src);
  }
  let busy=false, starts=0;
  for (let sec=1;sec<=3601;sec++) {
    const previous=busy;
    busy=true;
    if (!previous && sec>=1800) { starts++; busy=false; }
  }
  const saves=[{seq:1,value:"A"},{seq:2,value:"B"}];
  let baseline="initial",disk=baseline;
  for (const x of saves.reverse()) {
    if (x.value!==baseline) disk=x.value;
    baseline=x.value;
  }
  const visible=Array.from({length:19967},(_,i)=>i+1);
  for(let n=visible.length;n<20480;n++) visible.push(n);
  return {destinations:[...current],starts,disk,rows:visible.length,
    duplicates:visible.length-new Set(visible).size,hidden:visible.includes(19968)};
}
scenarios()
```

</details>

## What the repository actually checks

The maintainer describes real-PC use and more than 4,000 automated tests per push ([`README.md:545-553`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/README.md#L545-L553)). That is a report about development practice. The pull request workflow itself explicitly distinguishes local runs from CI ([`.github/workflows/ci.yml:3-22`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/ci.yml#L3-L22)). Its five Cargo invocations consist of Windows workspace tests and an x64 release build without explicit lock enforcement, a locked ARM64 cross-build, and locked Linux crate check and test. Three contain `--locked`. No native ARM runtime or Mac job appears there ([`.github/workflows/ci.yml:24-83`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/ci.yml#L24-L83)). The tag workflow builds locked packages with a distinct publication path ([`.github/workflows/release.yml:9-21,51-80,200-257`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/release.yml#L9-L21)). Source configuration cannot establish that an exact commit has passed or that a signer is authorized.

The 38 direct integration-test roots comprise 26 rustdecoder files, five each in rf-player and rf-shellguard, one in rf-nearby and one in rf-jxl. Embedded module tests cover much of the Windows operation logic. This inventory excludes support modules nested under tests and says nothing about generated, conditional or ignored cases. Do not rank crates by these counts.

### Selected test oracles inspected, none executed

| Area and paths | What the assertions can establish | What still needs evidence |
|---|---|---|
| [`crates/rf-win/src/fastcopy.rs:1521-1574,1817-1859,1920-1943,2026-2070`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastcopy.rs#L1521-L1574) | Staged crash under Full, a cross-volume code path exercised on one volume, equal metadata despite changed bytes, pre-cancel, and a previously authorized replace whose finish record is absent. | A formerly free target occupied by a stranger is a different case. Exercise live mid-write cancellation, unavailability, new children, empty folders and verified cleanup across actual disposable volumes. |
| [`crates/rf-win/examples/crashcopy.rs:10-22`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/examples/crashcopy.rs#L10-L22) and [`crates/rf-win/examples/resumecopy.rs:22-44`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/examples/resumecopy.rs#L22-L44) | Example processes exit on a timer and resume jobs from a supplied folder. Useful ingredients for a harness. | No automatic pre/post inventory comparison. The timer can lose the race. A normal process exit does not prove recovery from a device losing buffered writes. |
| [`crates/rf-win/src/fastdelete.rs:239-269`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastdelete.rs#L239-L269) and [`crates/rf-app/src/bulk_rename.rs:635-650`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bulk_rename.rs#L635-L650) | Real junction creation must succeed, a sentinel outside the deleted subtree survives, and a locked swap checks both original payloads after rollback. | Repeat with interruption, simultaneous name allocation, inaccessible metadata and multi-step undo after a successful swap. |
| [`crates/rf-app/src/settings_merge.rs:295-355,407-436,479-518`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/settings_merge.rs#L295-L355) and [`crates/rf-app/src/layouts.rs:295-309`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/layouts.rs#L295-L309) | Multiple keys, unknown keys, failed-save retention and queued layout ordering. | Force reverse arrival of snapshots from the same producer, timeout the other process and assert the last intended session survives. |
| [`crates/rf-app/src/addons.rs:632-663`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/addons.rs#L632-L663) and [`crates/rf-app/src/installer.rs:666-678,795-803`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/installer.rs#L666-L678) | Local ZIP digest rejection and subsequent switch, plus startup argument policy. A separate live TLS check is ignored. | The ZIP test alters process-global configuration. Isolate it. Prove catalog authorization, cached-package rejection and rollback with inert data, never a live update. |
| [`crates/rf-shellguard/tests/dryrun_proof.rs:38-68,103-171,187-203`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-shellguard/tests/dryrun_proof.rs#L38-L68) | Source-string restrictions, recovery plans and a real before/after state directory comparison on corrupt input. | A lexical restriction cannot prove the behavior of indirect calls. More useful evidence comes from fake OS actions and an unchanged external-state ledger. |
| [`crates/rf-archive/src/lib.rs:2248-2296`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-archive/src/lib.rs#L2248-L2296) and [`crates/rf-archive/src/edit.rs:723-755`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-archive/src/edit.rs#L723-L755) | Link and junction cases, encryption preservation, original bytes under immediate cancellation. | Competing writers, unrelated sibling files, post-write failure, partial enumeration and final rename denial. |
| [`crates/rf-nearby/tests/loopback.rs:58-79,112-146,162-194,229-266`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-nearby/tests/loopback.rs#L58-L79) | Isolated state, discovery disabled, local offer/pairing and a pre-seeded incorrect partial, failure and successful retry. | Real dropout and cancellation ordering, changed retry manifest, extra stale files, partial multi-root publication and residual task count. |
| [`crates/rf-jxl/tests/roundtrip.rs:99-111,180-213,308-316`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-jxl/tests/roundtrip.rs#L99-L111), [`crates/rf-player/tests/player.rs:17-69`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-player/tests/player.rs#L17-L69) | Two independent decoders, quality thresholds and alpha checks. Null-sink timing, seek and playback state. | Very large image test is ignored. Physical audio, GPU presentation, remote stream failures and device loss require separate evidence. |
| [`crates/rustdecoder/tests/gpu_h264.rs:86-98,146-160`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rustdecoder/tests/gpu_h264.rs#L86-L98), [`crates/rustdecoder/tests/container_robust.rs:19-30,43-79`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rustdecoder/tests/container_robust.rs#L19-L30) | Real frame comparison when provisioned. Container tests include non-crash exercises. | GPU or generator absence can produce an early return. Record actual compared frames. Discarded sample-read results cannot establish decoding correctness. |
| [`crates/rf-mac/src/lib.rs:668-686`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-mac/src/lib.rs#L668-L686) and [`macos/Sources/RustyFiles/SelfTest.swift:380-415`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/SelfTest.swift#L380-L415) | Duplicate-name resort by index. Unreadable source and an actual mounted exFAT test image in the self-test logic. | Tab rehydration uses a different identity. Fixed waits can mistake an unfinished action for a refused one. Use a completion signal and assert the error and both inventories. |
| [`crates/rf-linux/src/lib.rs:47-79`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-linux/src/lib.rs#L47-L79) and [`.github/workflows/ci.yml:72-83`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/ci.yml#L72-L83) | Crate-level rename behavior including collision and dangling links. | No proof of a functioning Linux desktop, real transfer or recycle UI. |

### Isolation hazards

Tests can reach the real Recycle Bin and icon state ([`crates/rf-win/src/fastrecycle.rs:372-408,443-467`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/fastrecycle.rs#L372-L408)). SFTP tests return normally unless environment prerequisites are present ([`crates/rf-win/src/sftp.rs:530-550`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/sftp.rs#L530-L550)). The shell guard condition can explicitly print a non-run message ([`crates/rf-win/src/engine_guard.rs:183-190`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-win/src/engine_guard.rs#L183-L190)). The payload test may return with no results ([`crates/rf-app/src/bench_view.rs:1364-1372`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/src/bench_view.rs#L1364-L1372)). On Mac, startup apply precedes the app delegate's self-test condition ([`macos/Sources/RustyFiles/main.swift:3-14`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/main.swift#L3-L14) and [`macos/Sources/RustyFiles/AppDelegate.swift:13-41`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/macos/Sources/RustyFiles/AppDelegate.swift#L13-L41)). On Windows the built-in benchmark may modify a third-party profile ([P04](FINDINGS.md#p04)). A test folder alone is insufficient.

## Proposed baseline protocol

1. **Freeze inputs.** In separate clean, disposable environments use the frozen baseline first and the unmodified development SHA second. Keep the same SDK, toolchain, dependency cache, locale, timezone, hardware class, feature flags and target. Hash the two locks before and after. Pin a distinct target directory per revision. Record the build metadata in [`crates/rf-app/build.rs:7-26`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/crates/rf-app/build.rs#L7-L26), especially head, dirty state and time. Identical application sources can yield different embedded revisions.
2. **Separate compilation from execution.** Review build scripts and resolve the pinned inputs into an approved cache. Start with `cargo metadata --locked --offline`, `cargo test --locked --offline --workspace --no-run` on Windows and a locked release build of the five packages in [`.github/workflows/release.yml:59-59`](https://github.com/Krazzioso/rustyfiles/blob/6a651b90f1187b660f433f1b483a3bb721ac860e/.github/workflows/release.yml#L59). Check the ARM64 target, the Linux crate in a Linux runner and the Mac manifest separately with its lock. Generate Swift bindings only in a disposable copy. A cold-cache failure is a prerequisite failure. Record it separately from compilation.
3. **Start with pure tests.** Run the reviewed planner, state-machine, merge, sort, journal reader and protocol fixtures before native integration. Give each process a new profile, temp and config tree, no access to personal drives, no outbound application network, no inherited test-server or update settings. Windows `RUSTYFILES_CONFIG_DIR` and `RUSTYFILES_MULTI_INSTANCE=1` are supplementary. Use fake registry, launcher, clipboard, updater and remote storage adapters. Run environment-mutating tests in their own processes. The full suite needs a separately provisioned lab and review of its OS effects.
4. **Exercise state transitions deterministically.** Use barriers before and after plan, open, first write, publish, verification, original removal, inverse registration and journal retirement. At each boundary inject cancel, worker exit, space denial, access loss, late destination creation, source replacement, device disappearance and stale UI completion. Repeat recovery twice. Cover same volume, two volumes, simulated share, case-only changes, long names, composed/decomposed Unicode, non-round-tripping native names, links, nested directories, named streams and ACLs. Record unsupported metadata explicitly.
5. **Use an independent oracle.** Record opaque fixture IDs, relative native names, object IDs if supported, link targets, kind, length, independent byte digest, timestamps, expected ownership and all unrelated sentinels. Compare source, destination, temporary files, journal, history and presented outcome after every run. Require zero unrelated changes, no source cleanup without the intended verified result, no successful card for an unreported omission, exact inverses where promised and explicit limits elsewhere. Validate negative controls that must refuse operation.
6. **Report reproducibly.** Attach both revisions, target and runner, exact command and environment names without secrets, per-case seed and capabilities, attempted/executed/skipped/ignored counts, durations, pre/post manifests and first divergent event. Preserve a sanitized failing fixture. Run timing outliers in isolation without loosening thresholds. Use [the performance protocol](PERFORMANCE.md) after correctness. Feed isolation, signer provenance, installation or shell integration require a separate decision and approved environment.

A future change is ready for review when both reference runs are classified, its targeted failure is reproduced on the unchanged source, and the new run proves the postcondition under the same conditions. A claim about a provider or architecture needs results for that provider or architecture.
