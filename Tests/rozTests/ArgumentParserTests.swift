import Testing
@testable import roz

/// Parses `arguments` and returns just the command, for tests that don't care about `-d`.
private func command(_ arguments: [String]) throws -> Command {
    try parseArguments(arguments).command
}

/// The message of the usage error that parsing `arguments` throws, or `nil` if it parses.
private func usageError(_ arguments: [String]) -> String? {
    // [Step] Parse, and hand back the message of a usage error
    do {
        _ = try parseArguments(arguments)
        // [Case] The arguments parsed, so there's no error
        return nil
    } catch let error as UsageError {
        // [Case] A usage error: return its message
        return error.message
    } catch {
        // [Case] Any other error is a test failure in itself
        Issue.record("unexpected error: \(error)")
        return nil
    }
}

@Suite("Argument parser")
struct ArgumentParserTests {
    // MARK: ls

    @Test("No arguments lists everything in the current directory")
    func noArguments() throws {
        // [Step] Parse an empty command line
        let invocation = try parseArguments([])

        // [Step] Expect `ls` with no tags, and no `-d`
        guard case .list(let tags, _) = invocation.command else {
            Issue.record("expected .list, got \(invocation.command)")
            return
        }
        #expect(tags.isEmpty)
        #expect(!invocation.directoryWasGiven)
    }

    @Test("Bare tags are shorthand for ls", arguments: [
        ["work"],
        ["work", "urgent"],
        ["ls", "work", "urgent"],
    ])
    func listShorthand(arguments: [String]) throws {
        // [Step] Parse, and expect `ls` with every argument but the keyword as a tag
        guard case .list(let tags, _) = try command(arguments) else {
            Issue.record("expected .list")
            return
        }
        #expect(tags == arguments.filter { $0 != "ls" })
    }

    @Test("ls lets a command keyword be used as a tag", arguments: ["set", "rm", "tags", "clear", "find", "search", "help", "version", "ls"])
    func listKeywordTag(keyword: String) throws {
        // [Step] Parse `ls <keyword>`, and expect the keyword to be read as a tag
        guard case .list(let tags, _) = try command(["ls", keyword]) else {
            Issue.record("expected .list")
            return
        }
        #expect(tags == [keyword])
    }

    @Test("ls hides tags by default, and its tags flags pick, with the last one winning", arguments: [
        ([String](), false),
        (["-t"], true),
        (["--tags"], true),
        (["-T"], false),
        (["--no-tags"], false),
        (["-t", "-T"], false),
        (["-T", "--tags"], true),
    ])
    func listTagsFlags(flags: [String], expected: Bool) throws {
        // [Step] Parse the flags with and without the `ls` keyword, and expect the tag and the chosen setting
        for arguments in [flags + ["work"], ["ls"] + flags + ["work"]] {
            guard case .list(let tags, let options) = try command(arguments) else {
                Issue.record("expected .list")
                return
            }
            #expect(tags == ["work"])
            #expect(options.showTags == expected, "arguments: \(arguments)")
        }
    }

    @Test("ls's -a includes hidden entries, in either spelling, mixed with the tags flags", arguments: [
        ([String](), false),
        (["-a"], true),
        (["--all"], true),
        (["-t", "-a", "-T"], true),
    ])
    func listAllFlag(flags: [String], expected: Bool) throws {
        // [Step] Parse the flags with and without the `ls` keyword, and expect the tag and the chosen setting
        for arguments in [flags + ["work"], ["ls"] + flags + ["work"]] {
            guard case .list(let tags, let options) = try command(arguments) else {
                Issue.record("expected .list")
                return
            }
            #expect(tags == ["work"])
            #expect(options.all == expected, "arguments: \(arguments)")
        }
    }

