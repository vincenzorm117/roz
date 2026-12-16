import Foundation
import Testing

// These tests run the built `roz` binary in temporary folders and check what it
// prints and how it changes the files' Finder tags.

@Suite("roz ls")
struct ListCommandTests {
    @Test("Lists every entry with its tags with -t, in Finder's order, with the tags lined up")
    func listAll() throws {
        // [Step] Make entries whose names sort differently in Finder than as plain strings
        let sandbox = try Sandbox()
        try sandbox.file("file10.txt", tags: ["work"])
        try sandbox.file("file2.txt")
        try sandbox.folder("Archive", tags: ["old", "Work"])

        // [Step] List them with their tags, and expect Finder's order and aligned tags
        let result = try sandbox.roz("-t")
        #expect(result.status == 0)
        #expect(result.stderr == "")
        #expect(result.lines == [
            "Archive     old, Work",
            "file2.txt",
            "file10.txt  work",
        ])
    }

    @Test("Filters by every given tag, ignoring case")
    func filter() throws {
        // [Step] Make entries with overlapping tags
        let sandbox = try Sandbox()
        try sandbox.file("a.txt", tags: ["Work", "urgent"])
        try sandbox.file("b.txt", tags: ["work"])
        try sandbox.file("c.txt", tags: ["urgent"])

        // [Step] Expect one tag to match two entries, and two tags to match one, in any case
        #expect(try sandbox.roz("-t", "work").lines == ["a.txt  Work, urgent", "b.txt  work"])
        #expect(try sandbox.roz("ls", "-t", "WORK", "Urgent").lines == ["a.txt  Work, urgent"])
        #expect(try sandbox.roz("nothing").lines == [])
    }

    @Test("Skips hidden entries")
    func hidden() throws {
        // [Step] Make a hidden and a visible tagged file, and expect only the visible one listed
        let sandbox = try Sandbox()
        try sandbox.file(".secret", tags: ["work"])
        try sandbox.file("visible", tags: ["work"])
        #expect(try sandbox.roz("work").lines == ["visible"])
    }

    @Test("Hides the tags by default and with -T, and the last tags flag wins")
    func tagsFlags() throws {
        // [Step] Make a tagged and an untagged entry
        let sandbox = try Sandbox()
        try sandbox.file("a.txt", tags: ["work", "urgent"])
        try sandbox.file("b.txt")

        // [Step] Expect just the names by default, with -T or --no-tags, and when -T comes last
        for flags in [[], ["-T"], ["--no-tags"], ["-t", "-T"]] {
            #expect(try runRoz(flags, in: sandbox.url).lines == ["a.txt", "b.txt"], "flags: \(flags)")
            #expect(try runRoz(["ls"] + flags, in: sandbox.url).lines == ["a.txt", "b.txt"], "flags: \(flags)")
        }

        // [Step] Expect the tags with -t or --tags, and when -t comes last
        for flags in [["-t"], ["--tags"], ["-T", "-t"]] {
            #expect(try runRoz(["ls"] + flags, in: sandbox.url).lines == ["a.txt  work, urgent", "b.txt"], "flags: \(flags)")
        }

        // [Step] Expect a tags flag after a tag to be a usage error
        let misplaced = try sandbox.roz("work", "-t")
        #expect(misplaced.status == 2)
        #expect(misplaced.stderr == "roz: ls: -t must come before the tags (try 'roz ls -t <tag>')\n")
    }

    @Test("-a includes hidden entries")
    func all() throws {
        // [Step] Make a hidden and a visible file
        let sandbox = try Sandbox()
        try sandbox.file(".secret", tags: ["work"])
        try sandbox.file("visible", tags: ["work"])

        // [Step] Expect -a and --all to list both, and a tag filter to still apply
        for flag in ["-a", "--all"] {
            #expect(try sandbox.roz(flag).lines == [".secret", "visible"], "flag: \(flag)")
        }
        #expect(try sandbox.roz("ls", "-a", "-t", "work").lines == [".secret  work", "visible  work"])
        #expect(try sandbox.roz("-a", "nothing").lines == [])
    }

    @Test("-p adds / after folders, packages included, but not files or symlinks")
    func slash() throws {
        // [Step] Make a file, a folder, a package and a symlink to the folder
        let sandbox = try Sandbox()
        try sandbox.file("a.txt", tags: ["work"])
        try sandbox.folder("Docs", tags: ["work", "old"])
        try sandbox.folder("Thing.app")
        try FileManager.default.createSymbolicLink(at: sandbox.at("link"), withDestinationURL: sandbox.at("Docs"))

        // [Step] Expect -p and --slash to mark the folder and package only
        for flag in ["-p", "--slash"] {
            #expect(try sandbox.roz(flag).lines == ["a.txt", "Docs/", "link", "Thing.app/"], "flag: \(flag)")
        }

        // [Step] Expect the tags column to line up with the slash counted in the name (the link has its target's tags)
        #expect(try sandbox.roz("-p", "-t", "work").lines == ["a.txt  work", "Docs/  work, old", "link   work, old"])
    }

    @Test("-r reverses Finder's order, after filtering")
    func reverse() throws {
        // [Step] Make entries whose Finder order differs from plain string order
        let sandbox = try Sandbox()
        try sandbox.file("file10.txt", tags: ["work"])
        try sandbox.file("file2.txt", tags: ["work"])
        try sandbox.file("file1.txt")

        // [Step] Expect -r and --reverse to list them last to first, and a filter to apply first
        for flag in ["-r", "--reverse"] {
            #expect(try sandbox.roz(flag).lines == ["file10.txt", "file2.txt", "file1.txt"], "flag: \(flag)")
        }
        #expect(try sandbox.roz("ls", "-r", "-t", "work").lines == ["file10.txt  work", "file2.txt   work"])
    }

    @Test("-S sorts largest first, folders as 0 and ties by name, and -r reverses that")
    func size() throws {
        // [Step] Make files of different sizes, two of the same size, and a folder with a big file inside
        let sandbox = try Sandbox()
        for (name, bytes) in [("small", 10), ("big", 1000), ("mid-b", 100), ("mid-a", 100)] {
            FileManager.default.createFile(atPath: sandbox.at(name).path, contents: Data(count: bytes))
        }
        try sandbox.folder("Folder")
        FileManager.default.createFile(atPath: sandbox.at("Folder/huge").path, contents: Data(count: 5000))

        // [Step] Expect -S and --size to sort largest first, with the folder last and equal sizes in Finder's order
        for flag in ["-S", "--size"] {
            #expect(try sandbox.roz(flag).lines == ["big", "mid-a", "mid-b", "small", "Folder"], "flag: \(flag)")
        }

        // [Step] Expect -r with -S to list smallest first
        #expect(try sandbox.roz("-S", "-r").lines == ["Folder", "small", "mid-b", "mid-a", "big"])
    }

    @Test("Empty folder prints nothing")
    func empty() throws {
        // [Step] List an empty folder, and expect success with no output
        let result = try Sandbox().roz()
        #expect(result.status == 0)
        #expect(result.stdout == "")
    }

    @Test("-d lists another folder, and a bad -d is an error")
    func directoryOption() throws {
        // [Step] Make a tagged file in a subfolder
        let sandbox = try Sandbox()
        try sandbox.file("docs/plan.md", tags: ["work"])

        // [Step] Expect `-d docs` to list inside it
        #expect(try sandbox.roz("-d", "docs").lines == ["plan.md"])
        #expect(try sandbox.roz("--dir=docs", "-t", "work").lines == ["plan.md  work"])

        // [Step] Expect a missing folder and a file to be reported, with exit code 1
        let missing = try sandbox.roz("-d", "nope")
        #expect(missing.status == 1)
        #expect(missing.stderr == "roz: -d nope: No such file or directory\n")
        let notFolder = try sandbox.roz("-d", "docs/plan.md")
        #expect(notFolder.status == 1)
        #expect(notFolder.stderr == "roz: -d docs/plan.md: Not a directory\n")
    }

    @Test("A usage error exits with 2 and prints to standard error")
    func usageError() throws {
        // [Step] Run with an unknown option, and expect exit code 2 and the message on standard error only
        let result = try Sandbox().roz("--bogus")
        #expect(result.status == 2)
        #expect(result.stdout == "")
        #expect(result.stderr == "roz: --bogus: unknown option\n")
    }
}

