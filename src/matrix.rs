/// Two dimensional array
pub struct Vec2<T> {
	len: [usize; 2],
	data: Vec<T>,
}

impl<T> Vec2<T> {
	#[inline]
	pub fn new(value: T, len: [usize; 2]) -> Self
	where
		T: Clone,
	{
		Vec2 {
			len,
			data: vec![value; len[0] * len[1]],
		}
	}

	#[inline]
	pub fn len(&self) -> [usize; 2] {
		self.len
	}

	#[inline]
	pub fn get(&self, index: [usize; 2]) -> &T {
		debug_assert!(index[0] < self.len[0], "{} < {}", index[0], self.len[0]);
		debug_assert!(index[1] < self.len[1], "{} < {}", index[1], self.len[1]);
		&self.data[index[0] * self.len[1] + index[1]]
	}

	#[inline]
	pub fn get_checked(&self, index: [usize; 2]) -> Option<&T> {
		if index[0] < self.len[0] && index[1] < self.len[1] {
			Some(&self.data[index[0] * self.len[1] + index[1]])
		} else {
			None
		}
	}

	#[inline]
	pub fn set(&mut self, index: [usize; 2], value: T) {
		debug_assert!(index[0] < self.len[0], "{} < {}", index[0], self.len[0]);
		debug_assert!(index[1] < self.len[1], "{} < {}", index[1], self.len[1]);
		self.data[index[0] * self.len[1] + index[1]] = value;
	}
}
