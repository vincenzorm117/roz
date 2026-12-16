//! Tests for `roz version`, run against the built binary.

mod support;

use support::Sandbox;

#[test]
fn every_spelling_of_version_prints_just_the_version() {
    for name in ["version", "--version"] {
        // [Step] Run the version command, and expect success and one line of output
        let result = Sandbox::new().roz(&[name]);
        assert_eq!(result.status, 0, "name: {name}");
        assert_eq!(result.lines().len(), 1, "name: {name}");
        assert!(!result.stdout.trim().is_empty(), "name: {name}");
    }
}

#[test]
fn a_local_build_is_dev_unless_roz_version_was_set() {
    // [Step] Expect the version Cargo was built with, or `dev` when none was given
    let expected = option_env!("ROZ_VERSION").unwrap_or("dev");
    assert_eq!(
        Sandbox::new().roz(&["version"]).stdout,
        format!("{expected}\n")
    );
}