@Suite("roz set")
struct SetCommandTests {
    @Test("Adds tags, keeping the ones a file has and skipping ones it has in any case")
    func addTags() throws {
        // [Step] Make a file that already has a tag
        let sandbox = try Sandbox()
        try sandbox.file("a.txt", tags: ["Work"])

        // [Step] Add a new tag and the old one in another case
        let result = try sandbox.roz("set", "a.txt", "--", "work", "urgent")
        #expect(result.status == 0)
        #expect(result.stderr == "")

        // [Step] Expect the old tag kept as it was, and only the new one added
        #expect(try sandbox.tags("a.txt") == ["Work", "urgent"])
    }

    @Test("Tags several files, folders, and tags starting with -")
    func severalFiles() throws {
        // [Step] Make a file and a folder
        let sandbox = try Sandbox()
        try sandbox.file("a.txt")
        try sandbox.folder("dir")

        // [Step] Tag both
        #expect(try sandbox.roz("set", "a.txt", "dir", "--", "-odd", "x").status == 0)

        // [Step] Expect both to have the tags, including the one starting with -
        #expect(try sandbox.tags("a.txt") == ["-odd", "x"])
        #expect(try sandbox.tags("dir") == ["-odd", "x"])
    }

    @Test("Tags nothing if any file is missing")
    func missingFile() throws {
        // [Step] Make one file but name two
        let sandbox = try Sandbox()
        try sandbox.file("a.txt")
        let result = try sandbox.roz("set", "a.txt", "missing.txt", "--", "work")

        // [Step] Expect the missing one reported, exit code 1, and the existing one untouched
        #expect(result.status == 1)
        #expect(result.stderr == "roz: set: missing.txt: No such file or directory\n")
        #expect(try sandbox.tags("a.txt") == [])
    }

