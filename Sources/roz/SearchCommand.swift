import CoreServices
import Foundation

/// `roz [-d <dir>] search <tag> [<tag> ...]`: asks Spotlight for every file and
/// folder on the computer (or, if `onlyInWorkingDirectory`, below the working
/// directory, as with `mdfind -onlyin`) that has every given tag, and prints
/// their full paths in Finder's order. Tags match without regard to case, as in
/// Finder. Only what Spotlight has indexed is found, as with `mdfind`. Returns
/// the exit code.
func runSearch(tags: [String], onlyInWorkingDirectory: Bool) -> Int32 {
    // [Step] Build the Spotlight query that asks for every tag
    let queryString = spotlightQuery(forTags: tags)

    // [Case] If Spotlight can't make sense of the query, report it and exit with an error
    guard let query = MDQueryCreate(kCFAllocatorDefault, queryString as CFString, nil, nil) else {
        printError("search: Spotlight couldn't read the query \(queryString)")
        return 1
    }

    // [Case] With `-d`, search only below the working directory, which is the `-d` folder by now
    if onlyInWorkingDirectory {
        MDQuerySetSearchScope(query, [FileManager.default.currentDirectoryPath] as CFArray, 0)
    }

    // [Case] If the search can't run, as when Spotlight is turned off, report it and exit with an error
    guard MDQueryExecute(query, CFOptionFlags(kMDQuerySynchronous.rawValue)) else {
        printError("search: Spotlight search failed (is Spotlight indexing turned on?)")
        return 1
    }

    // [Step] Read each result's path
    var paths: [String] = []
    for index in 0..<MDQueryGetResultCount(query) {
        // [Case] If a result has no item or no path, as when it was deleted mid-search, skip it
        guard let raw = MDQueryGetResultAtIndex(query, index) else {
            continue
        }
        let item = Unmanaged<MDItem>.fromOpaque(raw).takeUnretainedValue()
        guard let path = MDItemCopyAttribute(item, kMDItemPath) as? String else {
            continue
        }
        paths.append(path)
    }

    // [Step] Print the paths in Finder's order, so the output is the same on every run
    for path in paths.sorted(by: finderOrder) {
        print(path)
    }
    return 0
}

/// The Spotlight query that matches an item with every one of `tags`, ignoring
/// case, such as `kMDItemUserTags == "work"c && kMDItemUserTags == "urgent"c`.
func spotlightQuery(forTags tags: [String]) -> String {
    tags.map { "kMDItemUserTags == \"\(escapeForSpotlight($0))\"c" }.joined(separator: " && ")
}

/// `value` escaped for a double-quoted Spotlight query string: `\`, `"` and the
/// `*` wildcard get a `\` in front, so a tag is matched exactly as written.
func escapeForSpotlight(_ value: String) -> String {
    // [Step] Put a backslash before each character Spotlight would otherwise read as syntax
    var escaped = ""
    for character in value {
        // [Case] A backslash, quote or wildcard is escaped
        if character == "\\" || character == "\"" || character == "*" {
            escaped.append("\\")
        }
        escaped.append(character)
    }
    return escaped
}
