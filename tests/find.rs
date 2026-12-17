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

#[test]
fn t_shows_each_matchs_tags_after_its_path() {
    // [Step] Search with tags shown, and expect untagged entries as just their path
    let sandbox = make_tree();
    assert_eq!(
        sandbox.roz(&["find", "-t"]).lines(),
        [
            "a  work",
            "b.txt  work, urgent",
            "c",
            "a/deep",
            "a/y.txt",
            "c/z.txt  Work",
            "a/deep/x.txt  work",
        ]
    );
    assert_eq!(
        sandbox.roz(&["find", "-t", "WORK", "urgent"]).lines(),
        ["b.txt  work, urgent"]
    );
    assert_eq!(
        sandbox.roz(&["find", "-d", "-t", "work"]).lines(),
        [
            "a  work",
            "a/deep/x.txt  work",
            "b.txt  work, urgent",
            "c/z.txt  Work"
        ]
    );
}

#[test]
fn hides_the_tags_by_default_and_with_capital_t_and_the_last_tags_flag_wins() {
    // [Step] Expect just the paths by default, with -T or --no-tags, and when -T comes last, mixed with an order flag
    let sandbox = make_tree();
    for flags in [&[][..], &["-T"], &["--no-tags"], &["-t", "-d", "-T"]] {
        let expected = if flags.contains(&"-d") {
            ["a", "a/deep/x.txt", "b.txt", "c/z.txt"]
        } else {
            ["a", "b.txt", "c/z.txt", "a/deep/x.txt"]
        };
        let words = [&["find"][..], flags, &["work"]].concat();
        assert_eq!(sandbox.roz(&words).lines(), expected, "flags: {flags:?}");
    }

    // [Step] Expect the tags with --tags, and when -t comes last
    for flags in [&["--tags"][..], &["-T", "-b", "-t"]] {
        let words = [&["find"][..], flags, &["urgent"]].concat();
        assert_eq!(
            sandbox.roz(&words).lines(),
            ["b.txt  work, urgent"],
            "flags: {flags:?}"
        );
    }

    // [Step] Expect a tags flag after a tag to be a usage error
    let misplaced = sandbox.roz(&["find", "work", "--no-tags"]);
    assert_eq!(misplaced.status, 2);
    assert_eq!(
        misplaced.stderr,
        "roz: find: --no-tags must come before the tags (try 'roz find --no-tags <tag>')\n"
    );
}

#[test]
fn all_includes_hidden_entries_and_searches_hidden_folders() {
    // [Step] Search the tree, which has a tagged file in a hidden folder, with each spelling of -a
    let sandbox = make_tree();
    for flag in ["-a", "--all"] {
        assert_eq!(
            sandbox.roz(&["find", flag, "-t", "work"]).lines(),
            [
                "a  work",
                "b.txt  work, urgent",
                ".hidden/h.txt  work",
                "c/z.txt  Work",
                "a/deep/x.txt  work",
            ],
            "flag: {flag}"
        );
    }

    // [Step] Expect -a with depth-first to list the hidden folder and its contents first
    assert_eq!(
        sandbox.roz(&["find", "-a", "-d"]).lines()[..2],
        [".hidden", ".hidden/h.txt"]
    );
}

#[test]
fn slash_marks_folders_at_every_depth_but_not_files() {
    // [Step] Search the tree with each spelling of -p, and expect slashes on the folders only
    let sandbox = make_tree();
    for flag in ["-p", "--slash"] {
        assert_eq!(
            sandbox.roz(&["find", flag]).lines(),
            [
                "a/",
                "b.txt",
                "c/",
                "a/deep/",
                "a/y.txt",
                "c/z.txt",
                "a/deep/x.txt"
            ],
            "flag: {flag}"
        );
    }

    // [Step] Expect the slash to come before the tags
    assert_eq!(
        sandbox.roz(&["find", "-p", "-t", "work"]).lines()[0],
        "a/  work"
    );
}

