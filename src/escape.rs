use std::borrow::Cow;

pub fn escape_html(on: &str, escape_utf8: bool) -> Cow<'_, str> {
	fn needs_escaping(c: char) -> bool {
		// TODO more
		matches!(c, '<' | '>' | '&' | '"' | '\'')
	}

	fn needs_escaping_non_utf8(c: char) -> bool {
		matches!(c, '<' | '>' | '&' | '"' | '\'') || !c.is_ascii()
	}

	let mut buf = Cow::Borrowed("");
	let mut last = 0;
	if escape_utf8 {
		for (idx, matched) in on.match_indices(needs_escaping_non_utf8) {
			buf += Cow::Borrowed(&on[last..idx]);
			let out = match matched {
				"<" => Cow::Borrowed("&lt;"),
				">" => Cow::Borrowed("&gt;"),
				"&" => Cow::Borrowed("&amp;"),
				"\"" => Cow::Borrowed("&quot;"),
				"'" => Cow::Borrowed("&apos;"),
				// TODO is the correct
				char => Cow::Owned(format!(
					"&#{char};",
					char = char.chars().next().unwrap() as u32
				)),
			};
			buf.to_mut().push_str(&out);
			last = idx + matched.len();
		}
	} else {
		for (idx, matched) in on.match_indices(needs_escaping) {
			buf += Cow::Borrowed(&on[last..idx]);
			let out = match matched {
				"<" => "&lt;",
				">" => "&gt;",
				"&" => "&amp;",
				"\"" => "&quot;",
				"'" => "&apos;",
				char => {
					unreachable!("{char}");
				}
			};
			buf.to_mut().push_str(out);
			last = idx + matched.len();
		}
	}
	buf += Cow::Borrowed(&on[last..]);
	buf
}
