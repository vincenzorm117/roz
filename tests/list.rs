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

#[test]
fn lists_every_entry_with_its_tags_lined_up_with_t() {
    // [Step] Make entries whose names sort differently in Finder than as plain strings
    let sandbox = Sandbox::new();
    sandbox.file("file10.txt", &["work"]);
    sandbox.file("file2.txt", &[]);
    sandbox.folder("Archive", &["old", "Work"]);

    // [Step] List them with their tags, and expect Finder's order and aligned tags
    let result = sandbox.roz(&["-t"]);
    assert_eq!(result.status, 0);
    assert_eq!(result.stderr, "");
    assert_eq!(
        result.lines(),
        ["Archive     old, Work", "file2.txt", "file10.txt  work"]
    );
}

#[test]
fn filters_with_tags_shown() {
    // [Step] Make entries with overlapping tags
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &["Work", "urgent"]);
    sandbox.file("b.txt", &["work"]);

    // [Step] Expect the matches with their tags
    assert_eq!(
        sandbox.roz(&["-t", "work"]).lines(),
        ["a.txt  Work, urgent", "b.txt  work"]
    );
    assert_eq!(
        sandbox.roz(&["ls", "-t", "WORK", "Urgent"]).lines(),
        ["a.txt  Work, urgent"]
    );
}

#[test]
fn hides_the_tags_by_default_and_with_capital_t_and_the_last_flag_wins() {
    // [Step] Make a tagged and an untagged entry
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &["work", "urgent"]);
    sandbox.file("b.txt", &[]);

    // [Step] Expect just the names by default, with -T or --no-tags, and when -T comes last
    for flags in [&[][..], &["-T"], &["--no-tags"], &["-t", "-T"]] {
        assert_eq!(
            sandbox.roz(flags).lines(),
            ["a.txt", "b.txt"],
            "flags: {flags:?}"
        );
        let with_ls = [&["ls"][..], flags].concat();
        assert_eq!(
            sandbox.roz(&with_ls).lines(),
            ["a.txt", "b.txt"],
            "flags: {flags:?}"
        );
    }

    // [Step] Expect the tags with -t or --tags, and when -t comes last
    for flags in [&["-t"][..], &["--tags"], &["-T", "-t"]] {
        let with_ls = [&["ls"][..], flags].concat();
        assert_eq!(
            sandbox.roz(&with_ls).lines(),
            ["a.txt  work, urgent", "b.txt"],
            "flags: {flags:?}"
        );
    }

    // [Step] Expect a tags flag after a tag to be a usage error
    let misplaced = sandbox.roz(&["work", "-t"]);
    assert_eq!(misplaced.status, 2);
    assert_eq!(
        misplaced.stderr,
        "roz: ls: -t must come before the tags (try 'roz ls -t <tag>')\n"
    );
}

#[test]
fn all_includes_hidden_entries() {
    // [Step] Make a hidden and a visible file
    let sandbox = Sandbox::new();
    sandbox.file(".secret", &["work"]);
    sandbox.file("visible", &["work"]);

    // [Step] Expect -a and --all to list both, and a tag filter to still apply
    for flag in ["-a", "--all"] {
        assert_eq!(
            sandbox.roz(&[flag]).lines(),
            [".secret", "visible"],
            "flag: {flag}"
        );
    }
    assert_eq!(
        sandbox.roz(&["ls", "-a", "-t", "work"]).lines(),
        [".secret  work", "visible  work"]
    );
    assert!(sandbox.roz(&["-a", "nothing"]).lines().is_empty());
}

#[test]
fn slash_marks_folders_and_packages_but_not_files_or_symlinks() {
    // [Step] Make a file, a folder, a package and a symlink to the folder
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &["work"]);
    sandbox.folder("Docs", &["work", "old"]);
    sandbox.folder("Thing.app", &[]);
    sandbox.symlink("link", "Docs");

    // [Step] Expect -p and --slash to mark the folder and package only
    for flag in ["-p", "--slash"] {
        assert_eq!(
            sandbox.roz(&[flag]).lines(),
            ["a.txt", "Docs/", "link", "Thing.app/"],
            "flag: {flag}"
        );
    }

    // [Step] Expect the tags column to line up with the slash counted in the name (the link has its target's tags)
    assert_eq!(
        sandbox.roz(&["-p", "-t", "work"]).lines(),
        ["a.txt  work", "Docs/  work, old", "link   work, old"]
    );
}

#[test]
fn reverse_reverses_finders_order_after_filtering() {
    // [Step] Make entries whose Finder order differs from plain string order
    let sandbox = Sandbox::new();
    sandbox.file("file10.txt", &["work"]);
    sandbox.file("file2.txt", &["work"]);
    sandbox.file("file1.txt", &[]);

    // [Step] Expect -r and --reverse to list them last to first, and a filter to apply first
    for flag in ["-r", "--reverse"] {
        assert_eq!(
            sandbox.roz(&[flag]).lines(),
            ["file10.txt", "file2.txt", "file1.txt"],
            "flag: {flag}"
        );
    }
    assert_eq!(
        sandbox.roz(&["ls", "-r", "-t", "work"]).lines(),
        ["file10.txt  work", "file2.txt   work"]
    );
}

#[test]
fn size_sorts_largest_first_with_folders_as_0_and_ties_by_name() {
    // [Step] Make files of different sizes, two of the same size, and a folder with a big file inside
    let sandbox = Sandbox::new();
    for (name, bytes) in [("small", 10), ("big", 1000), ("mid-b", 100), ("mid-a", 100)] {
        sandbox.file_with_size(name, bytes, &[]);
    }
    sandbox.folder("Folder", &[]);
    sandbox.file_with_size("Folder/huge", 5000, &[]);

    // [Step] Expect -S and --size to sort largest first, with the folder last and equal sizes in Finder's order
    for flag in ["-S", "--size"] {
        assert_eq!(
            sandbox.roz(&[flag]).lines(),
            ["big", "mid-a", "mid-b", "small", "Folder"],
            "flag: {flag}"
        );
    }

    // [Step] Expect -r with -S to list smallest first
    assert_eq!(
        sandbox.roz(&["-S", "-r"]).lines(),
        ["Folder", "small", "mid-b", "mid-a", "big"]
    );
}