#[test]
fn size_prints_every_match_sorted_by_size_across_levels_with_ties_in_the_walks_order() {
    // [Step] Make tagged files of different sizes at several depths, two of the same size, and a tagged folder
    let sandbox = Sandbox::new();
    sandbox.folder("a/deep", &["work"]);
    for (path, bytes) in [
        ("top.txt", 10),
        ("a/big.txt", 1000),
        ("a/deep/mid.txt", 100),
        ("same.txt", 100),
    ] {
        sandbox.file_with_size(path, bytes, &["work"]);
    }

    // [Step] Expect -S and --size to list largest first, the folder last, and equal sizes in breadth-first order
    for flag in ["-S", "--size"] {
        assert_eq!(
            sandbox.roz(&["find", flag, "work"]).lines(),
            [
                "a/big.txt",
                "same.txt",
                "a/deep/mid.txt",
                "top.txt",
                "a/deep"
            ],
            "flag: {flag}"
        );
    }

    // [Step] Expect ties to follow the depth-first order with -d, and -t to still show the tags
    assert_eq!(
        sandbox.roz(&["find", "-S", "-d", "work"]).lines()[..3],
        ["a/big.txt", "a/deep/mid.txt", "same.txt"]
    );
    assert_eq!(
        sandbox.roz(&["find", "-S", "-t", "work"]).lines()[0],
        "a/big.txt  work"
    );
}

#[test]
fn warns_when_a_tag_is_also_a_folder_here_but_still_searches() {
    // [Step] Make a folder named like the tag, and expect a warning on standard error and the search still run
    let sandbox = Sandbox::new();
    sandbox.folder("src", &[]);
    sandbox.file("src/a.txt", &["src"]);
    let result = sandbox.roz(&["find", "-t", "src"]);
    assert_eq!(result.status, 0);
    assert_eq!(
        result.stderr,
        "roz: find: 'src' is a directory here; to search in it, use 'roz -d src find …'\n"
    );
    assert_eq!(result.lines(), ["src/a.txt  src"]);
}

#[test]
fn reports_a_folder_it_cant_read_keeps_going_and_exits_with_1() {
    use std::fs::{Permissions, set_permissions};
    use std::os::unix::fs::PermissionsExt;

    // [Step] Make a locked folder next to a tagged file (the sandbox unlocks it again when it's deleted)
    let sandbox = Sandbox::new();
    sandbox.file("locked/x.txt", &["work"]);
    sandbox.file("open.txt", &["work"]);
    set_permissions(sandbox.at("locked"), Permissions::from_mode(0o000)).unwrap();

    // [Step] Expect the readable match printed and the locked folder reported
    let result = sandbox.roz(&["find", "work"]);
    assert_eq!(result.status, 1);
    assert_eq!(result.lines(), ["open.txt"]);
    assert_eq!(result.stderr, "roz: find: locked: Permission denied\n");
}

#[test]
fn stops_quietly_when_the_reader_closes_the_pipe() {
    use std::io::Read;
    use std::process::{Command, Stdio};

    // [Step] Make more matches than a pipe holds, so roz is still writing when the reader goes away
    let sandbox = Sandbox::new();
    for index in 0..5000 {
        sandbox.file(&format!("match-{index}.txt"), &["work"]);
    }

    // [Step] Start roz with its output in a pipe
    let mut child = Command::new(env!("CARGO_BIN_EXE_roz"))
        .args(["find", "work"])
        .current_dir(&sandbox.path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    // [Step] Read a little, then close the reading end, as `head` does
    let mut stdout = child.stdout.take().unwrap();
    let mut start = [0u8; 16];
    stdout.read_exact(&mut start).unwrap();
    drop(stdout);
    let mut stderr = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    let status = child.wait().unwrap();

    // [Step] Expect roz to have exited 0 without printing an error
    assert_eq!(status.code(), Some(0));
    assert_eq!(stderr, "");
}
