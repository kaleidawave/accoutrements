pub mod ansi;
pub mod arguments;
pub mod binary;
pub mod cartesian;
pub mod clipboard;
pub mod deflate;
pub mod difference;
pub mod distance;
pub mod encode;
pub mod encrypt;
pub mod escape;
pub mod frequencies;
pub mod fs;
pub mod generate;
pub mod hash;
pub mod issue_scan;
pub mod lines_of_code;
pub mod matrix;
pub mod nlkv;
pub mod order;
pub mod port;
pub mod postfix;
pub mod run;
pub mod templates;
pub mod transform;
pub mod words;
pub mod wrap;

// TODO using cross term raw mode
// pub fn confirm() {}

/// ```rust
/// use accoutrements::join;
/// assert_eq!(join("a b c".split(' '), "/"), "a/b/c");
/// ```
pub fn join<'a>(mut item: impl Iterator<Item = &'a str>, seperator: &str) -> String {
	let first: &str = item.next().unwrap_or_default();
	let mut buf: String = first.to_owned();
	for part in item {
		buf.push_str(seperator);
		buf.push_str(part);
	}
	buf
}

/// ```rust
/// use accoutrements::in_range;
/// let source = "Hello Ben";
/// assert_eq!(in_range(source, &source[6..]), 6..9);
/// ```
pub fn in_range(whole: &str, part: &str) -> std::ops::Range<usize> {
	let offset_whole = whole.as_ptr() as usize;
	let offset_part = part.as_ptr() as usize;
	assert!(offset_part > offset_whole, "part not in whole");
	let start = offset_part - offset_whole;
	assert!(start < whole.len(), "part not in whole");
	start..(start + part.len())
}
