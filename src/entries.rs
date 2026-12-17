//! Reading the working directory's entries with their tags, for `ls` and `tags`.

use std::collections::HashSet;

use unicode_segmentation::UnicodeSegmentation;

use crate::foundation::{finder_order, list_directory};
use crate::output::{print_error, print_line};

/// An entry of the working directory: its name, its Finder tag names, whether
/// it's a folder, and its size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaggedEntry {
    pub name: String,
    pub tags: Vec<String>,

    /// Whether the entry is a folder (packages such as `.app` included). A
    /// symlink isn't, even when it points to a folder, as with `ls -p`.
    pub is_folder: bool,

    /// The entry's size in bytes, for `-S`. A folder's is 0: its contents aren't added up.
    pub size: u64,
}

/// Reads the working directory's entries and their tags, skipping hidden ones
/// (dotfiles and files Finder hides) unless `include_hidden`. Problems are reported as
/// `roz: <command>: ...`. Returns `None` if the directory can't be read;
/// otherwise the entries that could be read, in Finder's order, and whether
/// any entry's tags couldn't be.
pub fn read_tagged_entries(
    command: &str,
    include_hidden: bool,
) -> Option<(Vec<TaggedEntry>, bool)> {
    // [Step] Find the working directory
    let directory = match std::env::current_dir() {
        Ok(directory) => directory,
        Err(error) => {
            // [Case] If the working directory itself is gone, report it and give up
            print_error(&format!("{command}: {error}"));
            return None;
        }
    };

    // [Step] List its entries, skipping hidden ones unless asked not to
    let listing = match list_directory(&directory, include_hidden) {
        Ok(listing) => listing,
        Err(error) => {
            // [Case] If the directory can't be read, report it and give up
            print_error(&format!(
                "{command}: {}: {}",
                directory.display(),
                error.description
            ));
            return None;
        }
    };

    let mut entries = Vec::new();
    let mut failed = false;

    // [Step] Keep each entry's name, tags, kind and size; an entry with no tags gets an empty list
    for result in listing {
        match result {
            Ok(entry) => {
                let is_folder = entry.is_directory && !entry.is_symlink;
                entries.push(TaggedEntry {
                    size: if is_folder { 0 } else { entry.size },
                    is_folder,
                    name: entry.name,
                    tags: entry.tags,
                });
            }
            Err((name, error)) => {
                // [Case] If the entry's tags can't be read, report it, remember the failure, and move on
                print_error(&format!("{command}: {name}: {}", error.description));
                failed = true;
            }
        }
    }

    // [Step] Sort the entries in Finder's sort order (file2 before file10)
    entries.sort_by(|a, b| finder_order(&a.name, &b.name));
    Some((entries, failed))
}

/// The lowercased set of `tags`, since Finder matches tags without regard to case.
pub fn lowercased(tags: &[String]) -> HashSet<String> {
    tags.iter().map(|tag| tag.to_lowercase()).collect()
}

/// Whether `tags` include every tag in `wanted` (already lowercased), ignoring
/// case. An empty `wanted` matches any tags.
pub fn has_every_tag(tags: &[String], wanted: &HashSet<String>) -> bool {
    wanted.is_subset(&lowercased(tags))
}

/// Prints rows in two columns: the first padded to the widest first column, two
/// spaces, then the second. A row with an empty second column prints just the first.
pub fn print_columns(rows: &[(String, String)]) {
    // [Step] Make the first column as wide as its widest value, counting characters as they're seen, so the second lines up
    let width = rows
        .iter()
        .map(|(first, _)| text_width(first))
        .max()
        .unwrap_or(0);

    // [Step] Print each row
    for (first, second) in rows {
        if second.is_empty() {
            // [Case] If the second column is empty, print just the first, with no trailing spaces
            print_line(first);
        } else {
            // [Case] Otherwise, pad the first column to the width and print the second after it
            let padding = " ".repeat(width - text_width(first));
            print_line(&format!("{first}{padding}  {second}"));
        }
    }
}

/// The number of characters in `text` as a reader sees them (grapheme clusters), so `é` written as `e` and an accent counts once.
fn text_width(text: &str) -> usize {
    text.graphemes(true).count()
}
