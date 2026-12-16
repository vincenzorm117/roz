import Foundation

/// The order `roz find` walks the tree in. Both find the same entries.
enum SearchOrder {
    /// `-b`/`--breadth`, the default: every entry one level down, then two levels down, and so on.
    case breadthFirst

    /// `-d`/`--depth`: a folder, then everything inside it, then its next sibling.
    case depthFirst
}

/// An entry found while walking the tree.
private struct FoundEntry {
    /// Where the entry is on disk.
    let url: URL

    /// The entry's path relative to the starting directory, such as `docs/plan.md`.
    let path: String

    /// The entry's Finder tag names.
    let tags: [String]

    /// Whether to look inside the entry: true for a real folder, false for a
    /// file, a package (such as an `.app`) or a symlink.
    let descends: Bool
}

/// The resource values read for every entry, prefetched so each folder costs one listing.
private let walkKeys: [URLResourceKey] = [
    .tagNamesKey, // Finder tag names, so a match can be decided and printed
    .isDirectoryKey, // Whether the entry is a directory, including packages and symlinked folders
    .isSymbolicLinkKey, // Whether the entry is a symlink, so a linked folder isn't entered
    .isPackageKey, // Whether the entry is a package, such as an `.app`, so it isn't entered
]

/// `roz find [-b | -d] [-t | -T] [<tag> ...]`: prints every entry at any depth
/// below the current directory that has every given tag (or every entry, if no
/// tags are given), as its relative path, followed by its tags if `showTags`
/// (`-t`/`--tags`). Tags match without regard to case. Hidden entries are skipped, and
/// packages and symlinked folders aren't entered. Returns the exit code.
func runFind(tags: [String], order: SearchOrder, showTags: Bool) -> Int32 {
    // [Step] Ignore SIGPIPE, so a closed pipe (as with `| head`) shows up as a write error that `printMatch` can end on quietly
    signal(SIGPIPE, SIG_IGN)

    // [Step] Warn about a tag that's also a folder here, since 'roz find -d src work' probably meant 'roz -d src find work'
    for tag in tags {
        var isDirectory: ObjCBool = false
        // [Case] If the tag names a folder in the current directory, say how to search in it, but keep going
        if FileManager.default.fileExists(atPath: tag, isDirectory: &isDirectory), isDirectory.boolValue {
            printError("find: '\(tag)' is a directory here; to search in it, use 'roz -d \(tag) find …'")
        }
    }

    // [Step] Lowercase the wanted tags, since Finder matches tags without regard to case; with no tags, every entry matches
    let wanted = Set(tags.map { $0.lowercased() })
    var exitCode: Int32 = 0

    // [Step] Start with the current directory's entries
    let root = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
    guard let entries = readChildren(of: root, path: nil, exitCode: &exitCode) else {
        // [Case] If the starting directory can't be read, there's nothing to search
        return exitCode
    }

    // [Step] Walk the tree in the chosen order
    switch order {
    case .breadthFirst:
        // [Case] `-b`/`--breadth`, the default: each level before the next
        searchBreadthFirst(from: entries, wanted: wanted, showTags: showTags, exitCode: &exitCode)
    case .depthFirst:
        // [Case] `-d`/`--depth`: each folder's contents right after it
        searchDepthFirst(from: entries, wanted: wanted, showTags: showTags, exitCode: &exitCode)
    }

    // [Step] Exit with 1 if any folder or entry couldn't be read, otherwise 0
    return exitCode
}

/// Walks the tree breadth-first from `entries`, the starting directory's
/// entries: every entry one level down, then two levels down, and so on. Prints
/// each entry that has every `wanted` tag, with its tags if `showTags`. Uses a queue, so a whole level is held at once.
private func searchBreadthFirst(from entries: [FoundEntry], wanted: Set<String>, showTags: Bool, exitCode: inout Int32) {
    // [Step] Queue the starting entries in name order; `next` is the front of the queue
    var queue = entries
    var next = 0

    // [Step] Visit the oldest queued entry until the queue is empty
    while next < queue.count {
        let entry = queue[next]
        next += 1
        printIfMatch(entry, wanted: wanted, showTags: showTags)

        // [Case] If the entry is a folder to look inside, queue its children in name order behind the current level
        if entry.descends, let children = readChildren(of: entry.url, path: entry.path, exitCode: &exitCode) {
            queue.append(contentsOf: children)
        }

        // [Case] Once the visited front of the queue grows large, drop it to save memory
        if next > 4096 && next * 2 > queue.count {
            queue.removeFirst(next)
            next = 0
        }
    }
}