    @Test("Refuses a tag with a newline")
    func newline() throws {
        // [Step] Try a tag with a newline, and expect exit code 2 and the file left untagged
        let sandbox = try Sandbox()
        try sandbox.file("a.txt")
        let result = try sandbox.roz("set", "a.txt", "--", "bad\ntag")
        #expect(result.status == 2)
        #expect(result.stderr == "roz: set: tag can't contain a newline: \"bad\\ntag\"\n")
        #expect(try sandbox.tags("a.txt") == [])
    }

    @Test("Tags a symlink's target")
    func symlink() throws {
        // [Step] Make a file and a symlink to it
        let sandbox = try Sandbox()
        try sandbox.file("target.txt")
        try FileManager.default.createSymbolicLink(at: sandbox.at("link"), withDestinationURL: sandbox.at("target.txt"))

        // [Step] Tag through the link, and expect the target to have the tag
        #expect(try sandbox.roz("set", "link", "--", "work").status == 0)
        #expect(try sandbox.tags("target.txt") == ["work"])
    }

    @Test("Works inside a -d folder")
    func directoryOption() throws {
        // [Step] Tag a file through -d, and expect the file inside that folder tagged
        let sandbox = try Sandbox()
        try sandbox.file("docs/plan.md")
        #expect(try sandbox.roz("-d", "docs", "set", "plan.md", "--", "work").status == 0)
        #expect(try sandbox.tags("docs/plan.md") == ["work"])
    }
}

