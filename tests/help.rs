//! Tests for `roz help`, run against the built binary.

mod support;

use support::Sandbox;

#[test]
fn every_spelling_of_help_prints_the_help_text() {
    for name in ["help", "-h", "--help"] {
        // [Step] Run the help command, and expect success and the help text
        let result = Sandbox::new().roz(&[name]);
        assert_eq!(result.status, 0, "name: {name}");
        assert!(
            result
                .stdout
                .starts_with("Roz: work with Finder tags from the terminal."),
            "name: {name}"
        );
    }
}
