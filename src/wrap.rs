pub struct Wrap<'a> {
	on: &'a str,
	limit: usize,
	soft: bool,
}

impl<'a> Iterator for Wrap<'a> {
	type Item = &'a str;

	fn next(&mut self) -> Option<Self::Item> {
		if self.on.is_empty() {
			return None;
		}
		let mut row_acc = 0;
		for part in self.on.split(' ') {
			// extra condition for preventing infinite loops
			let should_break: bool =
				row_acc + part.len() >= self.limit && !(part.len() >= self.limit);
			if should_break {
				if self.soft {
					row_acc += part.len();
				} else {
					row_acc -= 1;
				}
				let (slice, after) = &self.on.split_at(row_acc);
				// Sometimes may not end in `' '`
				self.on = after.strip_prefix(' ').unwrap_or(after);
				return Some(slice);
			}
			// +1 for count space
			row_acc += part.len() + 1;
		}
		let slice = self.on;
		self.on = "";
		Some(slice)
	}
}

pub fn wrap(on: &str, limit: usize, soft: bool) -> impl Iterator<Item = &str> {
	Wrap { on, limit, soft }
}

#[cfg(test)]
mod tests {
	use super::wrap;
	use crate::join;

	static LOREM_IPSUM: &str = &include_str!("../include/lorem_ipsum.txt");

	#[test]
	fn wrap_hard() {
		let wrapped = join(wrap(&LOREM_IPSUM[..173], 32, false), "\n");
		assert_eq!(
			wrapped,
			"
Lorem ipsum dolor sit amet,
consectetur adipiscing elit.
Mauris a lobortis nibh.
Pellentesque habitant morbi
tristique senectus et netus et
malesuada fames ac turpis
egestas"
				.trim()
		);
		for line in wrapped.lines() {
			assert!(line.len() < 32);
		}
	}

	#[test]
	fn wrap_soft() {
		let wrapped = join(wrap(&LOREM_IPSUM[..173], 32, true), "\n");
		assert_eq!(
			wrapped,
			"
Lorem ipsum dolor sit amet, consectetur
adipiscing elit. Mauris a lobortis
nibh. Pellentesque habitant morbi
tristique senectus et netus et malesuada
fames ac turpis egestas
"
			.trim()
		);

		// Some lines can overflow the limit
		assert!(wrapped.lines().any(|line| line.len() > 32));
	}
}
