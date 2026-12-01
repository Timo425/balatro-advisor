//! What a check runs on (CLAUDE.md step 4). `start` refuses a test program built from other
//! code than the tree holds now (one run straight from `target/*/deps/` after an edit checks the
//! old code; `cargo test` rebuilds it first) and logs the run, so `tools/checks.py` can tell
//! which runs were on the code you're committing, which on older code or another base, and
//! which never finished. `build.rs` stamps the library's inputs into every program built from
//! the crate (`BAV_SOURCE`, `source_hash.rs`). Uses only the standard library and
//! `option_env!`, so a test that includes it still builds when copied, with `source_hash.rs`,
//! into a worktree of a base without `build.rs` (no stamp there to check against: logged, not
//! checked).
#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};

#[path = "source_hash.rs"]
mod hash;
pub use hash::{INPUTS, source_hash};

/// The log every check run appends to, in the temp folder: per machine, read by `tools/checks.py`
pub const LOG: &str = "balatro-advisor-checks.tsv";

/// This test program's own source files, by cargo's dep-info beside it (`<name>-<hash>.d`): as
/// listed (from the workspace root) and resolved; none without dep-info
fn test_sources() -> Vec<(String, PathBuf)> {
    let Ok(exe) = std::env::current_exe() else { return vec![] };
    let Ok(deps) = std::fs::read_to_string(exe.with_extension("d")) else { return vec![] };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // each dependency also stands alone as `path:`, after the targets' `target: deps` lines
    deps.lines().filter(|l| !l.starts_with('#') && !l.contains(": ")).filter_map(|l| l.strip_suffix(':')).map(|l| l.replace("\\ ", " ")).map(|dep| (dep.clone(), root.join(dep))).collect()
}

/// A source file of this test program changed after it was built: the first one
fn newer_test_source() -> Option<String> {
    let built = std::fs::metadata(std::env::current_exe().ok()?).ok()?.modified().ok()?;
    test_sources().into_iter().find(|(_, p)| std::fs::metadata(p).and_then(|m| m.modified()).is_ok_and(|t| t > built)).map(|(dep, _)| dep)
}

/// A check's run, logged as ended (done, or failed on a panic) when dropped; a run killed
/// before has no end in the log
pub struct Run {
    id: String,
}

impl Run {
    /// Logs how long one of the run's items (a fixture, a state) took, so `tools/checks.py
    /// --times` can name the items that grew between two runs of a check
    pub fn item(&self, name: &str, took: std::time::Duration) {
        log(&format!("{}\titem\t{}\t{name}\t{:.1}\n", now(), self.id, took.as_secs_f64()));
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        let how = if std::thread::panicking() { "failed" } else { "done" };
        log(&format!("{}\tend\t{}\t{how}\n", now(), self.id));
    }
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn log(line: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join(LOG)) {
        let _ = f.write_all(line.as_bytes());
    }
}

/// Starts the check `check`, writing to `out` if it does: panics if this program is older than
/// the code (the library's inputs hash otherwise than when it was built, or one of this test's
/// own source files changed since), then logs the run (`LOG`): when, the check, its output, the
/// code (its hash, the crate's folder, the commit and whether the library's inputs differ from
/// it), every `BAV_*` setting and the test's own sources (as its dep-info lists them, so
/// `tools/checks.py` can tell one changed after the run). What a check reads as it runs (the
/// fixtures, the saved history) isn't stamped. Keep the returned `Run` until the check ends.
#[must_use = "the run is logged as ended when this is dropped"]
pub fn start(check: &str, out: Option<&Path>) -> Run {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let hash = source_hash(crate_dir);
    let rebuild = "run it through `cargo test`, which rebuilds it";
    if let Some(built) = option_env!("BAV_SOURCE") {
        assert!(built == hash, "{check}: this test program was built from other code than the tree holds now (crates/core/src or data/game.json changed since: built from {built}, now {hash}); {rebuild}");
    }
    if let Some(file) = newer_test_source() {
        panic!("{check}: {file} changed after this test program was built; {rebuild}");
    }
    let git = |args: &[&str]| {
        let o = std::process::Command::new("git").arg("-C").arg(crate_dir).args(args).output().ok().filter(|o| o.status.success())?;
        Some(String::from_utf8_lossy(&o.stdout).trim().to_string())
    };
    let commit = git(&["rev-parse", "--short=10", "HEAD"]).unwrap_or_else(|| "?".into());
    let state = match git(&["status", "--porcelain", "--", INPUTS[0], INPUTS[1]]) {
        Some(s) if s.is_empty() => "clean",
        Some(_) => "changed",
        None => "?",
    };
    let mut settings: Vec<String> = std::env::vars().filter(|(k, _)| k.starts_with("BAV_")).map(|(k, v)| format!("{k}={v}")).collect();
    settings.sort();
    let when = now();
    let id = format!("{}-{when}-{check}", std::process::id());
    let out = out.map(|o| std::path::absolute(o).unwrap_or_else(|_| o.to_path_buf()).display().to_string()).unwrap_or_default();
    let sources: Vec<String> = test_sources().into_iter().map(|(dep, _)| dep).collect();
    log(&format!("{when}\tstart\t{id}\t{check}\t{out}\t{hash}\t{}\t{commit}\t{state}\t{}\t{}\n", crate_dir.display(), settings.join(" "), sources.join(";")));
    eprintln!("{check}: on source {hash} ({commit}{}){}", if state == "changed" { " with changes" } else { "" }, if out.is_empty() { String::new() } else { format!(" -> {out}") });
    Run { id }
}