    @Test("ls's -p adds slashes, in either spelling, mixed with the other flags", arguments: [
        ([String](), false),
        (["-p"], true),
        (["--slash"], true),
        (["-a", "-p", "-t"], true),
    ])
    func listSlashFlag(flags: [String], expected: Bool) throws {
        // [Step] Parse the flags with and without the `ls` keyword, and expect the tag and the chosen setting
        for arguments in [flags + ["work"], ["ls"] + flags + ["work"]] {
            guard case .list(let tags, let options) = try command(arguments) else {
                Issue.record("expected .list")
                return
            }
            #expect(tags == ["work"])
            #expect(options.slash == expected, "arguments: \(arguments)")
        }
    }

    @Test("ls's -r reverses, in either spelling, mixed with the other flags", arguments: [
        ([String](), false),
        (["-r"], true),
        (["--reverse"], true),
        (["-p", "-r", "-T"], true),
    ])
    func listReverseFlag(flags: [String], expected: Bool) throws {
        // [Step] Parse the flags with and without the `ls` keyword, and expect the tag and the chosen setting
        for arguments in [flags + ["work"], ["ls"] + flags + ["work"]] {
            guard case .list(let tags, let options) = try command(arguments) else {
                Issue.record("expected .list")
                return
            }
            #expect(tags == ["work"])
            #expect(options.reverse == expected, "arguments: \(arguments)")
        }
    }

    @Test("ls's -S sorts by size, in either spelling, mixed with the other flags", arguments: [
        ([String](), false),
        (["-S"], true),
        (["--size"], true),
        (["-r", "-S", "-t"], true),
    ])
    func listSizeFlag(flags: [String], expected: Bool) throws {
        // [Step] Parse the flags with and without the `ls` keyword, and expect the tag and the chosen setting
        for arguments in [flags + ["work"], ["ls"] + flags + ["work"]] {
            guard case .list(let tags, let options) = try command(arguments) else {
                Issue.record("expected .list")
                return
            }
            #expect(tags == ["work"])
            #expect(options.bySize == expected, "arguments: \(arguments)")
        }
    }

    @Test("ls rejects options and empty tags")
    func listErrors() {
        // [Step] Expect an option, an empty tag, and a late -d to be usage errors
        #expect(usageError(["-x"]) == "-x: unknown option")
        #expect(usageError(["ls", "--verbose"]) == "--verbose: unknown option")
        #expect(usageError(["ls", ""]) == "empty argument")
        #expect(usageError(["work", "-d", "x"]) == "-d/--dir must come right after 'roz' (try 'roz -d <dir> ls <tag>')")
        #expect(usageError(["work", "-t"]) == "ls: -t must come before the tags (try 'roz ls -t <tag>')")
        #expect(usageError(["ls", "work", "--no-tags"]) == "ls: --no-tags must come before the tags (try 'roz ls --no-tags <tag>')")
        #expect(usageError(["-t=x"]) == "-t: doesn't take a value")
        #expect(usageError(["work", "--all"]) == "ls: --all must come before the tags (try 'roz ls --all <tag>')")
        #expect(usageError(["-a=x"]) == "-a: doesn't take a value")
        #expect(usageError(["work", "-p"]) == "ls: -p must come before the tags (try 'roz ls -p <tag>')")
        #expect(usageError(["work", "--reverse"]) == "ls: --reverse must come before the tags (try 'roz ls --reverse <tag>')")
        #expect(usageError(["find", "-r"]) == "-r: unknown option")
        #expect(usageError(["work", "-S"]) == "ls: -S must come before the tags (try 'roz ls -S <tag>')")
        #expect(usageError(["-s"]) == "-s: unknown option")
    }

    // MARK: -d / --dir

    @Test("-d takes its value in every spelling", arguments: [
        ["-d", "docs"],
        ["-d=docs"],
        ["--dir", "docs"],
        ["--dir=docs"],
    ])
    func directorySpellings(arguments: [String]) throws {
        // [Step] Parse, and expect the directory to be read and marked as given
        let invocation = try parseArguments(arguments + ["work"])
        #expect(invocation.directory == "docs")
        #expect(invocation.directoryWasGiven)

        // [Step] Expect the rest to still be read as the command
        guard case .list(let tags, _) = invocation.command else {
            Issue.record("expected .list")
            return
        }
        #expect(tags == ["work"])
    }

