//! Reading the working directory's entries with their tags, for `ls` and `tags`.

use std::collections::HashSet;

use crate::foundation::{finder_order, list_directory};
use crate::output::print_error;

/// An entry of the working directory: its name and its Finder tag names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaggedEntry {
    pub name: String,
    pub tags: Vec<String>,
}

/// Reads the working directory's entries and their tags, skipping hidden ones
/// (dotfiles and files Finder hides). Problems are reported as
/// `roz: <command>: ...`. Returns `None` if the directory can't be read;
/// otherwise the entries that could be read, in Finder's order, and whether
/// any entry's tags couldn't be.
pub fn read_tagged_entries(command: &str) -> Option<(Vec<TaggedEntry>, bool)> {
    // [Step] Find the working directory
    let directory = match std::env::current_dir() {
        Ok(directory) => directory,
        Err(error) => {
            // [Case] If the working directory itself is gone, report it and give up
            print_error(&format!("{command}: {error}"));
            return None;
        }
    };

    // [Step] List its entries, skipping hidden ones
    let listing = match list_directory(&directory, false) {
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

    // [Step] Keep each entry's name and tags; an entry with no tags gets an empty list
    for result in listing {
        match result {
            Ok(entry) => entries.push(TaggedEntry {
                name: entry.name,
                tags: entry.tags,
            }),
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
