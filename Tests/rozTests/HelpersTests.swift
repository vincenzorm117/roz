import Testing
@testable import roz

@Suite("Helpers")
struct HelpersTests {
    @Test("finderOrder sorts numbers by value, as Finder does")
    func finderOrderNumbers() {
        // [Step] Sort names that a plain string sort would put out of order
        let sorted = ["file10", "file2", "File1", "file20"].sorted(by: finderOrder)
        #expect(sorted == ["File1", "file2", "file10", "file20"])
    }

    @Test("finderOrder is a strict order")
    func finderOrderStrict() {
        // [Step] Expect equal names not to come before each other, and different names in one direction only
        #expect(!finderOrder("a", "a"))
        #expect(finderOrder("a", "b"))
        #expect(!finderOrder("b", "a"))
    }

    @Test("The help text mentions every command")
    func helpTextCoversCommands() {
        // [Step] Check each command's usage line appears in the help
        for usage in ["[ls]", "find [-b | -d]", "search <tag>", "tags", "set <file>", "rm <file>", "clear <file>", "help | -h | --help", "version | --version"] {
            #expect(helpText.contains(usage), "help text is missing '\(usage)'")
        }
    }

    @Test("spotlightQuery asks for every tag, ignoring case")
    func spotlightQueryTags() {
        // [Step] Expect one clause per tag, each case-insensitive, joined with &&
        #expect(spotlightQuery(forTags: ["work"]) == #"kMDItemUserTags == "work"c"#)
        #expect(spotlightQuery(forTags: ["work", "Needs review"]) == #"kMDItemUserTags == "work"c && kMDItemUserTags == "Needs review"c"#)
    }

    @Test("escapeForSpotlight escapes backslashes, quotes and wildcards")
    func spotlightEscaping() {
        // [Step] Expect the query syntax characters to be escaped, and everything else left alone
        #expect(escapeForSpotlight(#"a\b"c*d?e'f"#) == #"a\\b\"c\*d?e'f"#)
        #expect(escapeForSpotlight("Café") == "Café")
    }
}
