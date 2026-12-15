import Foundation

/// `roz ls <tag> [<tag> ...]`: prints the entries of the current directory
/// that have every given Finder tag. Tag names match without regard to case,
/// as in Finder. Hidden entries are skipped. Returns the exit code.
func runList(tags: [String]) -> Int32 {
    // [Case] If no tags were given, print usage and exit with a usage error
    guard !tags.isEmpty else {
        printError("ls: no tags given (usage: roz ls <tag> [<tag> ...])")
        return 2
    }

    // [Step] Read the current directory's entries, skipping hidden ones and prefetching their tag names
    let directory = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
    let entries: [URL]
    do {
        entries = try FileManager.default.contentsOfDirectory(
            at: directory,
            includingPropertiesForKeys: [.tagNamesKey],
            options: [.skipsHiddenFiles]
        )
    } catch {
        // [Case] If the directory can't be read, report it and exit with an error
        printError("ls: \(directory.path): \(error.localizedDescription)")
        return 1
    }

    // [Step] Lowercase the wanted tags, since Finder matches tags without regard to case
    let wanted = Set(tags.map { $0.lowercased() })
    var exitCode: Int32 = 0
    var matches: [String] = []

    // [Step] Check each entry's tags against the wanted tags
    for entry in entries {
        // [Step] Read the entry's tag names; an entry with no tags gets an empty list
        let entryTags: [String]
        do {
            entryTags = try entry.resourceValues(forKeys: [.tagNamesKey]).tagNames ?? []
        } catch {
            // [Case] If the entry's tags can't be read, report it, remember the failure, and move on to the next entry
            printError("ls: \(entry.lastPathComponent): \(error.localizedDescription)")
            exitCode = 1
            continue
        }

        // [Case] If the entry has every wanted tag, keep its name
        if wanted.isSubset(of: Set(entryTags.map { $0.lowercased() })) {
            matches.append(entry.lastPathComponent)
        }
    }

    // [Step] Print the matching names in Finder's sort order (file2 before file10)
    for name in matches.sorted(by: { $0.localizedStandardCompare($1) == .orderedAscending }) {
        print(name)
    }

    // [Step] Exit with 1 if any entry couldn't be read, otherwise 0
    return exitCode
}

/// Prints `roz: <message>` to standard error.
func printError(_ message: String) {
    FileHandle.standardError.write(Data("roz: \(message)\n".utf8))
}
