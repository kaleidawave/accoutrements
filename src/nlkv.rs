//! TODO escape new lines etc
use super::in_range;

pub struct NewLineKeyValueFile<P: AsRef<std::path::Path>> {
	content: String,
	path: P,
}

impl<P: AsRef<std::path::Path>> NewLineKeyValueFile<P> {
	pub fn open(path: P) -> std::io::Result<Self> {
		let content = std::fs::read_to_string(&path)?;
		if let Some(parent) = path.as_ref().parent() {
			std::fs::create_dir_all(parent)?;
		}
		Ok(Self { path, content })
	}

	pub fn get(&self, key: &str) -> Option<&str> {
		for line in self.content.lines() {
			if let Some((k, v)) = line.split_once('=')
				&& k == key
			{
				return Some(v);
			}
		}
		None
	}

	/// returns an existing value if it exists
	pub fn set(&mut self, key: &str, value: &str) -> std::io::Result<Option<String>> {
		let mut existing_range = None;
		for line in self.content.lines() {
			if let Some(pair) = line.split_once('=')
				&& pair.0 == key
			{
				existing_range = Some(in_range(&self.content, line));
				break;
			}
		}
		let existing = existing_range.clone().map(|r| self.content[r].to_owned());
		if let Some(existing_range) = existing_range {
			self.content
				.replace_range(existing_range, &format!("{key}={value}"));
		} else {
			write_line(&mut self.content, key, value);
		}
		std::fs::write(&self.path, &self.content)?;
		Ok(existing)
	}

	/// Returns the new value
	pub fn modify(
		&mut self,
		key: &str,
		up: impl FnOnce(&str) -> String,
	) -> std::io::Result<String> {
		let mut existing_range = None;
		for line in self.content.lines() {
			if let Some((key2, value)) = line.split_once('=')
				&& key2 == key
			{
				existing_range = Some(in_range(&self.content, value));
				break;
			}
		}
		let existing: &str = existing_range
			.clone()
			.map(|r| &self.content[r])
			.unwrap_or_default();
		let value = up(existing);
		let out = if let Some(existing_range) = existing_range {
			let new = format!("{key}={value}");
			self.content.replace_range(existing_range, &new);
			new
		} else {
			write_line(&mut self.content, key, &value);
			value
		};
		std::fs::write(&self.path, &self.content)?;
		Ok(out)
	}

	pub fn list(&self) -> impl Iterator<Item = (&str, &str)> {
		self.content.lines().filter_map(|line| {
			if let Some((k, v)) = line.split_once('=') {
				Some((k, v))
			} else {
				None
			}
		})
	}
}

fn write_line(buf: &mut String, key: &str, value: &str) {
	buf.push_str(key);
	buf.push('=');
	buf.push_str(value);
	buf.push('\n');
}
