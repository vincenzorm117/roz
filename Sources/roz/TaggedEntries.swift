import Foundation

/// An entry of the working directory: its name, its Finder tag names, whether
/// it's a folder, and its size.
struct TaggedEntry {
    let name: String
    let tags: [String]

    /// Whether the entry is a folder (packages such as `.app` included). A
    /// symlink isn't, even when it points to a folder, as with `ls -p`.
    let isFolder: Bool

    /// The entry's size in bytes, for `-S`. A folder's is 0: its contents aren't added up.
    let size: Int
}

/// The resource values read for every entry, prefetched with the listing.
private let entryKeys: [URLResourceKey] = [
    .tagNamesKey, // Finder tag names, to filter and print by
    .isDirectoryKey, // Whether the entry is a folder, for `-p`
    .isSymbolicLinkKey, // Whether the entry is a symlink, which `-p` doesn't mark as a folder
    .fileSizeKey, // The entry's size in bytes, for `-S`
]

/// Reads the working directory's entries and their tags, skipping hidden ones
/// (dotfiles and files Finder hides) unless `includeHidden`. Problems are
/// reported as `roz: <command>: ...`. Returns `nil` if the directory can't be
/// read; otherwise the entries that could be read, and whether any entry's tags
/// couldn't be.
func readTaggedEntries(for command: String, includeHidden: Bool = false) -> (entries: [TaggedEntry], failed: Bool)? {
    // [Step] Read the current directory's entries, skipping hidden ones unless asked not to, and prefetching their tag names
    let directory = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
    let urls: [URL]
    do {
        urls = try FileManager.default.contentsOfDirectory(
            at: directory,
            includingPropertiesForKeys: entryKeys,
            options: includeHidden ? [] : [.skipsHiddenFiles]
        )
    } catch {
        // [Case] If the directory can't be read, report it and give up
        printError("\(command): \(directory.path): \(error.localizedDescription)")
        return nil
    }

    var entries: [TaggedEntry] = []
    var failed = false

    // [Step] Read each entry's tag names, kind and size; an entry with no tags gets an empty list
    for url in urls {
        do {
            let values = try url.resourceValues(forKeys: Set(entryKeys))
            let isFolder = values.isDirectory == true && values.isSymbolicLink != true
            let size = isFolder ? 0 : values.fileSize ?? 0
            entries.append(TaggedEntry(name: url.lastPathComponent, tags: values.tagNames ?? [], isFolder: isFolder, size: size))
        } catch {
            // [Case] If the entry's tags can't be read, report it, remember the failure, and move on
            printError("\(command): \(url.lastPathComponent): \(error.localizedDescription)")
            failed = true
        }
    }

    // [Step] Sort the entries in Finder's sort order (file2 before file10)
    entries.sort { finderOrder($0.name, $1.name) }
    return (entries, failed)
}

/// Whether `a` comes before `b` in Finder's sort order (file2 before file10).
func finderOrder(_ a: String, _ b: String) -> Bool {
    a.localizedStandardCompare(b) == .orderedAscending
}

/// Prints rows in two columns: the first padded to the widest first column, two
/// spaces, then the second. A row with an empty second column prints just the first.
func printColumns(_ rows: [(String, String)]) {
    // [Step] Make the first column as wide as its widest value, so the second lines up
    let width = rows.map(\.0.count).max() ?? 0

    // [Step] Print each row
    for (first, second) in rows {
        // [Case] If the second column is empty, print just the first, with no trailing spaces
        if second.isEmpty {
            print(first)
        } else {
            // [Case] Otherwise, pad the first column to the width and print the second after it
            print(first + String(repeating: " ", count: width - first.count) + "  " + second)
        }
    }
}
