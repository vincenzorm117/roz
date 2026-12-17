//! Tests for `roz tags`, run against the built binary in temporary folders.

mod support;

use support::Sandbox;

#[test]
fn counts_each_tag_most_used_first_merging_case_and_keeping_the_first_spelling() {
    // [Step] Make entries whose tags overlap in different cases
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &["Work", "home"]);
    sandbox.file("b.txt", &["work"]);
    sandbox.file("c.txt", &["WORK", "urgent", "home"]);
    sandbox.file("d.txt", &[]);

    // [Step] Expect counts sorted by use, then by name, with a.txt's spelling of Work
    let result = sandbox.roz(&["tags"]);
    assert_eq!(result.status, 0);
    assert_eq!(result.lines(), ["Work    3", "home    2", "urgent  1"]);
}

#[test]
fn counts_a_tag_once_per_entry_even_if_its_there_twice_in_different_cases() {
    // [Step] Give one file the same tag in two cases, and expect it counted once
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &["work", "Work"]);
    assert_eq!(sandbox.roz(&["tags"]).lines(), ["work  1"]);
}

#[test]
fn no_tags_prints_nothing() {
    // [Step] Make an untagged file, and expect no output
    let sandbox = Sandbox::new();
    sandbox.file("a.txt", &[]);
    assert_eq!(sandbox.roz(&["tags"]).stdout, "");
}
