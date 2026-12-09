pub struct Wrap<'a> {
	on: &'a str,
	limit: usize,
}

impl<'a> Iterator for Wrap<'a> {
	type Item = &'a str;

	fn next(&mut self) -> Option<Self::Item> {
		if self.on.is_empty() {
			return None;
		}
		let mut row_acc = 0;
		for part in self.on.split(' ') {
			row_acc += part.len();
			if row_acc >= self.limit {
				let slice = &self.on[..row_acc];
				self.on = &self.on[row_acc + 1..];
				return Some(slice);
			}
			row_acc += 1;
		}
		let slice = self.on;
		self.on = "";
		Some(slice)
	}
}

pub fn wrap(on: &str, limit: usize) -> impl Iterator<Item = &str> {
	Wrap { on, limit }
}

pub fn join<'a>(mut item: impl Iterator<Item = &'a str>) -> String {
	let first: &str = item.next().unwrap_or_default();
	let mut buf: String = first.to_owned();
	for part in item {
		buf.push('\n');
		buf.push_str(part);
	}
	buf
}

#[cfg(test)]
mod tests {
	use super::{join, wrap};

	#[test]
	fn wrap_test() {
		let content = "Lorem ipsum dolor sit amet, consectetur adipiscing elit. Morbi fringilla quis augue quis suscipit. Aenean et volutpat tortor, ac rhoncus quam. Aliquam hendrerit leo at urna imperdiet, et imperdiet massa scelerisque.";
		let wrapped = join(wrap(&content, 32));
		assert_eq!(
			wrapped,
			"
Lorem ipsum dolor sit amet, consectetur
adipiscing elit. Morbi fringilla
quis augue quis suscipit. Aenean
et volutpat tortor, ac rhoncus quam.
Aliquam hendrerit leo at urna imperdiet,
et imperdiet massa scelerisque."
				.trim()
		);
	}
}
