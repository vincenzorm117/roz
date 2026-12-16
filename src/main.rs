use std::process::exit;

use roz::args::{Command, parse_arguments};
use roz::help::run_help;
use roz::list::run_list;
use roz::output::print_error;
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

    // [Step] Run the parsed command
    let code = match &invocation.command {
        // [Case] `ls`, or the `roz [<tag> ...]` shorthand: list the entries that have every given tag
        Command::List { tags, options } => run_list(tags, options),
        // [Case] `help`, `-h` or `--help`: print the help text
        Command::Help => run_help(),
        // [Case] `version` or `--version`: print the version number
        Command::Version => run_version(),
    };
    exit(code);
}
