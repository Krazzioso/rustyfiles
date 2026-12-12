//! A01 D01: exercise the public transfer path, including conflict answers and the
//! results the Status Center uses. Only the shell fallback is disabled.
use std::collections::BTreeMap;
use std::fs;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use rf_win::engine_guard::with_no_shell;
use rf_win::fastcopy::{Resolve, resume, transfer};
use rf_win::fastcopy::Resolve::{KeepBoth, Replace, Skip};
use rf_win::fileops::{Tracker, Transfer};

fn inventory(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                dirs.push(entry.path());
            } else {
                assert!(kind.is_file());
                files.insert(entry.path(), fs::read(entry.path()).unwrap());
            }
        }
    }
    files
}

struct Batch {
    root: PathBuf,
    sources: [PathBuf; 2],
    files: [PathBuf; 2],
    dest: PathBuf,
    folder: PathBuf,
}

impl Batch {
    fn new(existing: bool, merged: bool, second: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!("rf-d01-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&root).unwrap();
        let dest = root.join("dest");
        let a = root.join("left");
        let b = root.join("right");
        let sub = if merged { "project/docs" } else { "" };
        let folder = dest.join(sub);
        for dir in [&a, &b, &dest] {
            fs::create_dir_all(dir.join(sub)).unwrap();
        }
        let files = [a.join(sub).join("report.txt"), b.join(sub).join(second)];
        fs::write(&files[0], b"LEFT incoming 314159").unwrap();
        fs::write(&files[1], b"RIGHT incoming 27182818").unwrap();
        fs::write(root.join("sentinel.bin"), b"unrelated").unwrap();
        if existing {
            fs::write(folder.join("report.txt"), b"ORIGINAL destination").unwrap();
            fs::write(folder.join("sentinel.txt"), b"leave this alone").unwrap();
        }
        let sources = if merged { [a.join("project"), b.join("project")] } else { files.clone() };
        Self { root, sources, files, dest, folder }
    }

    // Each expected name describes where that source's bytes should land.
    // None means no arrival and no result pair for this source.
    fn check(&self, kind: Transfer, answers: Vec<Resolve>, arrivals: [Option<&str>; 2]) -> anyhow::Result<bool> {
        let mut expected = inventory(&self.root);
        let mut pairs = Vec::new();
        for (src, name) in self.files.iter().zip(arrivals) {
            if let Some(name) = name {
                let dst = self.folder.join(name);
                let bytes = if kind == Transfer::Move { expected.remove(src).unwrap() } else { expected[src].clone() };
                expected.insert(dst.clone(), bytes);
                pairs.push((src.clone(), dst));
            }
        }

        let mut t = Tracker::new(Box::new(|_, _, _| {}), Arc::new(AtomicBool::new(false)));
        let asked = Arc::new(AtomicBool::new(false));
        let seen = asked.clone();
        let expect_question = !answers.is_empty();
        let inputs = self.files.clone();
        let original = self.folder.join("report.txt");
        t.ask = Some(Box::new(move |conflicts| {
            assert!(!seen.swap(true, Ordering::Relaxed));
            assert_eq!(conflicts.len(), 2);
            for (c, src) in conflicts.iter().zip(&inputs) {
                assert_eq!(&c.src, src);
                assert_eq!(c.dst, original.with_file_name(src.file_name().unwrap()));
                assert_eq!(fs::read(&c.dst).unwrap(), b"ORIGINAL destination");
            }
            Some(answers.clone())
        }));
        let t = Arc::new(t);
        let result = with_no_shell(|| transfer(kind, &self.sources, &self.dest, t.clone()));
        assert_eq!(asked.load(Ordering::Relaxed), expect_question);
        let actual = inventory(&self.root);
        // The Windows baseline must fail for the specific lost-payload inventory.
        // A fixture error or an unrelated difference cannot satisfy that gate.
        if kind == Transfer::Move && matches!(&result, Ok(true)) {
            let lost_first = BTreeMap::from([
                (self.root.join("sentinel.bin"), b"unrelated".to_vec()),
                (self.folder.join("sentinel.txt"), b"leave this alone".to_vec()),
                (self.folder.join("report.txt"), b"RIGHT incoming 27182818".to_vec()),
            ]);
            assert_ne!(actual, lost_first, "D01 inventory: both sources gone, only RIGHT arrived after Ok(true)");
        }
        assert_eq!(actual, expected, "unexpected payload or path after {result:?}");
        let mut reported = t.results.lock().unwrap().clone();
        reported.sort();
        pairs.sort();
        assert_eq!(reported, pairs);
        result
    }
}

impl Drop for Batch {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}

#[test]
fn replace_twice_keeps_both_incoming_files() {
    let b = Batch::new(true, false, "report.txt");
    assert!(b.check(Transfer::Move, vec![Replace, Replace], [Some("report.txt"), Some("report (2).txt")]).unwrap());
}

#[test]
fn an_empty_destination_needs_no_answer() {
    let b = Batch::new(false, false, "report.txt");
    assert!(b.check(Transfer::Move, vec![], [Some("report.txt"), Some("report (2).txt")]).unwrap());
}

#[test]
fn only_the_replacing_source_moves() {
    let first = Batch::new(true, false, "report.txt");
    assert!(first.check(Transfer::Move, vec![Replace, Skip], [Some("report.txt"), None]).unwrap());
    let second = Batch::new(true, false, "report.txt");
    assert!(second.check(Transfer::Move, vec![Skip, Replace], [None, Some("report.txt")]).unwrap());
}

#[test]
fn keep_both_respects_existing_and_planned_numbers() {
    let b = Batch::new(true, false, "report.txt");
    fs::write(b.folder.join("report (2).txt"), b"occupied").unwrap();
    assert!(b.check(Transfer::Move, vec![KeepBoth, KeepBoth], [Some("report (3).txt"), Some("report (4).txt")]).unwrap());
}

#[test]
fn merging_two_folders_preserves_both_children() {
    let b = Batch::new(true, true, "report.txt");
    assert!(b.check(Transfer::Move, vec![Replace, Replace], [Some("report.txt"), Some("report (2).txt")]).unwrap());
    assert!(b.sources.iter().all(|s| !s.exists()));
}

#[test]
fn case_variants_compete_for_one_windows_name() {
    let b = Batch::new(true, false, "REPORT.TXT");
    assert!(b.check(Transfer::Move, vec![Replace, Replace], [Some("report.txt"), Some("REPORT (2).TXT")]).unwrap());
}

#[test]
fn copying_also_keeps_both_sources_and_distinct_results() {
    let b = Batch::new(true, false, "report.txt");
    fs::write(b.folder.join("report (2).txt"), b"occupied").unwrap();
    assert!(b.check(Transfer::Copy, vec![Replace, Replace], [Some("report.txt"), Some("report (3).txt")]).unwrap());
}

#[test]
fn aliases_of_the_destination_are_neither_replaced_nor_deleted() {
    let b = Batch::new(false, false, "other.txt");
    for src in &b.files {
        fs::hard_link(src, b.dest.join(src.file_name().unwrap())).unwrap();
    }
    assert!(b.check(Transfer::Move, vec![], [None, None]).unwrap());
}

#[test]
fn a_failed_numbered_move_cannot_retry_over_its_peer() {
    let b = Batch::new(true, false, "report.txt");
    // Permit reads and writes but deny delete sharing, so MoveFileExW cannot rename it.
    let _held = fs::OpenOptions::new().read(true).share_mode(1 | 2).open(&b.files[1]).unwrap();
    let err = b.check(Transfer::Move, vec![Replace, Replace], [Some("report.txt"), None]).unwrap_err();
    assert!(err.downcast_ref::<rf_win::engine_guard::PartlyDone>().is_none(), "sent to the shell");
    assert!(err.to_string().contains(&b.files[1].display().to_string()), "{err}");
}

#[test]
fn two_failed_moves_cannot_be_retried_as_one_name() {
    let b = Batch::new(true, false, "report.txt");
    let _held = b.files.each_ref().map(|src| fs::OpenOptions::new().read(true).share_mode(1 | 2).open(src).unwrap());
    let err = b.check(Transfer::Move, vec![Replace, Replace], [None, None]).unwrap_err();
    assert!(err.to_string().contains(&b.files[1].display().to_string()), "{err}");
}

#[test]
fn a_missing_decision_does_not_silently_drop_a_source() {
    let b = Batch::new(true, false, "report.txt");
    assert!(!b.check(Transfer::Move, vec![Replace], [None, None]).unwrap());
}

// Simulate an interrupted rename with the first file already delivered. Its
// source no longer exists, so resume must protect its destination from both a
// legacy duplicate Replace and a numbered job that fails and needs a retry.
#[test]
fn resume_protects_the_first_arrival_even_after_its_source_is_gone() {
    for second in ["report.txt", "report (2).txt"] {
        let b = Batch::new(false, false, "report.txt");
        let first = b.dest.join("report.txt");
        let other = b.dest.join(second);
        fs::rename(&b.files[0], &first).unwrap();
        let duplicate = other == first;
        let _held = (!duplicate).then(|| fs::OpenOptions::new().read(true).share_mode(1 | 2).open(&b.files[1]).unwrap());
        let journal = b.root.join("move.jrn");
        let [a, c] = b.files.each_ref().map(|p| p.to_str().unwrap());
        let mut w = rf_win::journal::Writer::create(&journal).unwrap();
        w.record(&["B", "m", "1", "0", b.dest.to_str().unwrap(), a, c]).unwrap();
        w.record(&["J", "r", "1", "65536", a, first.to_str().unwrap()]).unwrap();
        w.record(&["J", "r", if duplicate { "1" } else { "0" }, "65536", c, other.to_str().unwrap()]).unwrap();
        w.record(&["P"]).unwrap();
        w.record(&["F", "0"]).unwrap();
        w.sync().unwrap();
        drop(w);

        let mut expected = inventory(&b.root);
        if !duplicate {
            expected.remove(&journal); // a replayed job closes its journal on failure
        }
        let t = Arc::new(Tracker::new(Box::new(|_, _, _| {}), Arc::new(AtomicBool::new(false))));
        let err = with_no_shell(|| resume(&journal, t.clone())).unwrap_err();
        assert!(err.downcast_ref::<rf_win::engine_guard::PartlyDone>().is_none());
        assert_eq!(inventory(&b.root), expected);
        assert!(t.results.lock().unwrap().is_empty());
    }
}
