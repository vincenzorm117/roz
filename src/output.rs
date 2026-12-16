//! Printing to standard output and standard error.

use std::io::{self, ErrorKind, Write};

/// Prints `roz: <message>` to standard error.
pub fn print_error(message: &str) {
    // [Step] Write the message with roz's prefix; if standard error is gone, there's nowhere left to report it
    let _ = writeln!(io::stderr(), "roz: {message}");
}

/// Prints `line` and a newline to standard output. If the reader has gone
/// away, as when `head` has read all it wants, exits quietly with 0.
pub fn print_line(line: &str) {
    // [Step] Write the line
    let result = writeln!(io::stdout(), "{line}");

    // [Case] If the reader closed the pipe, stop without an error, since there's no one left to print to
    if let Err(error) = result
        && error.kind() == ErrorKind::BrokenPipe
    {
        std::process::exit(0);
    }
}