    @Test("-d keeps everything after the first =")
    func directoryWithEquals() throws {
        #expect(try parseArguments(["--dir=a=b"]).directory == "a=b")
    }

    @Test("-d needs a value that doesn't start with -")
    func directoryErrors() {
        #expect(usageError(["-d"]) == "-d: missing value")
        #expect(usageError(["-d="]) == "-d: missing value")
        #expect(usageError(["--dir", ""]) == "--dir: missing value")
        #expect(usageError(["-d", "-x"]) == "-d: directory can't start with '-' (try 'roz -d ./-x')")
        #expect(usageError(["--dir=-x"]) == "--dir: directory can't start with '-' (try 'roz --dir ./-x')")
    }

    // MARK: help and version

    @Test("help can be given in every spelling", arguments: ["help", "-h", "--help"])
    func help(name: String) throws {
        // [Step] Parse the name alone, and expect help
        guard case .help = try command([name]) else {
            Issue.record("expected .help")
            return
        }

        // [Step] Expect anything after it to be a usage error
        #expect(usageError([name, "x"]) == "\(name): takes no arguments")
    }

    @Test("version can be given in every spelling", arguments: ["version", "--version"])
    func version(name: String) throws {
        // [Step] Parse the name alone, and expect version
        guard case .version = try command([name]) else {
            Issue.record("expected .version")
            return
        }

        // [Step] Expect anything after it to be a usage error
        #expect(usageError([name, "x"]) == "\(name): takes no arguments")
    }

    @Test("help and version accept -d before them")
    func helpWithDirectory() throws {
        // [Step] Expect `-d` to be read and the command still recognized
        let invocation = try parseArguments(["-d", "docs", "--version"])
        #expect(invocation.directory == "docs")
        guard case .version = invocation.command else {
            Issue.record("expected .version")
            return
        }
    }

    // MARK: find

    @Test("find searches breadth-first by default")
    func findDefaultOrder() throws {
        // [Step] Parse `find` with two tags, and expect both tags and the breadth-first order
        guard case .find(let tags, let options) = try command(["find", "work", "urgent"]) else {
            Issue.record("expected .find")
            return
        }
        #expect(tags == ["work", "urgent"])
        #expect(options.order == .breadthFirst)
    }

    @Test("find takes no tags, with or without an order flag", arguments: [[String](), ["-b"], ["-d"]])
    func findNoTags(flags: [String]) throws {
        // [Step] Parse `find` with no tags, and expect an empty tag list
        guard case .find(let tags, _) = try command(["find"] + flags) else {
            Issue.record("expected .find")
            return
        }
        #expect(tags.isEmpty)
    }

    @Test("find's order flags pick the order, and the last one wins", arguments: [
        (["-b"], SearchOrder.breadthFirst),
        (["--breadth"], .breadthFirst),
        (["-d"], .depthFirst),
        (["--depth"], .depthFirst),
        (["-b", "-d"], .depthFirst),
        (["-d", "-b"], .breadthFirst),
        (["--depth", "--breadth", "-d"], .depthFirst),
    ])
    func findOrder(flags: [String], expected: SearchOrder) throws {
        // [Step] Parse the flags followed by a tag, and expect the chosen order
        guard case .find(let tags, let options) = try command(["find"] + flags + ["work"]) else {
            Issue.record("expected .find")
            return
        }
        #expect(tags == ["work"])
        #expect(options.order == expected)
    }

