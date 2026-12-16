import Foundation

/// `roz ls [<option> ...] [<tag> ...]`: prints the entries of the current
/// directory that have every given Finder tag, or every entry when no tags are
/// given, one name per line. With `options.showTags` (`-t`/`--tags`), prints two
/// columns instead: the entry's name, then its tags separated by commas. Tag
/// names match without regard to case, as in Finder. Hidden entries are skipped
/// unless `options.all` (`-a`/`--all`), and folder names end in `/` with
/// `options.slash` (`-p`/`--slash`). Returns the exit code.
func runList(tags: [String], options: ListOptions) -> Int32 {
    // [Case] If the directory can't be read, exit with an error (the problem was already reported)
    guard let (entries, failed) = readTaggedEntries(for: "ls", includeHidden: options.all) else {
        return 1
    }

    // [Step] Lowercase the wanted tags, since Finder matches tags without regard to case
    let wanted = Set(tags.map { $0.lowercased() })

    // [Step] Keep the entries that have every wanted tag (with no wanted tags, every entry is kept)
    let matches = entries.filter { wanted.isSubset(of: Set($0.tags.map { $0.lowercased() })) }

    // [Step] Name each match, adding `/` after a folder's name with `-p`/`--slash`
    let names = matches.map { options.slash && $0.isFolder ? $0.name + "/" : $0.name }

    if options.showTags {
        // [Case] With `-t`/`--tags`, print each match's name, then its tags
        printColumns(zip(names, matches).map { ($0, $1.tags.joined(separator: ", ")) })
    } else {
        // [Case] Otherwise, print just each match's name
        for name in names {
            print(name)
        }
    }

    // [Step] Exit with 1 if any entry couldn't be read, otherwise 0
    return failed ? 1 : 0
}

/// Prints `roz: <message>` to standard error.
func printError(_ message: String) {
    FileHandle.standardError.write(Data("roz: \(message)\n".utf8))
}
