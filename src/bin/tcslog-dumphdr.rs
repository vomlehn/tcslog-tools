//! Prints the header of a single segment file on one line.
//!
//! Reads the header from the segment file named on the command line, or
//! from standard input when no file is named. Unlike `tcslog-dump`,
//! which walks a whole log and needs the directory, prefix, and suffix
//! that identify one, this tool looks at exactly the bytes handed to it
//! and never consults the file's name, so it also serves files that
//! have been renamed or copied out of their log.
//!
//! Run with:
//!
//! ```text
//! cargo run --bin tcslog-dumphdr -- <file>
//! cargo run --bin tcslog-dumphdr < <file>
//! ```

use std::fs::File;
use std::io;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};

use tcslog::{format_timestamp, SegId, SegmentHeader};

/// Print a tcslog segment file header on a single line
#[derive(Parser)]
// The name is given because clap would otherwise take the package's,
// and a usage error or `--version` would call this tool tcslog-tools.
#[command(name = "tcslog-dumphdr", version, about)]
struct Args {
    /// Segment file to read. Standard input is read when omitted.
    filename: Option<String>,
}

/// Parses the command line, prints the named segment file's header, and
/// exits 2 on a usage error or 1 if the header cannot be read.
fn main() {
    let args = Args::try_parse().unwrap_or_else(|e| {
        // `--help` and `--version` are requests, not mistakes. Clap's
        // own exit writes them to standard output and exits 0, which is
        // what a caller piping the output into a pager expects.
        if matches!(
            e.kind(),
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
        ) {
            e.exit();
        }
        // Everything else is a usage error. Both the complaint and the
        // help that answers it go to standard error, leaving standard
        // output to carry nothing but what was asked for.
        eprintln!("{e}");
        eprintln!("{}", Args::command().render_help());
        std::process::exit(2);
    });

    if let Err(e) = run(&args) {
        eprintln!("tcslog-dumphdr: {e}");
        std::process::exit(1);
    }
}

/// Reads the header named by `args` and prints it.
///
/// # Arguments
///
/// * `args` - The parsed command line: the segment file to read, or
///            none for standard input.
///
/// # Returns
///
/// Nothing of interest once the header line is printed.
///
/// # Errors
///
/// A message naming the file (or `<stdin>`) and the cause when the file
/// cannot be opened or its header cannot be read or is invalid.
fn run(args: &Args) -> Result<(), String> {
    // Read only the header: the rest of the file is the data section,
    // which this tool has no use for, and leaving it unread lets the
    // stdin form work on a pipe whose writer is still going.
    let header = if let Some(name) = &args.filename {
        let mut f = File::open(name).map_err(|e| format!("{name}: {e}"))?;
        SegmentHeader::read_from(&mut f).map_err(|e| format!("{name}: {e}"))?
    } else {
        let mut stdin = io::stdin().lock();
        SegmentHeader::read_from(&mut stdin)
            .map_err(|e| format!("<stdin>: {e}"))?
    };

    println!("{}", header_line(&header));
    Ok(())
}

/// Renders every header field as comma-separated `field=value` pairs on
/// one line.
///
/// # Arguments
///
/// * `h` - The segment file header to render.
///
/// # Returns
///
/// The line, without a trailing newline. Identifiers are rendered as
/// dates and times and the other fields in decimal.
fn header_line(h: &SegmentHeader) -> String {
    format!(
        "segment_id={}, session_id={}, max_size={}, remaining={}, \
         format={:?}, sequence={}",
        seg_id_date(h.segment_id),
        seg_id_date(h.session_id),
        h.max_size,
        h.remaining,
        h.format,
        h.sequence,
    )
}

/// Renders a segment identifier as a date and time. Segment IDs are
/// wall-clock timestamps in nanoseconds since the UNIX epoch, so the
/// date is the more informative rendering, and `tcslog-dump --verbose`
/// shows them the same way.
fn seg_id_date(id: SegId) -> String {
    format_timestamp(id.as_u64())
}

#[cfg(test)]
mod tests {
    use super::*;

    use tcslog::{Format, SeqId, VERSION_MINOR};

    #[test]
    fn line_renders_dates_and_decimals() {
        let h = SegmentHeader {
            segment_id: SegId::from_u64(1_234_567_890_000_000_000),
            session_id: SegId::from_u64(1_234_567_800_000_000_000),
            max_size: 4096,
            remaining: 17,
            format: Format::Fixed(64),
            sequence: SeqId::from_u64(3),
            version_minor: VERSION_MINOR,
        };
        assert_eq!(
            header_line(&h),
            "segment_id=2009-02-13T23:31:30.000000000Z, \
             session_id=2009-02-13T23:30:00.000000000Z, \
             max_size=4096, remaining=17, format=Fixed(64), sequence=3"
        );
    }

    #[test]
    fn round_trips_a_serialized_header() {
        let h = SegmentHeader {
            segment_id: SegId::from_u64(0),
            session_id: SegId::from_u64(0),
            max_size: 256,
            remaining: 0,
            format: Format::VariableTsRc,
            sequence: SeqId::ZERO,
            version_minor: VERSION_MINOR,
        };
        let bytes = h.to_bytes();
        let back = SegmentHeader::from_bytes(&bytes).unwrap();
        assert_eq!(
            header_line(&back),
            "segment_id=1970-01-01T00:00:00.000000000Z, \
             session_id=1970-01-01T00:00:00.000000000Z, \
             max_size=256, remaining=0, format=VariableTsRc, sequence=0"
        );
    }
}