    @Test("find hides tags by default, and its tags flags mix with the order flags", arguments: [
        ([String](), false, SearchOrder.breadthFirst),
        (["-t"], true, .breadthFirst),
        (["--tags", "-d"], true, .depthFirst),
        (["-d", "-T"], false, .depthFirst),
        (["-t", "-b", "--no-tags"], false, .breadthFirst),
        (["-T", "-d", "-t"], true, .depthFirst),
    ])
    func findTagsFlags(flags: [String], expected: Bool, expectedOrder: SearchOrder) throws {
        // [Step] Parse the flags followed by a tag, and expect the chosen setting and order
        guard case .find(let tags, let options) = try command(["find"] + flags + ["work"]) else {
            Issue.record("expected .find")
            return
        }
        #expect(tags == ["work"])
        #expect(options.showTags == expected)
        #expect(options.order == expectedOrder)
    }

    @Test("find's -a includes hidden entries, in either spelling, mixed with the other flags", arguments: [
        ([String](), false),
        (["-a"], true),
        (["--all"], true),
        (["-d", "-a", "-t"], true),
    ])
    func findAllFlag(flags: [String], expected: Bool) throws {
        // [Step] Parse the flags followed by a tag, and expect the tag and the chosen setting
        guard case .find(let tags, let options) = try command(["find"] + flags + ["work"]) else {
            Issue.record("expected .find")
            return
        }
        #expect(tags == ["work"])
        #expect(options.all == expected)
    }

    @Test("find's -p adds slashes, in either spelling, mixed with the other flags", arguments: [
        ([String](), false),
        (["-p"], true),
        (["--slash"], true),
        (["-d", "-p", "-a"], true),
    ])
    func findSlashFlag(flags: [String], expected: Bool) throws {
        // [Step] Parse the flags followed by a tag, and expect the tag and the chosen setting
        guard case .find(let tags, let options) = try command(["find"] + flags + ["work"]) else {
            Issue.record("expected .find")
            return
        }
        #expect(tags == ["work"])
        #expect(options.slash == expected)
    }

    @Test("find's -S sorts by size, in either spelling, mixed with the other flags", arguments: [
        ([String](), false),
        (["-S"], true),
        (["--size"], true),
        (["-d", "-S", "-p"], true),
    ])
    func findSizeFlag(flags: [String], expected: Bool) throws {
        // [Step] Parse the flags followed by a tag, and expect the tag and the chosen setting
        guard case .find(let tags, let options) = try command(["find"] + flags + ["work"]) else {
            Issue.record("expected .find")
            return
        }
        #expect(tags == ["work"])
        #expect(options.bySize == expected)
    }

    @Test("-d before find is still the directory")
    func findWithDirectory() throws {
        // [Step] Expect the first `-d` to be the directory and the second to be depth-first
        let invocation = try parseArguments(["-d", "src", "find", "-d", "work"])
        #expect(invocation.directory == "src")
        guard case .find(let tags, let options) = invocation.command else {
            Issue.record("expected .find")
            return
        }
        #expect(tags == ["work"])
        #expect(options.order == .depthFirst)
    }

    @Test("find reports misplaced flags and unknown options")
    func findErrors() {
        // [Step] Expect each malformed find command to give its own usage error
        #expect(usageError(["find", "work", "-b"]) == "find: -b must come before the tags (try 'roz find -b <tag>')")
        #expect(usageError(["find", "work", "--depth"]) == "find: --depth must come before the tags (try 'roz find --depth <tag>')")
        #expect(usageError(["find", "work", "-t"]) == "find: -t must come before the tags (try 'roz find -t <tag>')")
        #expect(usageError(["find", "work", "-a"]) == "find: -a must come before the tags (try 'roz find -a <tag>')")
        #expect(usageError(["find", "work", "--slash"]) == "find: --slash must come before the tags (try 'roz find --slash <tag>')")
        #expect(usageError(["find", "work", "-S"]) == "find: -S must come before the tags (try 'roz find -S <tag>')")
        #expect(usageError(["find", "-b=x", "work"]) == "-b: doesn't take a value")
        #expect(usageError(["find", "--dir", "x", "work"]) == "-d/--dir must come right after 'roz' (try 'roz -d <dir> ls <tag>')")
        #expect(usageError(["find", "-x"]) == "-x: unknown option")
        #expect(usageError(["find", ""]) == "empty argument")
    }

