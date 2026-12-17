use std::process::exit;

use roz::args::{Command, parse_arguments};
use roz::clear::run_clear;
use roz::directory::enter_directory;
use roz::find::run_find;
use roz::help::run_help;
use roz::list::run_list;
use roz::output::print_error;
use roz::remove::run_remove;
use roz::search::run_search;
use roz::set::run_set;
use roz::tags::run_tags;
use roz::version::run_version;

fn main() {
    // [Step] Drop the program name so only the user's arguments remain, reading any that aren't valid UTF-8 as best it can
    let arguments: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect();

    // [Step] Parse the arguments by following the grammar in grammar.md
    let invocation = match parse_arguments(&arguments) {
        Ok(invocation) => invocation,
        Err(error) => {
            // [Case] If the arguments don't fit the grammar, report it and exit with a usage error
            print_error(&error.message);
            exit(2);
        }
    };

    // [Step] Run `help` and the version commands before entering the directory, since they accept `-d` but ignore it
    match &invocation.command {
        // [Case] `help`, `-h` or `--help`: print the help text
        Command::Help => exit(run_help()),
        // [Case] `version` or `--version`: print the version number
        Command::Version => exit(run_version()),
        // [Case] Any other command runs in the `-d` directory, below
        _ => {}
    }

    // [Case] If a `-d` directory was given but can't be entered, exit without running anything
    if !enter_directory(&invocation) {
        exit(1);
    }

    // [Step] Run the parsed command
    let code = match &invocation.command {
        // [Case] `find`: search the whole tree for entries with every given tag
        Command::Find { tags, options } => run_find(tags, options),
        // [Case] `search`: ask Spotlight for every file with every given tag, on the whole computer or only in the `-d` folder
        Command::Search { tags } => run_search(tags, invocation.directory.is_some()),
        // [Case] `ls`, or the `roz [<tag> ...]` shorthand: list the entries that have every given tag
        Command::List { tags, options } => run_list(tags, options),
        // [Case] `set`: add the given tags to the given files
        Command::Set { tags, files } => run_set(tags, files),
        // [Case] `rm`: remove the given tags from the given files
        Command::Remove { tags, files } => run_remove(tags, files),
        // [Case] `tags`: list every tag in use, with counts
        Command::Tags => run_tags(),
        // [Case] `clear`: remove every tag from the given files
        Command::Clear { files } => run_clear(files),
        // [Case] Already run above, before entering the directory
        Command::Help | Command::Version => 0,
    };
    exit(code);
}
