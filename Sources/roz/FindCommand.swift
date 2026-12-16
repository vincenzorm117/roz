import Foundation

/// The order `roz find` walks the tree in. Both find the same entries.
enum SearchOrder {
    /// `-d`/`--depth`, the default: a folder, then everything inside it, then its next sibling.
    case depthFirst

    /// `-b`/`--breadth`: every entry one level down, then two levels down, and so on.
    case breadthFirst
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
private let walkKeys: [URLResourceKey] = [.tagNamesKey, .isDirectoryKey, .isSymbolicLinkKey, .isPackageKey]

/// `roz find [-b | -d] <tag> [<tag> ...]`: prints every entry at any depth below
/// the current directory that has every given tag, as its relative path and its
/// tags. Tags match without regard to case. Hidden entries are skipped, and
/// packages and symlinked folders aren't entered. Returns the exit code.
func runFind(tags: [String], order: SearchOrder) -> Int32 {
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

    // [Step] Lowercase the wanted tags, since Finder matches tags without regard to case
    let wanted = Set(tags.map { $0.lowercased() })
    var exitCode: Int32 = 0

    // [Step] Start with the current directory's entries
    let root = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
    guard var pending = readChildren(of: root, path: nil, exitCode: &exitCode) else {
        // [Case] If the starting directory can't be read, there's nothing to search
        return exitCode
    }

    // [Step] For a depth-first walk, `pending` is a stack, so keep it reversed to pop the first name first
    if order == .depthFirst {
        pending.reverse()
    }
    var next = 0

    // [Step] Visit entries until none are left, printing each match and adding its children to `pending`
    while true {
        let entry: FoundEntry
        switch order {
        case .depthFirst:
            // [Case] Depth-first: take the most recently added entry, so a folder's contents come right after it
            guard let last = pending.popLast() else { return exitCode }
            entry = last
        case .breadthFirst:
            // [Case] Breadth-first: take the oldest entry, so each level comes out before the next
            guard next < pending.count else { return exitCode }
            entry = pending[next]
            next += 1
        }

        // [Case] If the entry has every wanted tag, print its path and tags
        if wanted.isSubset(of: Set(entry.tags.map { $0.lowercased() })) {
            printMatch(entry)
        }

        // [Case] If the entry is a folder to look inside, add its children
        if entry.descends, let children = readChildren(of: entry.url, path: entry.path, exitCode: &exitCode) {
            switch order {
            case .depthFirst:
                // [Case] Depth-first: push them reversed, so the first name is visited next
                pending.append(contentsOf: children.reversed())
            case .breadthFirst:
                // [Case] Breadth-first: queue them in name order behind the current level
                pending.append(contentsOf: children)
            }
        }

        // [Case] Once a breadth-first queue's visited front grows large, drop it to save memory
        if order == .breadthFirst && next > 4096 && next * 2 > pending.count {
            pending.removeFirst(next)
            next = 0
        }
    }
}

/// Prints a match as its path, two spaces, and its tags. Matches are printed as
/// they're found, so the tags aren't lined up in a column. If standard output
/// has been closed, as when `head` has read all it wants, exits quietly with 0.
private func printMatch(_ entry: FoundEntry) {
    print(entry.path + "  " + entry.tags.joined(separator: ", "))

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
