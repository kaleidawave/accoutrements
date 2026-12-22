use std::borrow::Cow;

pub struct Template<'t> {
	pub items: Vec<&'t str>,
}

impl<'t> Template<'t> {
	#[must_use]
	pub fn new(on: &'t str) -> Self {
		let mut items = Vec::new();
		let mut start = 0;
		for (idx, _matched) in on.match_indices('$') {
			// let escaped = on[..idx].ends_with("\\");
			// if escaped {
			// Static part
			items.push(&on[start..idx]);

			let rest = &on[idx..][1..];
			let name_end = rest
				.find(|c: char| !(c.is_alphanumeric() || matches!(c, '_')))
				.unwrap_or(rest.len());

			items.push(&rest[..name_end]);

			start = idx + 1 + name_end;
			// }
		}
		items.push(&on[start..]);
		Self { items }
	}

	pub fn interpolate<'a>(&'a self, mut cb: impl FnMut(&'t str) -> Cow<'a, str>) -> String {
		let mut buf = String::new();
		for (idx, item) in self.items.iter().enumerate() {
			if idx % 2 == 0 {
				buf.push_str(item);
			} else {
				let value = cb(item);
				buf.push_str(&value);
			}
		}
		buf
	}

	pub fn reverse<'a>(
		&'t self,
		mut output: &'a str,
	) -> std::collections::HashMap<&'t str, &'a str> {
		let mut map = std::collections::HashMap::new();
		let mut idx: usize = 0;
		while idx + 1 < self.items.len() {
			let part = self.items[idx];
			let name = self.items[idx + 1];
			output = output.strip_prefix(part).unwrap();
			let value = if let Some(next) = self.items.get(idx + 2) {
				output.split_once(next).unwrap().0
			} else {
				output
			};
			map.insert(name, value);
			idx += 2;
		}
		map
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn basic() {
		let template = Template::new("Hello $name!");
		let values = std::collections::HashMap::from([("name", "Ben")]);
		assert_eq!(
			&template.interpolate(|key| Cow::Borrowed(&values[key])),
			"Hello Ben!"
		);
	}

	#[test]
	fn reverse() {
		let template = Template::new("Hello $name!");
		assert_eq!(
			template.reverse("Hello Ben!"),
			std::collections::HashMap::from([("name", "Ben")])
		);
	}
}
