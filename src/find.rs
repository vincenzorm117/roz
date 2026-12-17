//! `roz find`: search every folder below for tagged entries.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::args::{FindOptions, SearchOrder};
use crate::entries::{has_every_tag, lowercased};
use crate::foundation::{finder_order, list_directory};
use crate::output::{print_error, print_line};

/// An entry found while walking the tree.
#[derive(Clone)]
struct FoundEntry {
    /// The entry's name, without its folder, to sort by.
    name: String,

    /// Where the entry is on disk.
    location: PathBuf,

    /// The entry's path relative to the starting directory, such as `docs/plan.md`.
    path: String,

    /// The entry's Finder tag names.
    tags: Vec<String>,

    /// Whether to look inside the entry: true for a real folder, false for a
    /// file, a package (such as an `.app`) or a symlink.
    descends: bool,

    /// Whether the entry is a folder, for `-p`: true for a real folder or a
    /// package, false for a file or a symlink (even to a folder), as with `ls -p`.
    is_folder: bool,

    /// The entry's size in bytes, for `-S`. A folder's is 0: its contents aren't added up.
    size: u64,
}

/// `roz find [<option> ...] [<tag> ...]`: prints every entry at any depth
/// below the current directory that has every given tag (or every entry, if no
/// tags are given), as its relative path, followed by its tags if
/// `options.show_tags` (`-t`/`--tags`). Tags match without regard to case.
/// Hidden entries are skipped, and hidden folders not searched, unless
/// `options.all` (`-a`/`--all`). Folder paths end in `/` with `options.slash`
/// (`-p`/`--slash`). Packages and symlinked folders aren't entered. Matches are
/// printed as they're found, in the order `options.order` (`-b`/`--breadth` or
/// `-d`/`--depth`) walks the tree, or with `options.by_size` (`-S`/`--size`),
/// all at the end, largest first. Returns the exit code.
pub fn run_find(tags: &[String], options: &FindOptions) -> i32 {
    // [Step] Warn about a tag that's also a folder here, since 'roz find -d src work' probably meant 'roz -d src find work'
    for tag in tags {
        // [Case] If the tag names a folder in the current directory, say how to search in it, but keep going
        if Path::new(tag).is_dir() {
            print_error(&format!(
                "find: '{tag}' is a directory here; to search in it, use 'roz -d {tag} find …'"
            ));
        }
    }

    // [Step] Lowercase the wanted tags, since Finder matches tags without regard to case; with no tags, every entry matches
    let wanted = lowercased(tags);
    let mut exit_code = 0;

    // [Step] Start with the current directory's entries
    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let Some(entries) = read_children(&root, None, options.all, &mut exit_code) else {
        // [Case] If the starting directory can't be read, there's nothing to search
        return exit_code;
    };

    // [Step] Decide what to do with each match
    let mut collected: Vec<FoundEntry> = Vec::new();
    let mut report = |entry: &FoundEntry| {
        if options.by_size {
            // [Case] With `-S`/`--size`, collect the matches, since they can only be sorted once all are found
            collected.push(entry.clone());
        } else {
            // [Case] Otherwise, print each match as soon as it's found
            print_match(entry, options);
        }
    };

    // [Step] Walk the tree in the chosen order
    match options.order {
        // [Case] `-b`/`--breadth`, the default: each level before the next
        SearchOrder::BreadthFirst => {
            search_breadth_first(entries, &wanted, options.all, &mut exit_code, &mut report)
        }
        // [Case] `-d`/`--depth`: each folder's contents right after it
        SearchOrder::DepthFirst => {
            search_depth_first(entries, &wanted, options.all, &mut exit_code, &mut report)
        }
    }

    // [Case] With `-S`/`--size`, print the collected matches largest first, keeping the walk's order between equal sizes
    if options.by_size {
        collected.sort_by_key(|entry| std::cmp::Reverse(entry.size));
        for entry in &collected {
            print_match(entry, options);
        }
    }

    // [Step] Exit with 1 if any folder or entry couldn't be read, otherwise 0
    exit_code
}

/// Walks the tree breadth-first from `entries`, the starting directory's
/// entries: every entry one level down, then two levels down, and so on.
/// Passes each entry that has every `wanted` tag to `report`, and searches
/// hidden folders if `include_hidden`. Uses a queue, so a whole level is held
/// at once.
fn search_breadth_first(
    entries: Vec<FoundEntry>,
    wanted: &HashSet<String>,
    include_hidden: bool,
    exit_code: &mut i32,
    report: &mut dyn FnMut(&FoundEntry),
) {
    // [Step] Queue the starting entries in name order; `next` is the front of the queue
    let mut queue = entries;
    let mut next = 0;

    // [Step] Visit the oldest queued entry until the queue is empty
    while next < queue.len() {
        let entry = &queue[next];
        next += 1;
        report_if_match(entry, wanted, report);

        // [Case] If the entry is a folder to look inside, queue its children in name order behind the current level
        if entry.descends
            && let Some(children) = read_children(
                &entry.location,
                Some(&entry.path),
                include_hidden,
                exit_code,
            )
        {
            queue.extend(children);
        }

        // [Case] Once the visited front of the queue grows large, drop it to save memory
        if next > 4096 && next * 2 > queue.len() {
            queue.drain(..next);
            next = 0;
        }
    }
}