    // MARK: search

    @Test("search reads every argument as a tag", arguments: [["work"], ["work", "Needs review"]])
    func search(tags: [String]) throws {
        // [Step] Parse `search` with the tags, and expect them back in order
        guard case .search(let parsed) = try command(["search"] + tags) else {
            Issue.record("expected .search")
            return
        }
        #expect(parsed == tags)
    }

    @Test("search needs a tag, and takes no options")
    func searchErrors() {
        // [Step] Expect no tags, an option, and an empty tag to be usage errors
        #expect(usageError(["search"]) == "search: no tags given (usage: roz search <tag> [<tag> ...])")
        #expect(usageError(["search", "-t", "work"]) == "-t: unknown option")
        #expect(usageError(["search", "work", "-a"]) == "-a: unknown option")
        #expect(usageError(["search", ""]) == "empty argument")
    }

    // MARK: set and rm

    @Test("set reads files before -- and tags after it")
    func set() throws {
        // [Step] Parse `set`, and expect the tag starting with - to be read as a tag
        guard case .set(let tags, let files) = try command(["set", "a.txt", "b.txt", "--", "work", "-odd"]) else {
            Issue.record("expected .set")
            return
        }
        #expect(files == ["a.txt", "b.txt"])
        #expect(tags == ["work", "-odd"])
    }

    @Test("rm reads files before -- and tags after it")
    func remove() throws {
        // [Step] Parse `rm`, and expect a second -- to be read as a tag
        guard case .remove(let tags, let files) = try command(["rm", "a.txt", "--", "work", "--", "urgent"]) else {
            Issue.record("expected .remove")
            return
        }
        #expect(files == ["a.txt"])
        #expect(tags == ["work", "--", "urgent"])
    }

    @Test("set and rm need files, a --, and tags", arguments: ["set", "rm"])
    func filesThenTagsErrors(name: String) {
        // [Step] Expect each missing piece, an option as a file, and an empty tag to be usage errors
        let usage = "usage: roz \(name) <file> [<file> ...] -- <tag> [<tag> ...]"
        #expect(usageError([name]) == "\(name): no files given (\(usage))")
        #expect(usageError([name, "--", "work"]) == "\(name): no files given (\(usage))")
        #expect(usageError([name, "a.txt"]) == "\(name): missing '--' between files and tags (try 'roz \(name) a.txt -- <tag>')")
        #expect(usageError([name, "a.txt", "--"]) == "\(name): no tags given (\(usage))")
        #expect(usageError([name, "-notes.txt", "--", "work"]) == "-notes.txt: unknown option")
        #expect(usageError([name, "a.txt", "--", ""]) == "empty argument")
    }

    // MARK: tags and clear

    @Test("tags takes no arguments")
    func tags() throws {
        // [Step] Expect `tags` alone to parse
        guard case .tags = try command(["tags"]) else {
            Issue.record("expected .tags")
            return
        }

        // [Step] Expect an extra word or option to be a usage error
        #expect(usageError(["tags", "work"]) == "tags: takes no arguments (to list entries tagged 'tags', use 'roz ls tags')")
        #expect(usageError(["tags", "-x"]) == "-x: unknown option")
        #expect(usageError(["tags", "-d", "x"]) == "-d/--dir must come right after 'roz' (try 'roz -d <dir> ls <tag>')")
    }

    @Test("clear reads every argument as a file, even one starting with -")
    func clear() throws {
        // [Step] Expect every argument to be a file
        guard case .clear(let files) = try command(["clear", "a.txt", "-b.txt", "--"]) else {
            Issue.record("expected .clear")
            return
        }
        #expect(files == ["a.txt", "-b.txt", "--"])

        // [Step] Expect no files, or an empty one, to be a usage error
        #expect(usageError(["clear"]) == "clear: no files given (usage: roz clear <file> [<file> ...])")
        #expect(usageError(["clear", ""]) == "empty argument")
    }
}