@Suite("roz rm")
struct RemoveCommandTests {
    @Test("Removes the given tags in any case, keeping the rest")
    func removeTags() throws {
        // [Step] Make a file with three tags
        let sandbox = try Sandbox()
        try sandbox.file("a.txt", tags: ["Work", "urgent", "home"])

        // [Step] Remove two, one in another case and one the file doesn't have
        let result = try sandbox.roz("rm", "a.txt", "--", "work", "missing", "HOME")
        #expect(result.status == 0)
        #expect(result.stderr == "")

        // [Step] Expect only the third left
        #expect(try sandbox.tags("a.txt") == ["urgent"])
    }

    @Test("Removes from several files")
    func severalFiles() throws {
        // [Step] Remove a tag from two files, and expect it gone from both and other tags kept
        let sandbox = try Sandbox()
        try sandbox.file("a.txt", tags: ["work"])
        try sandbox.file("b.txt", tags: ["work", "home"])
        #expect(try sandbox.roz("rm", "a.txt", "b.txt", "--", "work").status == 0)
        #expect(try sandbox.tags("a.txt") == [])
        #expect(try sandbox.tags("b.txt") == ["home"])
    }

    @Test("Changes nothing if any file is missing")
    func missingFile() throws {
        // [Step] Name a missing file, and expect it reported, exit code 1, and the other file unchanged
        let sandbox = try Sandbox()
        try sandbox.file("a.txt", tags: ["work"])
        let result = try sandbox.roz("rm", "a.txt", "gone.txt", "--", "work")
        #expect(result.status == 1)
        #expect(result.stderr == "roz: rm: gone.txt: No such file or directory\n")
        #expect(try sandbox.tags("a.txt") == ["work"])
    }
}

@Suite("roz clear")
struct ClearCommandTests {
    @Test("Removes every tag, including from a file named like an option")
    func clear() throws {
        // [Step] Make two tagged files, one starting with -
        let sandbox = try Sandbox()
        try sandbox.file("a.txt", tags: ["work", "home"])
        try sandbox.file("-b.txt", tags: ["work"])

        // [Step] Clear both, and expect no tags left
        let result = try sandbox.roz("clear", "a.txt", "-b.txt")
        #expect(result.status == 0)
        #expect(try sandbox.tags("a.txt") == [])
        #expect(try sandbox.tags("-b.txt") == [])
    }

    @Test("Clears nothing if any file is missing")
    func missingFile() throws {
        // [Step] Name a missing file, and expect it reported, exit code 1, and the other file unchanged
        let sandbox = try Sandbox()
        try sandbox.file("a.txt", tags: ["work"])
        let result = try sandbox.roz("clear", "a.txt", "gone.txt")
        #expect(result.status == 1)
        #expect(result.stderr == "roz: clear: gone.txt: No such file or directory\n")
        #expect(try sandbox.tags("a.txt") == ["work"])
    }
}

@Suite("roz tags")
struct TagsCommandTests {
    @Test("Counts each tag, most used first, merging case and keeping the first spelling")
    func counts() throws {
        // [Step] Make entries whose tags overlap in different cases
        let sandbox = try Sandbox()
        try sandbox.file("a.txt", tags: ["Work", "home"])
        try sandbox.file("b.txt", tags: ["work"])
        try sandbox.file("c.txt", tags: ["WORK", "urgent", "home"])
        try sandbox.file("d.txt")

        // [Step] Expect counts sorted by use, then by name, with a.txt's spelling of Work
        let result = try sandbox.roz("tags")
        #expect(result.status == 0)
        #expect(result.lines == [
            "Work    3",
            "home    2",
            "urgent  1",
        ])
    }

    @Test("Counts a tag once per entry, even if it's there twice in different cases")
    func duplicateOnOneEntry() throws {
        // [Step] Give one file the same tag in two cases, and expect it counted once
        let sandbox = try Sandbox()
        try sandbox.file("a.txt", tags: ["work", "Work"])
        #expect(try sandbox.roz("tags").lines == ["work  1"])
    }

    @Test("No tags prints nothing")
    func none() throws {
        // [Step] Make an untagged file, and expect no output
        let sandbox = try Sandbox()
        try sandbox.file("a.txt")
        #expect(try sandbox.roz("tags").stdout == "")
    }
}

