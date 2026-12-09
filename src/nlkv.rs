// TODO escape new lines etc

pub struct NewLineKeyValueFile<P: AsRef<std::path::Path>> {
	path: P,
}

impl<P: AsRef<std::path::Path>> NewLineKeyValueFile<P> {
	pub fn open(path: P) -> Self {
		Self { path }
	}

	pub fn get(&self, key: &str) -> Option<String> {
		let content = std::fs::read_to_string(&self.path);
		if let Ok(content) = content {
			for line in content.lines() {
				if let Some((k, v)) = line.split_once('=')
					&& k == key
				{
					return Some(v.to_owned());
				}
			}
		}
		None
	}

	/// returns an existing value if it exists
	pub fn set(&self, key: &str, value: &str) -> Option<String> {
		use std::fmt::Write;
		use std::fs::create_dir_all;

		if let Some(parent) = self.path.as_ref().parent() {
			// TODO err
			create_dir_all(parent).unwrap();
		}

		// TODO there might be a more optimal way?
		let mut existing = None;
		{
			// let mut file = File::options()
			// 	.read(true)
			// 	.write(true)
			// 	// .truncate(true)
			// 	.create(true)
			// 	.open(&self.path)
			// 	.unwrap();
			let mut buf = String::new();
			let Ok(content) = std::fs::read_to_string(&self.path) else {
				panic!("could not read");
			};
			for line in content.lines() {
				if line.is_empty() {
					continue;
				}
				let Some((k, value)) = line.split_once('=') else {
					panic!("bad line {line:?}");
				};
				if k == key {
					existing = Some(value.to_owned());
				} else {
					let _ = writeln!(&mut buf, "{line}");
				}
			}
			let _ = writeln!(&mut buf, "{key}={value}");
			std::fs::write(&self.path, buf.as_bytes()).unwrap();

			existing
		}
	}

	pub fn modify(&self, key: &str, up: impl FnOnce(&str) -> String) {
		use std::fmt::Write;
		use std::fs::create_dir_all;

		if let Some(parent) = self.path.as_ref().parent() {
			// TODO err
			create_dir_all(parent).unwrap();
		}

		let mut existing = String::new();
		let mut buf = String::new();
		let Ok(content) = std::fs::read_to_string(&self.path) else {
			panic!("could not read");
		};
		for line in content.lines() {
			if line.is_empty() {
				// break;
				continue;
			}
			let Some((k, value)) = line.split_once('=') else {
				panic!("bad line {line:?}");
			};
			if k == key {
				let _ = writeln!(&mut buf, "{line}");
			} else {
				value.clone_into(&mut existing);
			}
		}
		let value = up(&existing);
		let _ = writeln!(&mut buf, "{key}={value}");
		std::fs::write(&self.path, buf.as_bytes()).unwrap();
	}

	pub fn list(&self, mut cb: impl for<'a> FnMut(&'a str, &'a str)) {
		let content = std::fs::read_to_string(&self.path);
		if let Ok(content) = content {
			for line in content.lines() {
				let Some((k, v)) = line.split_once('=') else {
					panic!("bad line {line:?}");
				};
				(cb)(k, v);
			}
		}
	}
}
