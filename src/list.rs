//! `roz ls`: list the working directory's entries.

use crate::args::ListOptions;
use crate::entries::{has_every_tag, lowercased, print_columns, read_tagged_entries};
use crate::foundation::finder_order;
use crate::output::print_line;

/// `roz ls [<option> ...] [<tag> ...]`: prints the entries of the current
/// directory that have every given Finder tag, or every entry when no tags are
/// given, one name per line. With `options.show_tags` (`-t`/`--tags`), prints
/// two columns instead: the entry's name, then its tags separated by commas.
/// Tag names match without regard to case, as in Finder. Hidden entries are
/// skipped unless `options.all` (`-a`/`--all`), and folder names end in `/`
/// with `options.slash` (`-p`/`--slash`). Entries are in Finder's order, or
/// largest first with `options.by_size` (`-S`/`--size`), and the reverse of
/// either with `options.reverse` (`-r`/`--reverse`). Returns the exit code.
pub fn run_list(tags: &[String], options: &ListOptions) -> i32 {
    // [Case] If the directory can't be read, exit with an error (the problem was already reported)
    let Some((entries, failed)) = read_tagged_entries("ls", options.all) else {
        return 1;
    };

    // [Step] Lowercase the wanted tags, since Finder matches tags without regard to case
    let wanted = lowercased(tags);

    // [Step] Keep the entries that have every wanted tag (with no wanted tags, every entry is kept)
    let mut matches: Vec<_> = entries
        .iter()
        .filter(|entry| has_every_tag(&entry.tags, &wanted))
        .collect();

    // [Case] With `-S`/`--size`, sort the matches largest first, keeping Finder's order between equal sizes
    if options.by_size {
        matches.sort_by(|a, b| {
            b.size
                .cmp(&a.size)
                .then_with(|| finder_order(&a.name, &b.name))
        });
    }

    // [Case] With `-r`/`--reverse`, list the matches last to first
    if options.reverse {
        matches.reverse();
    }

    // [Step] Name each match, adding `/` after a folder's name with `-p`/`--slash`
    let names: Vec<String> = matches
        .iter()
        .map(|entry| {
            if options.slash && entry.is_folder {
                format!("{}/", entry.name)
            } else {
                entry.name.clone()
            }
        })
        .collect();

    if options.show_tags {
        // [Case] With `-t`/`--tags`, print each match's name, then its tags
        let rows: Vec<(String, String)> = names
            .into_iter()
            .zip(&matches)
            .map(|(name, entry)| (name, entry.tags.join(", ")))
            .collect();
        print_columns(&rows);
    } else {
        // [Case] Otherwise, print just each match's name
        for name in names {
            print_line(&name);
        }
    }

    // [Step] Exit with 1 if any entry couldn't be read, otherwise 0
    if failed { 1 } else { 0 }
}