@Suite("roz find")
struct FindCommandTests {
    /// A tree with tagged entries at several depths:
    ///
    ///     a/            work
    ///     a/deep/x.txt  work
    ///     a/y.txt
    ///     b.txt         work, urgent
    ///     c/z.txt       Work
    ///     .hidden/h.txt work
    private func makeTree() throws -> Sandbox {
        // [Step] Build the tree described above
        let sandbox = try Sandbox()
        try sandbox.folder("a", tags: ["work"])
        try sandbox.file("a/deep/x.txt", tags: ["work"])
        try sandbox.file("a/y.txt")
        try sandbox.file("b.txt", tags: ["work", "urgent"])
        try sandbox.file("c/z.txt", tags: ["Work"])
        try sandbox.file(".hidden/h.txt", tags: ["work"])
        return sandbox
    }

    @Test("Depth-first lists a folder's contents right after it, with -d")
    func depthFirst() throws {
        // [Step] Search the tree with each depth flag
        let sandbox = try makeTree()
        let expected = [
            "a  work",
            "a/deep/x.txt  work",
            "b.txt  work, urgent",
            "c/z.txt  Work",
        ]
        for flags in [["-d"], ["--depth"]] {
            let result = try runRoz(["find"] + flags + ["-t", "work"], in: sandbox.url)
            #expect(result.status == 0)
            #expect(result.stderr == "")
            #expect(result.lines == expected, "flags: \(flags)")
        }
    }

