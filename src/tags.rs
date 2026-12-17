//! `roz tags`: list every tag in use.

use std::collections::{HashMap, HashSet};

use crate::entries::{print_columns, read_tagged_entries};
use crate::foundation::finder_order;

/// `roz tags`: prints every tag used by the entries of the current directory,
/// with the number of entries that have it, most used first. Tags that differ
/// only in case are counted as one, as in Finder, and shown with the spelling
/// of the first entry (in Finder's order) that has them. Hidden entries are
/// skipped. Returns the exit code.
pub fn run_tags() -> i32 {
    // [Case] If the directory can't be read, exit with an error (the problem was already reported)
    let Some((entries, failed)) = read_tagged_entries("tags", false) else {
        return 1;
    };

    // [Step] Count the entries with each tag, keyed by its lowercased name, keeping the first spelling seen
    let mut counts: Vec<(String, usize)> = Vec::new();
    let mut index_of: HashMap<String, usize> = HashMap::new();
    for entry in &entries {
        // [Step] Go through the entry's tags, noting which it has already counted
        let mut counted = HashSet::new();
        for tag in &entry.tags {
            let key = tag.to_lowercase();

            // [Case] If the entry has this tag twice in different cases, count it only once
            if !counted.insert(key.clone()) {
                continue;
            }

            // [Step] Add one to the tag's count, starting it with this spelling if it's new
            let index = *index_of.entry(key).or_insert_with(|| {
                counts.push((tag.clone(), 0));
                counts.len() - 1
            });
            counts[index].1 += 1;
        }
    }

    // [Step] Sort by count, most used first, then by name in Finder's order
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| finder_order(&a.0, &b.0)));

    // [Step] Print each tag, then its count
    let rows: Vec<(String, String)> = counts
        .into_iter()
        .map(|(name, count)| (name, count.to_string()))
        .collect();
    print_columns(&rows);

    // [Step] Exit with 1 if any entry couldn't be read, otherwise 0
    if failed { 1 } else { 0 }
}
