//! Tests for `roz clear`, run against the built binary in temporary folders.

mod support;

use support::Sandbox;

#[test]
fn removes_every_tag_including_from_a_file_named_like_an_option() {
    // [Step] Make two tagged files, one starting with -
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &["work", "home"]);
    sandbox.file("-b.txt", &["work"]);

    // [Step] Clear both, and expect no tags left
    let result = sandbox.roz(&["clear", "a.txt", "-b.txt"]);
    assert_eq!(result.status, 0);
    assert!(sandbox.tags("a.txt").is_empty());
    assert!(sandbox.tags("-b.txt").is_empty());
}

#[test]
fn clears_nothing_if_any_file_is_missing() {
    // [Step] Name a missing file, and expect it reported, exit code 1, and the other file unchanged
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &["work"]);
    let result = sandbox.roz(&["clear", "a.txt", "gone.txt"]);
    assert_eq!(result.status, 1);
    assert_eq!(
        result.stderr,
        "roz: clear: gone.txt: No such file or directory\n"
    );
    assert_eq!(sandbox.tags("a.txt"), ["work"]);
}