    @Test("Breadth-first lists shallower matches first, by default and with -b")
    func breadthFirst() throws {
        // [Step] Search the tree with the default order and with each breadth flag, and expect each level before the next
        let sandbox = try makeTree()
        for flags in [[], ["-b"], ["--breadth"]] {
            #expect(try runRoz(["find"] + flags + ["-t", "work"], in: sandbox.url).lines == [
                "a  work",
                "b.txt  work, urgent",
                "c/z.txt  Work",
                "a/deep/x.txt  work",
            ], "flags: \(flags)")
        }
    }

    @Test("Needs every tag to match")
    func everyTag() throws {
        // [Step] Expect two tags to match only the entry with both, and an unused tag to match nothing
        let sandbox = try makeTree()
        #expect(try sandbox.roz("find", "-t", "WORK", "urgent").lines == ["b.txt  work, urgent"])
        #expect(try sandbox.roz("find", "nothing").lines == [])
    }

    @Test("Lists every entry, tagged or not, when no tags are given")
    func noTags() throws {
        // [Step] Expect every non-hidden entry in breadth-first order, with untagged ones shown as just their path
        let sandbox = try makeTree()
        #expect(try sandbox.roz("find", "-t").lines == [
            "a  work",
            "b.txt  work, urgent",
            "c",
            "a/deep",
            "a/y.txt",
            "c/z.txt  Work",
            "a/deep/x.txt  work",
        ])
    }

    @Test("Searches from a -d folder, with paths relative to it")
    func directoryOption() throws {
        // [Step] Search inside `a` with -d, and expect paths relative to it
        let sandbox = try makeTree()
        #expect(try sandbox.roz("-d", "a", "find", "work").lines == ["deep/x.txt"])
    }

    @Test("Hides the tags by default and with -T, and the last tags flag wins")
    func tagsFlags() throws {
        // [Step] Expect just the paths by default, with -T or --no-tags, and when -T comes last, mixed with an order flag
        let sandbox = try makeTree()
        for flags in [[], ["-T"], ["--no-tags"], ["-t", "-d", "-T"]] {
            let expected = flags.contains("-d")
                ? ["a", "a/deep/x.txt", "b.txt", "c/z.txt"]
                : ["a", "b.txt", "c/z.txt", "a/deep/x.txt"]
            #expect(try runRoz(["find"] + flags + ["work"], in: sandbox.url).lines == expected, "flags: \(flags)")
        }

        // [Step] Expect the tags with --tags, and when -t comes last
        for flags in [["--tags"], ["-T", "-b", "-t"]] {
            #expect(try runRoz(["find"] + flags + ["urgent"], in: sandbox.url).lines == ["b.txt  work, urgent"], "flags: \(flags)")
        }

        // [Step] Expect a tags flag after a tag to be a usage error
        let misplaced = try sandbox.roz("find", "work", "--no-tags")
        #expect(misplaced.status == 2)
        #expect(misplaced.stderr == "roz: find: --no-tags must come before the tags (try 'roz find --no-tags <tag>')\n")
    }

    @Test("-a includes hidden entries and searches hidden folders")
    func all() throws {
        // [Step] Search the tree, which has a tagged file in a hidden folder, with each spelling of -a
        let sandbox = try makeTree()
        for flag in ["-a", "--all"] {
            #expect(try runRoz(["find", flag, "-t", "work"], in: sandbox.url).lines == [
                "a  work",
                "b.txt  work, urgent",
                ".hidden/h.txt  work",
                "c/z.txt  Work",
                "a/deep/x.txt  work",
            ], "flag: \(flag)")
        }

        // [Step] Expect -a with depth-first to list the hidden folder and its contents first
        #expect(try sandbox.roz("find", "-a", "-d").lines.prefix(2) == [".hidden", ".hidden/h.txt"])
    }

    @Test("-p adds / after folders, at every depth, but not files")
    func slash() throws {
        // [Step] Search the tree with each spelling of -p, and expect slashes on the folders only
        let sandbox = try makeTree()
        for flag in ["-p", "--slash"] {
            #expect(try runRoz(["find", flag], in: sandbox.url).lines == [
                "a/",
                "b.txt",
                "c/",
                "a/deep/",
                "a/y.txt",
                "c/z.txt",
                "a/deep/x.txt",
            ], "flag: \(flag)")
        }

        // [Step] Expect the slash to come before the tags
        #expect(try sandbox.roz("find", "-p", "-t", "work").lines.first == "a/  work")
    }

    @Test("-S prints every match sorted by size across levels, with ties in the walk's order")
    func size() throws {
        // [Step] Make tagged files of different sizes at several depths, two of the same size, and a tagged folder
        let sandbox = try Sandbox()
        try sandbox.folder("a/deep", tags: ["work"])
        for (path, bytes) in [("top.txt", 10), ("a/big.txt", 1000), ("a/deep/mid.txt", 100), ("same.txt", 100)] {
            FileManager.default.createFile(atPath: sandbox.at(path).path, contents: Data(count: bytes))
            try setTags(["work"], on: sandbox.at(path))
        }

        // [Step] Expect -S and --size to list largest first, the folder last, and equal sizes in breadth-first order
        for flag in ["-S", "--size"] {
            #expect(try runRoz(["find", flag, "work"], in: sandbox.url).lines == [
                "a/big.txt",
                "same.txt",
                "a/deep/mid.txt",
                "top.txt",
                "a/deep",
            ], "flag: \(flag)")
        }

        // [Step] Expect ties to follow the depth-first order with -d, and -t to still show the tags
        #expect(try sandbox.roz("find", "-S", "-d", "work").lines.prefix(3) == ["a/big.txt", "a/deep/mid.txt", "same.txt"])
        #expect(try sandbox.roz("find", "-S", "-t", "work").lines.first == "a/big.txt  work")
    }

    @Test("Doesn't follow symlinked folders or enter packages")
    func symlinksAndPackages() throws {
        // [Step] Make a tagged file in a folder outside the search, and a symlink to that folder inside it
        let outside = try Sandbox()
        try outside.file("inner.txt", tags: ["work"])
        let sandbox = try Sandbox()
        try FileManager.default.createSymbolicLink(at: sandbox.at("link"), withDestinationURL: outside.url)

        // [Step] Make a package with a tagged file inside
        try sandbox.file("Thing.app/Contents/inside.txt", tags: ["work"])

        // [Step] Expect neither file to be found
        #expect(try sandbox.roz("find", "work").lines == [])
    }

    @Test("Warns when a tag is also a folder here, but still searches")
    func tagIsFolder() throws {
        // [Step] Make a folder named like the tag, and expect a warning on standard error and the search still run
        let sandbox = try Sandbox()
        try sandbox.folder("src")
        try sandbox.file("src/a.txt", tags: ["src"])
        let result = try sandbox.roz("find", "-t", "src")
        #expect(result.status == 0)
        #expect(result.stderr == "roz: find: 'src' is a directory here; to search in it, use 'roz -d src find …'\n")
        #expect(result.lines == ["src/a.txt  src"])
    }

    @Test("Reports a folder it can't read, keeps going, and exits with 1")
    func unreadableFolder() throws {
        // [Step] Make a locked folder next to a tagged file
        let sandbox = try Sandbox()
        try sandbox.file("locked/x.txt", tags: ["work"])
        try sandbox.file("open.txt", tags: ["work"])
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: sandbox.at("locked").path)
        defer {
            // [Step] Unlock it again so the sandbox can be deleted
            try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: sandbox.at("locked").path)
        }

        // [Step] Expect the readable match printed and the locked folder reported
        let result = try sandbox.roz("find", "work")
        #expect(result.status == 1)
        #expect(result.lines == ["open.txt"])
        #expect(result.stderr == "roz: find: locked: Permission denied\n")
    }

    @Test("Stops quietly when the reader closes the pipe")
    func closedPipe() throws {
        // [Step] Make more matches than a pipe holds, so roz is still writing when the reader goes away
        let sandbox = try Sandbox()
        for index in 0..<5000 {
            try sandbox.file("match-\(index).txt", tags: ["work"])
        }

        // [Step] Start roz with its output in a pipe
        let process = Process()
        process.executableURL = rozBinary
        process.arguments = ["find", "work"]
        process.currentDirectoryURL = sandbox.url
        let out = Pipe()
        let err = Pipe()
        process.standardOutput = out
        process.standardError = err
        try process.run()

        // [Step] Read a little, then close the reading end, as `head` does
        _ = try out.fileHandleForReading.read(upToCount: 16)
        try out.fileHandleForReading.close()
        let stderr = String(decoding: err.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
        process.waitUntilExit()

        // [Step] Expect roz to have exited 0 without printing an error
        #expect(process.terminationReason == .exit)
        #expect(process.terminationStatus == 0)
        #expect(stderr == "")
    }
}

@Suite("roz help and version")
struct HelpCommandTests {
    @Test("Every spelling of help prints the help text", arguments: ["help", "-h", "--help"])
    func help(name: String) throws {
        // [Step] Run the help command, and expect success and the help text
        let result = try Sandbox().roz(name)
        #expect(result.status == 0)
        #expect(result.stdout.hasPrefix("Roz: work with Finder tags from the terminal."))
    }

    @Test("Every spelling of version prints just the version", arguments: ["version", "--version"])
    func version(name: String) throws {
        // [Step] Run the version command, and expect success and one line of output
        let result = try Sandbox().roz(name)
        #expect(result.status == 0)
        #expect(result.lines.count == 1)
        #expect(!result.stdout.isEmpty)
    }

    @Test("help ignores a -d folder that doesn't exist")
    func helpIgnoresDirectory() throws {
        // [Step] Ask for help with a -d that doesn't exist, and expect success with no error
        let result = try Sandbox().roz("-d", "nope", "--help")
        #expect(result.status == 0)
        #expect(result.stderr == "")
    }
}
