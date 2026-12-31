use std::fmt::Arguments;
use std::io::{self, ErrorKind, Write};
use std::process;

const FAILURE: i32 = 1;
const STOPPED_BY_PIPE: i32 = 141;

macro_rules! print {
    ($($text:tt)*) => {
        $crate::stream::print(format_args!($($text)*))
    };
}

macro_rules! println {
    () => {
        $crate::stream::print(format_args!("\n"))
    };
    ($($text:tt)*) => {
        $crate::stream::print(format_args!("{}\n", format_args!($($text)*)))
    };
}

macro_rules! eprintln {
    ($($text:tt)*) => {
        $crate::stream::report(format_args!($($text)*))
    };
}

pub fn print(text: Arguments) {
    stop_on_failure(io::stdout().write_fmt(text));
}

pub fn print_bytes(bytes: &[u8]) {
    stop_on_failure(io::stdout().write_all(bytes));
}

pub fn report(text: Arguments) {
    let _ = writeln!(io::stderr(), "{text}");
}

fn stop_on_failure(written: io::Result<()>) {
    let Err(error) = written else { return };
    if error.kind() == ErrorKind::BrokenPipe {
        process::exit(STOPPED_BY_PIPE);
    }
    report(format_args!("folio: cannot write the output: {error}"));
    process::exit(FAILURE);
}
