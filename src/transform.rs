use std::io::BufRead;

// TODO `iterator`
pub fn transform(input: impl BufRead) -> String {
	let lines = input.lines();
	let mut buf = String::new();
	for line in lines {
		let line = line.unwrap();
		let after = line.trim_start();
		let after_without_command = after.strip_suffix(',').unwrap_or(after);
		// Falsy items
		if after_without_command.ends_with("false")
			|| after_without_command.ends_with("None")
			|| after_without_command.ends_with("\"\"")
			|| after_without_command.ends_with("[]")
		{
			continue;
		}
		// Other
		if after_without_command.ends_with("}") {
			continue;
		}

		if !buf.is_empty() {
			buf.push('\n');
		}

		let indent = line
			.chars()
			.take_while(|c: &char| matches!(c, ' ' | '\t'))
			.map(|c| match c {
				' ' => 1,
				'\t' => 4,
				_ => unreachable!(),
			})
			.sum::<usize>();

		let indent = indent / 4;
		for _ in 0..indent {
			buf.push(' ');
		}
		buf.push_str(after);
	}
	buf
}
