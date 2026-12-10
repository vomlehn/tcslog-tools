//! Checks what the tools say and how they exit when they cannot do what
//! was asked: each message names the tool and what to change, and the
//! exit status tells a script it failed.

use std::path::PathBuf;
use std::process::{Command, Output};

/// Runs a tool and collects what it printed and how it exited.
///
/// # Arguments
///
/// * `exe`  - Path to the built binary, from `CARGO_BIN_EXE_*`.
/// * `args` - The command line after the program's name.
///
/// # Returns
///
/// The tool's output and exit status.
///
/// # Panics
///
/// If the binary cannot be run.
fn run(exe: &str, args: &[&str]) -> Output {
    Command::new(exe)
        .args(args)
        .output()
        .unwrap_or_else(|e| panic!("cannot run {exe}: {e}"))
}

/// Makes an empty directory of its own for one test, under the target
/// directory cargo gives integration tests.
///
/// # Arguments
///
/// * `name` - The directory's name, unique to the test.
///
/// # Returns
///
/// The directory's path.
///
/// # Panics
///
/// If the directory cannot be made.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)
        .unwrap_or_else(|e| panic!("cannot make {}: {e}", dir.display()));
    dir
}

/// Checks that a run failed with exit status 1, printing nothing on
/// standard output and a message on standard error holding every one of
/// `wanted`.
///
/// # Arguments
///
/// * `out`    - The run's output.
/// * `wanted` - Text the message must hold.
///
/// # Panics
///
/// If the run did otherwise.
fn assert_fails_saying(out: &Output, wanted: &[&str]) {
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "standard error: {err}");
    assert!(out.stdout.is_empty(), "printed on standard output");
    for w in wanted {
        assert!(err.contains(w), "{err:?} does not say {w:?}");
    }
}

#[test]
fn a_missing_directory_is_named() {
    let out = run(
        env!("CARGO_BIN_EXE_tcslog-dump"),
        &["/no/such/directory", "tlm-", ".seg"],
    );
    assert_fails_saying(
        &out,
        &["tcslog-dump: /no/such/directory: not a directory"],
    );
}

#[test]
fn a_directory_without_the_files_says_what_names_were_sought() {
    let dir = scratch("no-files");
    let out = run(
        env!("CARGO_BIN_EXE_tcslog-dump"),
        &[dir.to_str().unwrap(), "tlm-", ".seg"],
    );
    assert_fails_saying(
        &out,
        &["no file is named tlm-XXXX-XXXX-XXXX-XXXX.seg", "prefix"],
    );
}

#[test]
fn files_that_are_not_segment_files_are_not_an_empty_log() {
    // Named as segment files are, but holding something else: the
    // reader skips each, and a dump that said nothing and exited 0
    // would pass for a log with no records in it.
    let dir = scratch("not-segments");
    std::fs::write(dir.join("tlm-0000-0000-0000-0001.seg"), "junk\n").unwrap();
    let out = run(
        env!("CARGO_BIN_EXE_tcslog-dump"),
        &[dir.to_str().unwrap(), "tlm-", ".seg"],
    );
    assert_fails_saying(&out, &["is a tcslog segment file"]);
}

#[test]
fn a_usage_error_names_the_tool_that_was_run() {
    // Clap takes the package's name, tcslog-tools, unless told the
    // tool's, and a usage line naming a program that does not exist
    // tells the user nothing.
    for (exe, name, args) in [
        (env!("CARGO_BIN_EXE_tcslog-dump"), "tcslog-dump", &["a"][..]),
        (
            env!("CARGO_BIN_EXE_tcslog-dumphdr"),
            "tcslog-dumphdr",
            &["a", "b"][..],
        ),
    ] {
        let out = run(exe, args);
        let err = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{name}: {err}");
        assert!(err.contains(&format!("Usage: {name} ")), "{err}");
        assert!(!err.contains("tcslog-tools"), "{err}");
    }
}

#[test]
fn help_and_version_are_answers_not_errors() {
    for (exe, name) in [
        (env!("CARGO_BIN_EXE_tcslog-dump"), "tcslog-dump"),
        (env!("CARGO_BIN_EXE_tcslog-dumphdr"), "tcslog-dumphdr"),
    ] {
        for flag in ["--help", "--version"] {
            let out = run(exe, &[flag]);
            assert_eq!(out.status.code(), Some(0), "{name} {flag}");
            assert!(out.stderr.is_empty(), "{name} {flag}");
            assert!(!out.stdout.is_empty(), "{name} {flag}");
        }
        let version = String::from_utf8_lossy(&run(exe, &["--version"]).stdout)
            .to_string();
        assert!(version.starts_with(&format!("{name} ")), "{version}");
    }
}
