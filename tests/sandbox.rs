//! Checks the test helpers themselves, so a failing command test points at roz and not at them.

mod support;

use support::Sandbox;

#[test]
fn sandbox_makes_tagged_files_and_folders() {
    // [Step] Make a tagged file in a folder that doesn't exist yet, and a tagged folder
    let sandbox = Sandbox::new();
    sandbox.file("a/b.txt", &["Work", "urgent"]);
    sandbox.folder("Docs", &["old"]);

    // [Step] Expect both, with their tags
    assert!(sandbox.at("a/b.txt").is_file());
    assert_eq!(sandbox.tags("a/b.txt"), ["Work", "urgent"]);
    assert_eq!(sandbox.tags("Docs"), ["old"]);
}

#[test]
fn sandbox_is_deleted_when_dropped() {
    // [Step] Make a sandbox with a file in it, then drop it
    let sandbox = Sandbox::new();
    sandbox.file("x", &[]);
    let path = sandbox.path.clone();
    drop(sandbox);

    // [Step] Expect the folder to be gone
    assert!(!path.exists());
}

#[test]
fn roz_runs_in_the_sandbox() {
    // [Step] Run roz in an empty sandbox, and expect it to succeed without printing anything
    let result = Sandbox::new().roz(&[]);
    assert_eq!(result.status, 0);
    assert_eq!(result.stdout, "");
    assert_eq!(result.stderr, "");
}
