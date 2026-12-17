//! `roz help`: the help text.

use crate::output::print_line;

/// The text `roz help`, `roz -h` and `roz --help` print.
pub const HELP_TEXT: &str = r#"Roz: work with Finder tags from the terminal.

Usage:
  roz [-d <dir>] [ls] [-a] [-p] [-r] [-S] [-t | -T] [<tag> ...]
      List the entries that have every tag (or all entries).
  roz [-d <dir>] find [-b | -d] [-a] [-p] [-S] [-t | -T] [<tag> ...]
      Search every folder below for entries that have every tag (or list every
      entry, if no tags are given). -b, --breadth
      (the default) lists shallower matches first; -d, --depth lists a folder's
      contents right after it.
  roz [-d <dir>] search <tag> [<tag> ...]
      Search the whole computer (or, with -d, just <dir>) with Spotlight for
      files and folders that have every tag, and print their full paths.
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
  roz version | --version
      Show Roz's version number.

Options:
  -d, --dir <dir>
      Work in <dir>, as if you had run 'cd <dir>' first. Must come right after 'roz'.
  -a, --all (ls and find)
      Include hidden entries, such as dotfiles; find also searches hidden folders.
  -p, --slash (ls and find)
      Add '/' after each folder's name.
  -r, --reverse (ls)
      List in reverse order.
  -S, --size (ls and find)
      Sort by size, largest first. Folders count as size 0. find prints its
      matches once the search is done.
  -t, --tags (ls and find)
      Show each entry's tags after its name.
  -T, --no-tags (ls and find)
      Show only the names (the default).

Tags match without regard to case. To list entries with a tag named like a
command, such as 'set', use 'roz ls set'."#;

/// `roz help`, `roz -h`, `roz --help`: prints the help text. Returns the exit code.
pub fn run_help() -> i32 {
    print_line(HELP_TEXT);
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_text_mentions_every_command() {
        // [Step] Check each command's usage line appears in the help
        for usage in [
            "[ls]",
            "find [-b | -d]",
            "search <tag>",
            "tags",
            "set <file>",
            "rm <file>",
            "clear <file>",
            "help | -h | --help",
            "version | --version",
        ] {
            assert!(HELP_TEXT.contains(usage), "help text is missing '{usage}'");
        }
    }
}
