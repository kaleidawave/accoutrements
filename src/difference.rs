//! Based on <https://docs.rs/diff/latest/src/diff/lib.rs.html>

/// A fragment of a computed diff.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
	New,
	Same,
	Removed,
}

/// Two dimensional array.
/// Reuses allocation
/// TODO individual fields
struct Vec2<T> {
	len: [usize; 2],
	data: Vec<T>,
}

impl<T> Vec2<T> {
	#[inline]
	fn new(value: T, len: [usize; 2]) -> Self
	where
		T: Clone,
	{
		Vec2 {
			len,
			data: vec![value; len[0] * len[1]],
		}
	}

	#[inline]
	fn get(&self, index: [usize; 2]) -> &T {
		debug_assert!(index[0] < self.len[0]);
		debug_assert!(index[1] < self.len[1]);
		&self.data[index[0] * self.len[1] + index[1]]
	}

	#[inline]
	fn set(&mut self, index: [usize; 2], value: T) {
		debug_assert!(index[0] < self.len[0]);
		debug_assert!(index[1] < self.len[1]);
		self.data[index[0] * self.len[1] + index[1]] = value;
	}
}

struct SliceReverseWindowBuilder<'a, T> {
	whole: &'a [T],
	idx: usize,
}

impl<'a, T> SliceReverseWindowBuilder<'a, T> {
	pub fn new_single(whole: &'a [T]) -> Self {
		Self {
			whole,
			// containing the first element
			idx: 1,
		}
	}

	pub fn extend_downwards(&mut self) {
		self.idx += 1;
	}

	pub fn finish(&self) -> &'a [T] {
		&self.whole[self.whole.len() - self.idx..]
	}
}

type Size = u16;

/// T what is mapper
pub fn diff<'a, T>(left: &'a [T], right: &'a [T]) -> Vec<(Change, &'a [T])>
where
	T: PartialEq + std::fmt::Display + std::fmt::Debug,
{
	let leading_equals = left
		.iter()
		.zip(right.iter())
		.take_while(|(l, r)| l == r)
		.count();

	let (left_leading, left_trailing) = left.split_at(leading_equals);
	let (_right_leading, right_trailing) = right.split_at(leading_equals);

	let trailing_equals = left_trailing
		.iter()
		.rev()
		.zip(right_trailing.iter().rev())
		.take_while(|(l, r)| l == r)
		.count();

	// Build the difference table
	let table: Vec2<Size> = {
		let left_diff_size = left.len() - (leading_equals + trailing_equals);
		let right_diff_size = right.len() - (leading_equals + trailing_equals);

		let size = [left_diff_size + 1, right_diff_size + 1];
		let mut table = Vec2::new(0, size);

		let left_skip = &left[leading_equals..left.len() - trailing_equals];
		let right_skip = &right[leading_equals..right.len() - trailing_equals];

		// Build outwards
		for (i, l) in left_skip.iter().enumerate() {
			for (j, r) in right_skip.iter().enumerate() {
				let value = if l == r {
					table.get([i, j]) + 1
				} else {
					let left = *table.get([i, j + 1]);
					let right = *table.get([i + 1, j]);
					left.max(right)
				};
				table.set([i + 1, j + 1], value);
			}
		}

		table
	};

	let mut diff = Vec::new();

	if !left_leading.is_empty() {
		diff.push((Change::Same, left_leading));
	}

	// Differences
	{
		let start = diff.len();
		let mut i = table.len[0] - 1;
		let mut j = table.len[1] - 1;
		let left = left_trailing;
		let right = right_trailing;

		let mut upto: Option<(Change, SliceReverseWindowBuilder<'_, T>)> = None;

		// Myer's algorithm evaluation
		loop {
			let change = if j > 0 && (i == 0 || table.get([i, j]) == table.get([i, j - 1])) {
				j -= 1;
				Change::New
			} else if i > 0 && (j == 0 || table.get([i, j]) == table.get([i - 1, j])) {
				i -= 1;
				Change::Removed
			} else if i > 0 && j > 0 {
				i -= 1;
				j -= 1;
				Change::Same
			} else {
				break;
			};

			let slice = if let Change::Removed = change {
				&left[..=i]
			} else {
				&right[..=j]
			};

			if let Some((echange, ref mut srwb)) = upto {
				if echange == change {
					srwb.extend_downwards();
				} else {
					diff.push((echange, srwb.finish()));
					upto = Some((change, SliceReverseWindowBuilder::new_single(slice)));
				}
			} else {
				upto = Some((change, SliceReverseWindowBuilder::new_single(slice)));
			}
		}

		if let Some((echange, srwb)) = upto {
			diff.push((echange, srwb.finish()));
		}

		diff[start..].reverse();
	}

	// after
	// TODO right.len()
	let after = &left[(left.len() - trailing_equals)..];

	if !after.is_empty() {
		diff.push((Change::Same, after));
	}

	diff
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn same() {
		let slice = &["abc"];
		let out = diff(slice, slice);
		let expected: &[(Change, &[&str])] = &[(Change::Same, &["abc"])];
		assert_eq!(out, expected);
	}

	#[test]
	fn difference() {
		let out = diff(
			&["Hello", "This is some text"],
			&["Hello world", "This is some text", "and a new line"],
		);
		let expected: &[(Change, &[&str])] = &[
			(Change::Removed, &["Hello"]),
			(Change::New, &["Hello world"]),
			(Change::Same, &["This is some text"]),
			(Change::New, &["and a new line"]),
		];
		assert_eq!(out, expected);
	}
}
