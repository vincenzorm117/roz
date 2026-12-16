//! Tests for `roz set`, run against the built binary in temporary folders.

mod support;

use support::Sandbox;

#[test]
fn adds_tags_keeping_the_ones_a_file_has_and_skipping_ones_it_has_in_any_case() {
    // [Step] Make a file that already has a tag
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &["Work"]);

    // [Step] Add a new tag and the old one in another case
    let result = sandbox.roz(&["set", "a.txt", "--", "work", "urgent"]);
    assert_eq!(result.status, 0);
    assert_eq!(result.stderr, "");

    // [Step] Expect the old tag kept as it was, and only the new one added
    assert_eq!(sandbox.tags("a.txt"), ["Work", "urgent"]);
}

#[test]
fn tags_several_files_folders_and_tags_starting_with_a_dash() {
    // [Step] Make a file and a folder
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &[]);
    sandbox.folder("dir", &[]);

    // [Step] Tag both
    assert_eq!(
        sandbox
            .roz(&["set", "a.txt", "dir", "--", "-odd", "x"])
            .status,
        0
    );

    // [Step] Expect both to have the tags, including the one starting with -
    assert_eq!(sandbox.tags("a.txt"), ["-odd", "x"]);
    assert_eq!(sandbox.tags("dir"), ["-odd", "x"]);
}

#[test]
fn tags_nothing_if_any_file_is_missing() {
    // [Step] Make one file but name two
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &[]);
    let result = sandbox.roz(&["set", "a.txt", "missing.txt", "--", "work"]);

    // [Step] Expect the missing one reported, exit code 1, and the existing one untouched
    assert_eq!(result.status, 1);
    assert_eq!(
        result.stderr,
        "roz: set: missing.txt: No such file or directory\n"
    );
    assert!(sandbox.tags("a.txt").is_empty());
}

#[test]
fn refuses_a_tag_with_a_newline() {
    // [Step] Try a tag with a newline, and expect exit code 2 and the file left untagged
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &[]);
    let result = sandbox.roz(&["set", "a.txt", "--", "bad\ntag"]);
    assert_eq!(result.status, 2);
    assert_eq!(
        result.stderr,
        "roz: set: tag can't contain a newline: \"bad\\ntag\"\n"
    );
    assert!(sandbox.tags("a.txt").is_empty());
}

#[test]
fn tags_a_symlinks_target() {
    // [Step] Make a file and a symlink to it
    let sandbox = Sandbox::new();
    sandbox.file("target.txt", &[]);
    sandbox.symlink("link", "target.txt");

    // [Step] Tag through the link, and expect the target to have the tag
    assert_eq!(sandbox.roz(&["set", "link", "--", "work"]).status, 0);
    assert_eq!(sandbox.tags("target.txt"), ["work"]);
}

#[test]
fn works_inside_a_directory_given_with_d() {
    // [Step] Tag a file through -d, and expect the file inside that folder tagged
    let sandbox = Sandbox::new();
    sandbox.file("docs/plan.md", &[]);
    assert_eq!(
        sandbox
            .roz(&["-d", "docs", "set", "plan.md", "--", "work"])
            .status,
        0
    );
    assert_eq!(sandbox.tags("docs/plan.md"), ["work"]);
}