/// Walks the tree depth-first from `entries`, the starting directory's entries,
/// in pre-order: a folder, then everything inside it, then its next sibling.
/// Prints each entry that has every `wanted` tag, with its tags if `showTags`. Uses a stack, so only the
/// current path and its siblings are held.
private func searchDepthFirst(from entries: [FoundEntry], wanted: Set<String>, showTags: Bool, exitCode: inout Int32) {
    // [Step] Push the starting entries reversed, so the first name is on top
    var stack = Array(entries.reversed())

    // [Step] Visit the top entry until the stack is empty
    while let entry = stack.popLast() {
        printIfMatch(entry, wanted: wanted, showTags: showTags)

        // [Case] If the entry is a folder to look inside, push its children reversed, so its first child is visited next
        if entry.descends, let children = readChildren(of: entry.url, path: entry.path, exitCode: &exitCode) {
            stack.append(contentsOf: children.reversed())
        }
    }
}

/// Prints `entry` if it has every `wanted` tag (lowercased), ignoring case.
/// An empty `wanted` matches every entry.
private func printIfMatch(_ entry: FoundEntry, wanted: Set<String>, showTags: Bool) {
    // [Case] If the entry has every wanted tag, print it
    if wanted.isSubset(of: Set(entry.tags.map { $0.lowercased() })) {
        printMatch(entry, showTags: showTags)
    }
}

/// Prints a match as its path, or with `showTags`, as its path, two spaces, and
/// its tags. Matches are printed as they're found, so the tags aren't lined up
/// in a column. If standard output has been closed, as when `head` has read all
/// it wants, exits quietly with 0.
private func printMatch(_ entry: FoundEntry, showTags: Bool) {
    // [Case] If tags are hidden or the entry has none, print just its path, with no trailing spaces
    if !showTags || entry.tags.isEmpty {
        print(entry.path)
    } else {
        // [Case] Otherwise, print its path and its tags
        print(entry.path + "  " + entry.tags.joined(separator: ", "))
    }

    // [Case] If writing failed because the reader went away, stop the search without an error
    if ferror(stdout) != 0 && errno == EPIPE {
        exit(0)
    }
}

/// Reads the non-hidden entries of the folder at `url`, in Finder's name order.
/// `path` is the folder's path relative to the starting directory, or `nil` for
/// the starting directory itself. Returns `nil`, after reporting why and setting
/// `exitCode` to 1, if the folder can't be read. An entry whose details can't be
/// read is reported and left out.
private func readChildren(of url: URL, path: String?, exitCode: inout Int32) -> [FoundEntry]? {
    // [Step] List the folder, skipping hidden entries and prefetching what the walk needs
    let urls: [URL]
    do {
        urls = try FileManager.default.contentsOfDirectory(at: url, includingPropertiesForKeys: walkKeys, options: [.skipsHiddenFiles])
    } catch {
        // [Case] If the folder can't be read, such as for lack of permission, report it and skip it
        printError("find: \(path ?? url.path): \(systemReason(error))")
        exitCode = 1
        return nil
    }

    var children: [FoundEntry] = []

    // [Step] Read each entry's tags and kind
    for child in urls {
        let childPath = path.map { "\($0)/\(child.lastPathComponent)" } ?? child.lastPathComponent
        do {
            let values = try child.resourceValues(forKeys: Set(walkKeys))
            let isFolder = values.isDirectory == true && values.isSymbolicLink != true && values.isPackage != true
            children.append(FoundEntry(url: child, path: childPath, tags: values.tagNames ?? [], descends: isFolder))
        } catch {
            // [Case] If the entry can't be read, report it, remember the failure, and leave it out
            printError("find: \(childPath): \(systemReason(error))")
            exitCode = 1
        }
    }

    // [Step] Sort the entries in Finder's sort order, so the output is the same on every run
    children.sort { finderOrder($0.url.lastPathComponent, $1.url.lastPathComponent) }
    return children
}

/// The system's short reason for `error`, such as "Permission denied", when it
/// wraps a POSIX error; otherwise its full description.
private func systemReason(_ error: Error) -> String {
    let nsError = error as NSError

    // [Case] If the error wraps a POSIX error, use the system's message for that code
    if let underlying = nsError.userInfo[NSUnderlyingErrorKey] as? NSError, underlying.domain == NSPOSIXErrorDomain {
        return String(cString: strerror(Int32(underlying.code)))
    }

    // [Case] Otherwise, fall back to the error's own description
    return nsError.localizedDescription
}
