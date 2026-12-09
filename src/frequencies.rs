use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

pub struct Options {
	pub after: Option<String>,
}

pub fn frequencies(path: &Path, options: Options) {
	let mut frequencies: HashMap<u8, usize> = HashMap::new();
	if let Some(after) = options.after {
		let content = std::fs::read_to_string(path).unwrap();
		for (idx, matched) in content.match_indices(&after) {
			let after = &content[idx..][matched.len()..];
			if let Some(byte) = after.as_bytes().first() {
				*frequencies.entry(*byte).or_default() += 1;
			}
		}
	} else {
		// TODO does not quite read write
		let mut buf = Vec::new();
		let mut file = std::fs::File::open(path).unwrap();
		loop {
			let read_bytes = file.read_to_end(&mut buf).unwrap();
			if read_bytes == 0 {
				break;
			}
			for byte in &buf {
				*frequencies.entry(*byte).or_default() += 1;
			}
			buf.clear();
		}
	}

	let mut values = Vec::from_iter(frequencies);
	values.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
	for (idx, (byte, frequency)) in values.into_iter().enumerate() {
		if byte < 127 {
			// TODO more
			let char = byte as char;
			match char {
				'\t' => {
					print!("\\t:");
				}
				'\r' => {
					print!("\\r:");
				}
				'\n' => {
					print!("\\n:");
				}
				'\u{c}' => {
					print!("\\c:");
				}
				' ' => {
					// On grey blackground
					print!("\u{1b}[100m \u{1b}[0m: ");
				}
				char => {
					print!("{char}: ");
				}
			}
		} else {
			print!("{byte:02x}:");
		}
		print!(" {frequency:>6}");
		let columns = 8;
		if idx % columns == columns - 1 {
			println!();
		} else {
			print!("  |  ");
		}
	}
	println!();
}
