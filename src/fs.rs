use std::fs;
use std::io;
use std::path::Path;

pub fn path_size(path: &Path) -> io::Result<u64> {
	let mut total = 0u64;
	walk_down(path, &mut |_path, metadata: fs::Metadata| {
		total += metadata.len();
		Ok(())
	})?;
	Ok(total)
}

pub fn walk_down(
	path: &Path,
	cb: &mut impl FnMut(&Path, fs::Metadata) -> io::Result<()>,
) -> io::Result<()> {
	let metadata = fs::symlink_metadata(path)?;

	if metadata.is_file() {
		cb(path, metadata)
	} else if metadata.is_dir() {
		for entry in fs::read_dir(path)? {
			let entry = entry?;
			let entry_path = entry.path();

			// TODO can we call cb here, less recursion
			let file_type = entry.file_type()?;
			if file_type.is_symlink() {
				continue; // skip symlinks
			}

			walk_down(&entry_path, cb)?;
		}
		Ok(())
	} else {
		Ok(())
	}
}

pub fn walk_up(path: &Path, cb: &mut impl FnMut(&Path) -> io::Result<()>) -> io::Result<()> {
	for path in path.ancestors() {
		cb(path)?;
	}
	Ok(())
}
