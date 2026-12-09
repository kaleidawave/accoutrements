use std::io::{BufRead, BufReader, Read};

pub struct Item {
	pub byte_range: std::ops::Range<usize>,
	pub kind: &'static str,
	/// 1-indexed
	pub line: usize,
	/// 1-indexed
	pub column: usize,
}

pub fn scan<R: Read>(on: &mut BufReader<R>) -> Vec<Item> {
	let mut count = 0;
	let mut items = Vec::new();
	let mut is_multiline_comment = false;

	for (line_count, line) in on.lines().enumerate() {
		let line = line.unwrap();
		let line_len = line.len();

		let mut skip = is_multiline_comment;

		if is_multiline_comment && let Some((_lhs, _rhs)) = line.rsplit_once("*/") {
			is_multiline_comment = false;
		}

		let line = line.trim_start();
		let whitespace = line_len - line.len();

		if line.is_empty() {
			skip = true;
		}

		// Could be in string literal... but we move
		if let Some((_lhs, rhs)) = line.rsplit_once("/*")
			&& !rhs.contains("*/")
		{
			is_multiline_comment = true;
			skip = true; // TODO might miss some
		}

		if !skip {
			let comment = line.find("//").or_else(|| line.find("///"));

			let future_comments = true;

			// TODO options for what is including: after.starts_with("FUTURE") || after.starts_with("WIP")
			// TODO what about markdown > and - modifiers etc
			// TODO more optimal version of this
			let offset = if let Some(comment_position) = comment {
				let comment = &line[comment_position..];
				// TODO more
				if let Some(offset) = comment.find("dbg!") {
					Some(("hidden etc", comment_position + offset))
				} else if let Some(offset) = comment.find("TODO") {
					Some(("TODO comment", comment_position + offset))
				} else if let Some(offset) = comment.find("WIP") {
					Some(("WIP comment", comment_position + offset))
				} else if let Some(offset) = comment.find("FUTURE")
					&& future_comments
				{
					Some(("FUTURE comment", comment_position + offset))
				} else {
					None
				}
			} else if let Some(offset) = line.find("dbg!") {
				Some(("dbg!", offset))
			} else if let Some(offset) = line.find("todo!") {
				Some(("todo!", offset))
			} else if let Some(offset) = line.find("unimplemented!") {
				Some(("unimplemented!", offset))
			} else if let Some(offset) = line.find("println!(\"TODO") {
				// TODO abstract with the above. Maybe strip_prefix(e)
				Some(("print with TODO", offset))
			} else if let Some(offset) = line.find("eprintln!(\"TODO") {
				Some(("eprint TODO", offset))
			} else if let Some(offset) = line.find("if false") {
				Some(("if false", offset))
			} else {
				line.find("if true").map(|offset| ("if true", offset))
			};

			if let Some((kind, offset)) = offset {
				let byte_range = (count + offset + whitespace)..(count + line_len);
				let item = Item {
					byte_range,
					kind,
					line: line_count,
					column: offset + whitespace + 1,
				};
				items.push(item);
			}
		}

		// TODO assumes that the source is just LF;
		count += line_len + 1;
	}

	items
}
