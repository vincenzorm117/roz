//! Tests for `roz find`, run against the built binary in temporary folders.

mod support;

use support::Sandbox;

/// A tree with tagged entries at several depths:
///
/// ```text
/// a/            work
/// a/deep/x.txt  work
/// a/y.txt
/// b.txt         work, urgent
/// c/z.txt       Work
/// .hidden/h.txt work
/// ```
fn make_tree() -> Sandbox {
    // [Step] Build the tree described above
    let sandbox = Sandbox::new();
    sandbox.folder("a", &["work"]);
    sandbox.file("a/deep/x.txt", &["work"]);
    sandbox.file("a/y.txt", &[]);
    sandbox.file("b.txt", &["work", "urgent"]);
    sandbox.file("c/z.txt", &["Work"]);
    sandbox.file(".hidden/h.txt", &["work"]);
    sandbox
}

#[test]
fn depth_first_lists_a_folders_contents_right_after_it() {
    // [Step] Search the tree with each depth flag
    let sandbox = make_tree();
    for flag in ["-d", "--depth"] {
        let result = sandbox.roz(&["find", flag, "work"]);
        assert_eq!(result.status, 0);
        assert_eq!(result.stderr, "");
        assert_eq!(
            result.lines(),
            ["a", "a/deep/x.txt", "b.txt", "c/z.txt"],
            "flag: {flag}"
        );
    }
}

#[test]
fn breadth_first_lists_shallower_matches_first_by_default_and_with_b() {
    // [Step] Search the tree with the default order and with each breadth flag, and expect each level before the next
    let sandbox = make_tree();
    for flags in [&[][..], &["-b"], &["--breadth"]] {
        let words = [&["find"][..], flags, &["work"]].concat();
        let result = sandbox.roz(&words);
        assert_eq!(result.status, 0);
        assert_eq!(result.stderr, "");
        assert_eq!(
            result.lines(),
            ["a", "b.txt", "c/z.txt", "a/deep/x.txt"],
            "flags: {flags:?}"
        );
    }
}

#[test]
fn needs_every_tag_to_match() {
    // [Step] Expect two tags to match only the entry with both, and an unused tag to match nothing
    let sandbox = make_tree();
    assert_eq!(sandbox.roz(&["find", "WORK", "urgent"]).lines(), ["b.txt"]);
    assert!(sandbox.roz(&["find", "nothing"]).lines().is_empty());
}

#[test]
fn lists_every_entry_tagged_or_not_when_no_tags_are_given() {
    // [Step] Expect every non-hidden entry in breadth-first order
    assert_eq!(
        make_tree().roz(&["find"]).lines(),
        [
            "a",
            "b.txt",
            "c",
            "a/deep",
            "a/y.txt",
            "c/z.txt",
            "a/deep/x.txt"
        ]
    );
}

#[test]
fn searches_from_a_directory_given_with_d_with_paths_relative_to_it() {
    // [Step] Search inside `a` with -d, and expect paths relative to it
    assert_eq!(
        make_tree().roz(&["-d", "a", "find", "work"]).lines(),
        ["deep/x.txt"]
    );
}

#[test]
fn doesnt_follow_symlinked_folders_or_enter_packages() {
    // [Step] Make a tagged file in a folder, a symlink to that folder, and a tagged file inside a package
    let sandbox = Sandbox::new();
    sandbox.file("real/x.txt", &["work"]);
    sandbox.symlink("link", "real");
    sandbox.file("Thing.app/inside.txt", &["work"]);

    // [Step] Expect only the real file, once
    assert_eq!(sandbox.roz(&["find", "work"]).lines(), ["real/x.txt"]);
}