/// Walks the tree depth-first from `entries`, the starting directory's entries,
/// in pre-order: a folder, then everything inside it, then its next sibling.
/// Passes each entry that has every `wanted` tag to `report`, and searches
/// hidden folders if `include_hidden`. Uses a stack, so only the current path
/// and its siblings are held.
fn search_depth_first(
    entries: Vec<FoundEntry>,
    wanted: &HashSet<String>,
    include_hidden: bool,
    exit_code: &mut i32,
    report: &mut dyn FnMut(&FoundEntry),
) {
    // [Step] Push the starting entries reversed, so the first name is on top
    let mut stack: Vec<FoundEntry> = entries.into_iter().rev().collect();

    // [Step] Visit the top entry until the stack is empty
    while let Some(entry) = stack.pop() {
        report_if_match(&entry, wanted, report);

        // [Case] If the entry is a folder to look inside, push its children reversed, so its first child is visited next
        if entry.descends
            && let Some(children) = read_children(
                &entry.location,
                Some(&entry.path),
                include_hidden,
                exit_code,
            )
        {
            stack.extend(children.into_iter().rev());
        }
    }
}

/// Passes `entry` to `report` if it has every `wanted` tag (lowercased),
/// ignoring case. An empty `wanted` matches every entry.
fn report_if_match(
    entry: &FoundEntry,
    wanted: &HashSet<String>,
    report: &mut dyn FnMut(&FoundEntry),
) {
    // [Case] If the entry has every wanted tag, report it
    if has_every_tag(&entry.tags, wanted) {
        report(entry);
    }
}

/// Prints a match as its path (with `/` after a folder's, with
/// `options.slash`), or with `options.show_tags`, as its path, two spaces, and
/// its tags. Matches are printed one at a time, so the tags aren't
/// lined up in a column.
fn print_match(entry: &FoundEntry, options: &FindOptions) {
    // [Step] Add `/` after a folder's path with `-p`/`--slash`
    let slash = if options.slash && entry.is_folder {
        "/"
    } else {
        ""
    };
    let path = format!("{}{slash}", entry.path);

    if !options.show_tags || entry.tags.is_empty() {
        // [Case] If tags are hidden or the entry has none, print just its path, with no trailing spaces
        print_line(&path);
    } else {
        // [Case] Otherwise, print its path and its tags
        print_line(&format!("{path}  {}", entry.tags.join(", ")));
    }
}

/// Reads the entries of the folder at `location`, in Finder's name order,
/// skipping hidden ones unless `include_hidden`. `path` is the folder's path relative to the starting
/// directory, or `None` for the starting directory itself. Returns `None`,
/// after reporting why and setting `exit_code` to 1, if the folder can't be
/// read. An entry whose details can't be read is reported and left out.
fn read_children(
    location: &Path,
    path: Option<&str>,
    include_hidden: bool,
    exit_code: &mut i32,
) -> Option<Vec<FoundEntry>> {
    // [Step] List the folder, skipping hidden entries unless asked not to
    let listing = match list_directory(location, include_hidden) {
        Ok(listing) => listing,
        Err(error) => {
            // [Case] If the folder can't be read, such as for lack of permission, report it and skip it
            let shown = path.map_or_else(|| location.display().to_string(), str::to_string);
            print_error(&format!("find: {shown}: {}", error.system_reason()));
            *exit_code = 1;
            return None;
        }
    };

    // [Step] Name each child by its path relative to the starting directory
    let child_path =
        |name: &str| path.map_or_else(|| name.to_string(), |path| format!("{path}/{name}"));

    let mut children = Vec::new();

    // [Step] Keep each entry's tags, kind, size, and whether to look inside it
    for result in listing {
        match result {
            Ok(entry) => {
                let is_folder = entry.is_directory && !entry.is_symlink;
                children.push(FoundEntry {
                    location: location.join(&entry.name),
                    path: child_path(&entry.name),
                    descends: is_folder && !entry.is_package,
                    is_folder,
                    size: if is_folder { 0 } else { entry.size },
                    tags: entry.tags,
                    name: entry.name,
                });
            }
            Err((name, error)) => {
                // [Case] If the entry can't be read, report it, remember the failure, and leave it out
                print_error(&format!(
                    "find: {}: {}",
                    child_path(&name),
                    error.system_reason()
                ));
                *exit_code = 1;
            }
        }
    }

    // [Step] Sort the entries in Finder's sort order, so the output is the same on every run
    children.sort_by(|a, b| finder_order(&a.name, &b.name));
    Some(children)
}
