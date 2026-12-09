#[derive(Default)]
pub struct Berg {
	pub buf: Vec<u8>,
	tail: u8,
	tail_bit_len: u8,
}

impl std::fmt::Debug for Berg {
	fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
		for byte in &self.buf {
			write!(fmt, "{byte:08b} ")?;
		}
		let tail_value = self.tail;
		let bits = &(self.tail_bit_len as usize);
		write!(fmt, "{tail_value:0bits$b}")?;
		Ok(())
	}
}

impl Berg {
	#[must_use]
	pub fn new() -> Self {
		Self::default()
	}

	pub fn push_one(&mut self) {
		if self.tail_bit_len == 7 {
			self.buf.push(0b1000_0000 | self.tail);
			self.tail_bit_len = 0;
			self.tail = 0;
		} else {
			self.tail |= 0b1 << self.tail_bit_len;
			self.tail_bit_len += 1;
		}
	}

	pub fn push_zero(&mut self) {
		if self.tail_bit_len == 7 {
			self.buf.push(self.tail);
			self.tail_bit_len = 0;
			self.tail = 0;
		} else {
			self.tail_bit_len += 1;
		}
	}

	/// least significant byte
	pub fn push_codeword_lsb(&mut self, word: &str) {
		for bit in word.bytes() {
			match bit {
				b'1' => {
					self.push_one();
				}
				b'0' => {
					self.push_zero();
				}
				b'_' => {}
				bit => {
					panic!("{bit:?}");
				}
			}
		}
	}

	/// machine order
	pub fn push_codeword_msb(&mut self, word: &str) {
		for bit in word.bytes().rev() {
			match bit {
				b'1' => {
					self.push_one();
				}
				b'0' => {
					self.push_zero();
				}
				b'_' => {}
				bit => {
					panic!("{bit:?}");
				}
			}
		}
	}

	#[must_use]
	pub fn into_buf_pad_zero(mut self) -> Vec<u8> {
		if self.tail_bit_len > 0 {
			self.buf.push(self.tail);
		}
		self.buf
	}

	pub fn push_u16_codeword(&mut self, word: U16Codeword) {
		let value = word.value;
		let bits: &usize = &(word.bit_len as usize);
		self.push_codeword_lsb(&format!("{value:0bits$b}"));
	}
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct U16Codeword {
	pub(crate) value: u16,
	pub(crate) bit_len: u16,
}

impl U16Codeword {
	#[must_use]
	pub fn new() -> Self {
		Self::default()
	}

	#[must_use]
	pub fn prepend_one(mut self) -> Self {
		self.value <<= 1;
		self.value |= 0b1;
		self.bit_len += 1;
		self
	}

	#[must_use]
	pub fn prepend_zero(mut self) -> Self {
		self.value <<= 1;
		self.bit_len += 1;
		self
	}

	#[must_use]
	pub fn push_one(mut self) -> Self {
		self.value |= 0b1 << self.bit_len;
		self.bit_len += 1;
		self
	}

	#[must_use]
	pub fn push_zero(mut self) -> Self {
		self.bit_len += 1;
		self
	}

	#[must_use]
	pub fn from_byte(value: u8) -> Self {
		Self {
			value: u16::from(value),
			bit_len: 8,
		}
	}

	#[must_use]
	pub fn from_len(value: u16, bit_len: u16) -> Self {
		Self { value, bit_len }
	}

	#[must_use]
	pub fn from_str(word: &str) -> Self {
		let mut n = Self::new();
		for bit in word.bytes().rev() {
			match bit {
				b'1' => {
					n = n.push_one();
				}
				b'0' => {
					n = n.push_zero();
				}
				b'_' => {}
				bit => {
					panic!("{bit:?}");
				}
			}
		}
		n
	}

	#[must_use]
	pub fn bit_len(&self) -> u16 {
		self.bit_len
	}
}

impl std::fmt::Debug for U16Codeword {
	fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
		let value = self.value;
		let bits = &(self.bit_len as usize);
		write!(fmt, "{value:0bits$b}")?;
		Ok(())
	}
}
