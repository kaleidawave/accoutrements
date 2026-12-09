use std::fmt::Write as FmtWrite;
use std::fs;
use std::io::{BufRead, BufReader, Result};
use std::path::Path;

pub fn port(from: &Path, to: &Path) -> Result<()> {
	let r#in = BufReader::new(fs::File::open(from)?);
	// TODO BufWriter
	let mut out = String::new();
	for line in r#in.lines() {
		let line = line?;
		let trimmed = line.trim();
		// TODO pattern matching here
		if trimmed.is_empty() {
			let _ = writeln!(&mut out);
			continue;
		}
		println!("\u{1b}[2m{line}\u{1b}[0m");
		let converted =
			multiline_terminal_input::read_to_string(multiline_terminal_input::Options::default())?;
		let _ = write!(&mut out, "{converted}");
	}

	fs::write(to, out)
}