/// Moves a single-file output an earlier run left in `dir` aside (`<stem>.previous.<ext>`), so
/// a run that dies midway leaves no file that passes for its own
pub fn set_aside(dir: &Path, file: &str) {
    let p = dir.join(file);
    if p.exists() {
        let to = match file.rsplit_once('.') {
            Some((stem, ext)) => format!("{stem}.previous.{ext}"),
            None => format!("{file}.previous"),
        };
        let _ = std::fs::rename(&p, dir.join(to));
    }
}

/// A long check's progress kept as it goes, so the same command run again after the run died
/// (a cloud VM replaced midway, a laptop asleep, a kill) carries on where it stopped: each
/// item's output is appended to `<out>/<check>.partial.tsv` as it's made, and the file goes when
/// the check finishes. A run takes an earlier run's items only when that run was this same
/// test program (the library's inputs and the program's build) with the same `BAV_*` settings;
/// otherwise it starts over. Logged as `resumed`, so `tools/checks.py --times` leaves the run's
/// shorter time out.
pub struct Partial {
    path: PathBuf,
    done: std::collections::HashMap<String, Vec<String>>,
    file: std::fs::File,
}

/// What a partial file must match to be carried on: the code, the program and the settings
fn partial_key() -> String {
    let built = std::env::current_exe().ok().and_then(|e| std::fs::metadata(e).ok()).and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
    let mut settings: Vec<String> = std::env::vars().filter(|(k, _)| k.starts_with("BAV_")).map(|(k, v)| format!("{k}={v}")).collect();
    settings.sort();
    format!("# {} {built} {}", source_hash(Path::new(env!("CARGO_MANIFEST_DIR"))), settings.join(" "))
}

fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n")
}

fn unescape(s: &str) -> String {
    let (mut out, mut it) = (String::new(), s.chars());
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some(o) => out.push(o),
            None => {}
        }
    }
    out
}

impl Partial {
    /// Opens `check`'s partial file in `out`, carrying on an earlier run's items when it matches
    /// (see `Partial`); `run` is this run, logged as resumed when it does
    pub fn open(out: &Path, check: &str, run: &Run) -> Partial {
        let path = out.join(format!("{check}.partial.tsv"));
        let key = partial_key();
        let mut done: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
        if let Ok(text) = std::fs::read_to_string(&path) {
            let mut lines = text.lines();
            if lines.next() == Some(key.as_str()) {
                // a line cut short by the kill has no newline: it's left out and done again
                let whole = if text.ends_with('\n') { text.lines().count() } else { text.lines().count() - 1 };
                for line in text.lines().take(whole).skip(1) {
                    let mut f = line.split('\t');
                    if let Some(item) = f.next() {
                        done.insert(unescape(item), f.map(unescape).collect());
                    }
                }
            }
        }
        let carried = !done.is_empty();
        if carried {
            eprintln!("{check}: carrying on an earlier run's {} items ({})", done.len(), path.display());
            log(&format!("{}\tresumed\t{}\t{}\n", now(), run.id, done.len()));
        }
        // rewritten whole: the key, then the items kept (a cut-short last line dropped)
        let mut body = format!("{key}\n");
        for (item, outs) in &done {
            body += &std::iter::once(escape(item)).chain(outs.iter().map(|o: &String| escape(o))).collect::<Vec<_>>().join("\t");
            body.push('\n');
        }
        std::fs::write(&path, body).unwrap();
        let file = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
        Partial { path, done, file }
    }

    /// An earlier run's outputs for `item`, in the order `put` was given them
    pub fn get(&self, item: &str) -> Option<&[String]> {
        self.done.get(item).map(Vec::as_slice)
    }

    /// Keeps `item`'s outputs, on disk at once
    pub fn put(&mut self, item: &str, outs: &[&str]) {
        let line = std::iter::once(escape(item)).chain(outs.iter().map(|o| escape(o))).collect::<Vec<_>>().join("\t");
        self.file.write_all(format!("{line}\n").as_bytes()).unwrap();
        self.file.sync_data().unwrap();
        self.done.insert(item.to_string(), outs.iter().map(|o| o.to_string()).collect());
    }

    /// The check finished: its outputs are written, so the partial file goes
    pub fn finish(self) {
        let _ = std::fs::remove_file(&self.path);
    }
}
