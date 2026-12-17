//! Tests for `roz rm`, run against the built binary in temporary folders.

mod support;

use support::Sandbox;

#[test]
fn removes_the_given_tags_in_any_case_keeping_the_rest() {
    // [Step] Make a file with three tags
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &["Work", "urgent", "home"]);

    // [Step] Remove two, one in another case and one the file doesn't have
    let result = sandbox.roz(&["rm", "a.txt", "--", "work", "missing", "HOME"]);
    assert_eq!(result.status, 0);
    assert_eq!(result.stderr, "");

    // [Step] Expect only the third left
    assert_eq!(sandbox.tags("a.txt"), ["urgent"]);
}

#[test]
fn removes_from_several_files() {
    // [Step] Remove a tag from two files, and expect it gone from both and other tags kept
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &["work"]);
    sandbox.file("b.txt", &["work", "home"]);
    assert_eq!(
        sandbox.roz(&["rm", "a.txt", "b.txt", "--", "work"]).status,
        0
    );
    assert!(sandbox.tags("a.txt").is_empty());
    assert_eq!(sandbox.tags("b.txt"), ["home"]);
}

#[test]
fn changes_nothing_if_any_file_is_missing() {
    // [Step] Name a missing file, and expect it reported, exit code 1, and the other file unchanged
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &["work"]);
    let result = sandbox.roz(&["rm", "a.txt", "gone.txt", "--", "work"]);
    assert_eq!(result.status, 1);
    assert_eq!(
        result.stderr,
        "roz: rm: gone.txt: No such file or directory\n"
    );
    assert_eq!(sandbox.tags("a.txt"), ["work"]);
}
