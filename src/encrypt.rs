pub mod xor {
	use std::io::{Read, Result, Write};

	pub struct Encoder<'a, W> {
		writer: W,
		key: &'a [u8],
		idx: usize,
	}

	impl<'a, W> Encoder<'a, W> {
		pub fn new(key: &'a [u8], writer: W) -> Self {
			Self {
				key,
				writer,
				idx: 0,
			}
		}

		pub fn finish(self) -> W {
			self.writer
		}
	}

	impl<W: Write> Write for Encoder<'_, W> {
		fn write(&mut self, buf: &[u8]) -> Result<usize> {
			let mut buf = buf.to_vec();
			for byte in &mut buf {
				*byte ^= self.key[self.idx];
				self.idx = (self.idx + 1) % self.key.len();
			}
			self.writer.write_all(&buf)?;
			Ok(buf.len())
		}

		fn flush(&mut self) -> Result<()> {
			self.writer.flush()
		}
	}

	pub struct Decoder<'a, R> {
		reader: R,
		key: &'a [u8],
	}

	impl<'a, R> Decoder<'a, R> {
		pub fn new(key: &'a [u8], reader: R) -> Self {
			Self { reader, key }
		}

		pub fn finish(self) -> R {
			self.reader
		}
	}

	impl<W: Read> Read for Decoder<'_, W> {
		fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
			let read = self.reader.read(buf)?;
			for (idx, byte) in buf[..read].iter_mut().enumerate() {
				*byte ^= self.key[idx % self.key.len()];
			}
			Ok(read)
		}
	}
}
