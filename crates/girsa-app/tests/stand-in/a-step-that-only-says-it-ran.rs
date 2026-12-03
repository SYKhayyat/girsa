//! A step of the shelf build that does nothing but say it ran.
//!
//! `tools/build-a-shelf.mjs` runs five binaries in order, and
//! `tests/an_update_that_stopped_says_so_and_the_shelf_still_reads.rs` is about
//! what the tool does *around* them: which it runs again when the library has
//! changed, what it writes down before and after each, and what it says of a
//! run that stopped. The real ones cannot be run for that. `girsa-import` ends
//! by checking the counts spec.md measured on five million segments, and no
//! fixture has those.
//!
//! So this stands in for any of them. The test copies it into a folder once
//! under each step's name and hands the folder to the tool with `--tools`,
//! the flag for a folder of binaries that are already built.
//!
//! What it does, by the name it was run under:
//!
//! * adds a line to `ran.log` beside itself: its name, then its arguments;
//! * exits with the number in `<name>.exits` beside itself, when there is such
//!   a file, and with 0 when there is not. That file is how a test stops a run
//!   at one step.
//!
//! It is a binary of this crate so that cargo hands the test its path, and it
//! requires the `pretend` feature so that only a test build compiles it: a
//! reader's build and a release never do.

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let Ok(exe) = std::env::current_exe() else {
        return ExitCode::from(70);
    };
    let (Some(dir), Some(name)) = (exe.parent(), exe.file_stem().and_then(|n| n.to_str())) else {
        return ExitCode::from(70);
    };

    let args: Vec<String> = std::env::args().skip(1).collect();
    let line = format!("{name}\t{}\n", args.join("\t"));
    let logged = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("ran.log"))
        .and_then(|mut log| log.write_all(line.as_bytes()));
    if logged.is_err() {
        // A step nobody can see ran is a test that passes over nothing.
        return ExitCode::from(70);
    }

    match std::fs::read_to_string(dir.join(format!("{name}.exits"))) {
        Ok(code) => ExitCode::from(code.trim().parse::<u8>().unwrap_or(70)),
        Err(_) => ExitCode::SUCCESS,
    }
}
