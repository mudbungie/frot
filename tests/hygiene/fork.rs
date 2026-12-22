//! frot's rustls fork says what it sits on, and falling behind is noticed
//! (`bl-c060`, identity.md §16.6).
//!
//! frot ships `frot-rustls`, a fork of rustls. A security advisory names
//! `rustls`, which no longer matches anything in `Cargo.lock`, and a fork only
//! gets upstream's fix when someone rebases it. `scripts/fork-fresh.sh` is the
//! tripwire: it asks crates.io and OSV, so it runs on a clock in
//! `.github/workflows/fork-fresh.yml` and by hand as `make fork-fresh` — not
//! in `make check`, whose builder has no network.
//!
//! What can be held offline is held here: the fork in `Cargo.lock` states its
//! upstream base in the form the check reads, the check's judgement is right
//! on saved replies — fresh, behind inside the grace period, behind past it,
//! named by an advisory, and a reply it cannot read (which must never pass) —
//! and the clock that runs it is still wired.

use super::{read, repo};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const CHECK: &str = "scripts/fork-fresh.sh";

/// Three releases of the line as the crates.io sparse index lists them, plus
/// what the check must not count: a yanked release, a pre-release and another
/// line.
const INDEX: &str = r#"{"name":"rustls","vers":"0.23.47","deps":[],"yanked":false,"pubtime":"2026-12-02T12:01:12Z"}
{"name":"rustls","vers":"0.23.48","deps":[],"yanked":false,"pubtime":"2026-12-03T18:59:39Z"}
{"name":"rustls","vers":"0.23.49","deps":[],"yanked":false,"pubtime":"2026-12-11T17:41:47Z"}
{"name":"rustls","vers":"0.23.50","deps":[],"yanked":true,"pubtime":"2026-12-12T00:00:00Z"}
{"name":"rustls","vers":"0.23.51-rc.1","deps":[],"yanked":false,"pubtime":"2026-12-12T00:00:00Z"}
{"name":"rustls","vers":"0.24.0","deps":[],"yanked":false,"pubtime":"2026-12-12T00:00:00Z"}
"#;
const NO_ADVISORY: &str = "{}\n";
const ADVISORY: &str = r#"{"vulns":[{"id":"RUSTSEC-2099-0001","summary":"x"}]}"#;

/// `content` as a file named `name` in this test binary's scratch directory.
fn saved(name: &str, content: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("fork-fresh-{name}"));
    fs::write(&path, content).unwrap();
    path
}

/// Judge saved replies as of `today`, for a lockfile holding the fork at
/// `fork_version`.
fn judge(case: &str, fork_version: &str, osv: &str, today: &str) -> Output {
    let lock = format!("[[package]]\nname = \"frot-rustls\"\nversion = \"{fork_version}\"\n");
    Command::new(repo(CHECK))
        .arg("judge")
        .arg(saved(&format!("{case}-index"), INDEX))
        .arg(saved(&format!("{case}-osv"), osv))
        .arg(today)
        .env("FORK_FRESH_LOCK", saved(&format!("{case}-lock"), &lock))
        .output()
        .unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn the_locked_fork_states_the_rustls_it_sits_on() {
    let output = Command::new(repo(CHECK))
        .arg("base")
        .current_dir(repo(""))
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let base = String::from_utf8(output.stdout).unwrap();
    let patch = base.trim().strip_prefix("0.23.").expect(&base);
    assert!(patch.parse::<u32>().is_ok(), "{base}");
    // The fork is the only rustls frot locks: a stock `rustls` beside it would
    // be audited by name while the one on the wire is not.
    assert!(!read("Cargo.lock").contains("\nname = \"rustls\"\n"));
}

#[test]
fn a_lockfile_without_a_readable_fork_version_fails() {
    for version in ["0.23.49", "1.0.0", ""] {
        let output = judge("unreadable", version, NO_ADVISORY, "2026-12-21");
        assert_eq!(output.status.code(), Some(1), "{version}");
        assert!(stderr(&output).contains("0.23.NNSS"), "{}", stderr(&output));
    }
}

#[test]
fn a_fork_on_the_newest_release_passes() {
    // 0.23.50 is yanked, 0.23.51-rc.1 a pre-release, 0.24.0 another line.
    let output = judge("newest", "0.23.4902", NO_ADVISORY, "2027-06-01");
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let said = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        said.contains("sits on rustls 0.23.49, the newest"),
        "{said}"
    );
}

#[test]
fn a_fork_behind_passes_for_fourteen_days_and_fails_on_the_fifteenth() {
    // On 0.23.47; 0.23.48 came out 2026-12-03.
    let inside = judge("inside", "0.23.4700", NO_ADVISORY, "2026-12-17");
    assert_eq!(inside.status.code(), Some(0), "{}", stderr(&inside));
    let past = judge("past", "0.23.4700", NO_ADVISORY, "2026-12-18");
    assert_eq!(past.status.code(), Some(1));
    let said = stderr(&past);
    assert!(
        said.contains("rustls 0.23.48 came out 2026-12-03, 15 days ago"),
        "{said}"
    );
    assert!(said.contains("newest: 0.23.49"), "{said}");
    // The day count crosses a month and a year end correctly.
    let new_year = judge("year", "0.23.4800", NO_ADVISORY, "2027-01-01");
    assert!(stderr(&new_year).contains("came out 2026-12-11, 21 days ago"));
}

#[test]
fn an_advisory_naming_the_base_fails_at_once() {
    // Current, and still refused: the advisory is about the base itself.
    let output = judge("advisory", "0.23.4900", ADVISORY, "2026-12-11");
    assert_eq!(output.status.code(), Some(1));
    let said = stderr(&output);
    assert!(
        said.contains("rustls 0.23.49") && said.contains("RUSTSEC-2099-0001"),
        "{said}"
    );
}

#[test]
fn a_reply_it_cannot_read_is_no_verdict_never_a_pass() {
    // An error page where OSV's answer should be.
    let osv = judge("junk-osv", "0.23.4900", "<html>busy</html>", "2026-12-21");
    assert_eq!(osv.status.code(), Some(75), "{}", stderr(&osv));
    // An index that does not list the base at all (0.23.99 was never published).
    let index = judge("junk-index", "0.23.9900", NO_ADVISORY, "2026-12-21");
    assert_eq!(index.status.code(), Some(75), "{}", stderr(&index));
}

#[test]
fn the_check_runs_on_a_clock_and_stays_out_of_the_offline_gate() {
    let workflow = read(".github/workflows/fork-fresh.yml");
    assert!(workflow.contains("schedule:") && workflow.contains("run: make fork-fresh"));
    let makefile = read("Makefile");
    assert!(makefile.contains("\nfork-fresh:\n\tscripts/fork-fresh.sh\n"));
    let gate = makefile.lines().find(|l| l.starts_with("check:")).unwrap();
    assert!(
        !gate.contains("fork-fresh"),
        "the builder has no network: {gate}"
    );
}
