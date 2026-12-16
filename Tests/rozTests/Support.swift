import Foundation
import Testing

/// What one run of the `roz` binary produced.
struct RunResult {
    let status: Int32
    let stdout: String
    let stderr: String

    /// Standard output split into lines, without the final empty one.
    var lines: [String] {
        // [Case] No output is no lines, not one empty line
        if stdout.isEmpty {
            return []
        }

        // [Step] Split on newlines, dropping the empty piece after a final newline
        return Array(stdout.split(separator: "\n", omittingEmptySubsequences: false).map(String.init).dropLast(stdout.hasSuffix("\n") ? 1 : 0))
    }
}

/// The `roz` binary SwiftPM built in the same build folder as these tests.
let rozBinary: URL = {
    // [Step] Find the file this test code was loaded from, such as `.build/debug/rozPackageTests.xctest/Contents/MacOS/rozPackageTests`
    var info = Dl_info()
    var folder = dladdr(#dsohandle, &info) != 0 && info.dli_fname != nil
        ? URL(fileURLWithPath: String(cString: info.dli_fname)).deletingLastPathComponent()
        : URL(fileURLWithPath: FileManager.default.currentDirectoryPath)

    // [Step] Walk up from there until a folder holds the `roz` executable
    while folder.path != "/" {
        let candidate = folder.appendingPathComponent("roz")
        // [Case] Found it: this is the build folder
        if FileManager.default.isExecutableFile(atPath: candidate.path) {
            return candidate
        }
        folder.deleteLastPathComponent()
    }

    // [Case] Not found: point at where it should be, so the error names a useful path
    return URL(fileURLWithPath: FileManager.default.currentDirectoryPath).appendingPathComponent(".build/debug/roz")
}()

/// Runs `roz` with `arguments` in the folder `directory`, and collects what it printed.
func runRoz(_ arguments: [String], in directory: URL) throws -> RunResult {
    // [Step] Set up the process to start in `directory`, capturing both output streams
    let process = Process()
    process.executableURL = rozBinary
    process.arguments = arguments
    process.currentDirectoryURL = directory
    let out = Pipe()
    let err = Pipe()
    process.standardOutput = out
    process.standardError = err

    // [Step] Run it, reading the pipes before waiting so a large output can't fill them and stall it
    try process.run()
    let stdout = out.fileHandleForReading.readDataToEndOfFile()
    let stderr = err.fileHandleForReading.readDataToEndOfFile()
    process.waitUntilExit()

    return RunResult(status: process.terminationStatus, stdout: String(decoding: stdout, as: UTF8.self), stderr: String(decoding: stderr, as: UTF8.self))
}

/// A temporary folder that's deleted when the test is done with it.
final class Sandbox {
    let url: URL

    init() throws {
        // [Step] Make a uniquely named folder in the temporary directory, resolving symlinks such as /var → /private/var
        url = FileManager.default.temporaryDirectory
            .appendingPathComponent("roz-tests-\(UUID().uuidString)")
            .resolvingSymlinksInPath()
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
    }

    deinit {
        try? FileManager.default.removeItem(at: url)
    }

    /// The URL of `path` inside the sandbox.
    func at(_ path: String) -> URL {
        url.appendingPathComponent(path)
    }

    /// Creates an empty file at `path`, with its parent folders, and gives it `tags`.
    @discardableResult
    func file(_ path: String, tags: [String] = []) throws -> URL {
        // [Step] Make the parent folders, then the file
        let file = at(path)
        try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
        FileManager.default.createFile(atPath: file.path, contents: nil)

        // [Case] If tags were given, set them
        if !tags.isEmpty {
            try setTags(tags, on: file)
        }
        return file
    }

    /// Creates a folder at `path`, with its parents, and gives it `tags`.
    @discardableResult
    func folder(_ path: String, tags: [String] = []) throws -> URL {
        // [Step] Make the folder
        let folder = at(path)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)

        // [Case] If tags were given, set them
        if !tags.isEmpty {
            try setTags(tags, on: folder)
        }
        return folder
    }

    /// Runs `roz` with `arguments` inside the sandbox.
    func roz(_ arguments: String...) throws -> RunResult {
        try runRoz(arguments, in: url)
    }

    /// The Finder tags of `path` inside the sandbox.
    func tags(_ path: String) throws -> [String] {
        try tagsOf(at(path))
    }
}

/// Sets the Finder tags of `url`, replacing any it had.
func setTags(_ tags: [String], on url: URL) throws {
    try (url as NSURL).setResourceValue(tags, forKey: .tagNamesKey)
}

/// Reads the Finder tags of `url`, without any cached value.
func tagsOf(_ url: URL) throws -> [String] {
    // [Step] Build a fresh URL, so a value cached on an earlier read isn't returned
    let fresh = URL(fileURLWithPath: url.path)
    return try fresh.resourceValues(forKeys: [.tagNamesKey]).tagNames ?? []
}
