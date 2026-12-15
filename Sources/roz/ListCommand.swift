import Foundation

/// `roz ls [<tag> ...]`: prints the entries of the current directory that have
/// every given Finder tag, or every entry when no tags are given, in two
/// columns: the entry's name, then its tags separated by commas. Tag names
/// match without regard to case, as in Finder. Hidden entries are skipped.
/// Returns the exit code.
func runList(tags: [String]) -> Int32 {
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
    var matches: [(name: String, tags: [String])] = []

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

        // [Case] If the entry has every wanted tag, keep its name and tags (with no wanted tags, every entry is kept)
        if wanted.isSubset(of: Set(entryTags.map { $0.lowercased() })) {
            matches.append((entry.lastPathComponent, entryTags))
        }
    }

    // [Step] Sort the matches in Finder's sort order (file2 before file10)
    matches.sort { $0.name.localizedStandardCompare($1.name) == .orderedAscending }

    // [Step] Make the name column as wide as the longest name, so the tags line up
    let nameWidth = matches.map(\.name.count).max() ?? 0

    // [Step] Print each match as its padded name followed by its tags
    for match in matches {
        // [Case] If the entry has no tags, print just its name, with no trailing spaces
        if match.tags.isEmpty {
            print(match.name)
        } else {
            // [Case] Otherwise, pad the name to the column width and print the tags after it
            let padding = String(repeating: " ", count: nameWidth - match.name.count)
            print(match.name + padding + "  " + match.tags.joined(separator: ", "))
        }
    }

    // [Step] Exit with 1 if any entry couldn't be read, otherwise 0
    return exitCode
}

/// Prints `roz: <message>` to standard error.
func printError(_ message: String) {
    FileHandle.standardError.write(Data("roz: \(message)\n".utf8))
}
