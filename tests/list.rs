//! Tests for `roz ls`, run against the built binary in temporary folders.

mod support;

use support::Sandbox;

#[test]
fn lists_every_entry_in_finders_order() {
    // [Step] Make entries whose names sort differently in Finder than as plain strings
    let sandbox = Sandbox::new();
    sandbox.file("file10.txt", &["work"]);
    sandbox.file("file2.txt", &[]);
    sandbox.folder("Archive", &["old", "Work"]);

    // [Step] List them, and expect Finder's order
    let result = sandbox.roz(&[]);
    assert_eq!(result.status, 0);
    assert_eq!(result.stderr, "");
    assert_eq!(result.lines(), ["Archive", "file2.txt", "file10.txt"]);
}

#[test]
fn filters_by_every_given_tag_ignoring_case() {
    // [Step] Make entries with overlapping tags
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &["Work", "urgent"]);
    sandbox.file("b.txt", &["work"]);
    sandbox.file("c.txt", &["urgent"]);

    // [Step] Expect one tag to match two entries, and two tags to match one, in any case
    assert_eq!(sandbox.roz(&["work"]).lines(), ["a.txt", "b.txt"]);
    assert_eq!(sandbox.roz(&["ls", "WORK", "Urgent"]).lines(), ["a.txt"]);
    assert!(sandbox.roz(&["nothing"]).lines().is_empty());
}

#[test]
fn skips_hidden_entries() {
    // [Step] Make a hidden and a visible tagged file, and expect only the visible one listed
    let sandbox = Sandbox::new();
    sandbox.file(".secret", &["work"]);
    sandbox.file("visible", &["work"]);
    assert_eq!(sandbox.roz(&["work"]).lines(), ["visible"]);
}

#[test]
fn empty_folder_prints_nothing() {
    // [Step] List an empty folder, and expect success with no output
    let result = Sandbox::new().roz(&[]);
    assert_eq!(result.status, 0);
    assert_eq!(result.stdout, "");
}

#[test]
fn usage_error_exits_with_2_and_prints_to_standard_error() {
    // [Step] Run with an unknown option, and expect exit code 2 and the message on standard error only
    let result = Sandbox::new().roz(&["--bogus"]);
    assert_eq!(result.status, 2);
    assert_eq!(result.stdout, "");
    assert_eq!(result.stderr, "roz: --bogus: unknown option\n");
}
