//! Tests for `-d`/`--dir`, run against the built binary in temporary folders.

mod support;

use support::Sandbox;

#[test]
fn directory_lists_another_folder_and_a_bad_one_is_an_error() {
    // [Step] Make a tagged file in a subfolder
    let sandbox = Sandbox::new();
    sandbox.file("docs/plan.md", &["work"]);

    // [Step] Expect `-d docs` to list inside it
    assert_eq!(sandbox.roz(&["-d", "docs"]).lines(), ["plan.md"]);
    assert_eq!(sandbox.roz(&["--dir=docs", "work"]).lines(), ["plan.md"]);
    assert_eq!(
        sandbox.roz(&["--dir=docs", "-t", "work"]).lines(),
        ["plan.md  work"]
    );

    // [Step] Expect a missing folder and a file to be reported, with exit code 1
    let missing = sandbox.roz(&["-d", "nope"]);
    assert_eq!(missing.status, 1);
    assert_eq!(missing.stderr, "roz: -d nope: No such file or directory\n");
    let not_folder = sandbox.roz(&["-d", "docs/plan.md"]);
    assert_eq!(not_folder.status, 1);
    assert_eq!(not_folder.stderr, "roz: -d docs/plan.md: Not a directory\n");
}

#[test]
fn help_ignores_a_directory_that_doesnt_exist() {
    // [Step] Ask for help with a -d that doesn't exist, and expect success with no error
    let result = Sandbox::new().roz(&["-d", "nope", "--help"]);
    assert_eq!(result.status, 0);
    assert_eq!(result.stderr, "");
}
