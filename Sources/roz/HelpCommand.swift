/// The text `roz help`, `roz -h` and `roz --help` print.
let helpText = """
Roz: work with Finder tags from the terminal.

Usage:
  roz [-d <dir>] [ls] [<tag> ...]
      List the entries that have every tag (or all entries), with their tags.
  roz [-d <dir>] tags
      List every tag in use, with how many entries have it.
  roz [-d <dir>] set <file> [<file> ...] -- <tag> [<tag> ...]
      Add the tags to each file.
  roz [-d <dir>] rm <file> [<file> ...] -- <tag> [<tag> ...]
      Remove the tags from each file.
  roz [-d <dir>] clear <file> [<file> ...]
      Remove every tag from each file.
  roz help | -h | --help
      Show this help.
  roz --version
      Show Roz's version, as 'roz <version>'.
  roz version
      Show just the version number.

Options:
  -d, --dir <dir>
      Work in <dir>, as if you had run 'cd <dir>' first. Must come right after 'roz'.

Tags match without regard to case. To list entries with a tag named like a
command, such as 'set', use 'roz ls set'.
"""

/// `roz help`, `roz -h`, `roz --help`: prints the help text. Returns the exit code.
func runHelp() -> Int32 {
    print(helpText)
    return 0
}

/// `roz --version`: prints `roz <version>`. `roz version` (`numberOnly`): prints
/// just the version number, for scripts. Returns the exit code.
func runVersion(numberOnly: Bool) -> Int32 {
    // [Case] `roz version` prints the bare number; `roz --version` names the program too
    print(numberOnly ? rozVersion : "roz \(rozVersion)")
    return 0
}
