use super::order::OrderFirst;
use super::words::{Berg, U16Codeword};

// Endianness is little-endian. Bit 0 is the least significant bit in a byte.[5]
#[must_use]
pub fn no_compression_chunk(on: &[u8]) -> Vec<u8> {
	let mut buf = Berg::new();
	buf.push_codeword_msb("1");
	buf.push_codeword_msb("00");
	// Add padding here
	buf.push_codeword_msb("00000");
	let len: u16 = u16::try_from(on.len()).unwrap();
	let nlen: u16 = !len;
	buf.buf.extend_from_slice(&len.to_le_bytes());
	buf.buf.extend_from_slice(&nlen.to_le_bytes());
	buf.buf.extend_from_slice(on);
	buf.into_buf_pad_zero()
}

#[must_use]
pub fn fixed_chunk(on: &[lz77::Section]) -> Vec<u8> {
	fn encode_static_tree(buf: &mut Berg, from: &[lz77::Section]) {
		for section in from {
			match section {
				lz77::Section::Slice(bytes) => {
					for byte in *bytes {
						if let 0..=143 = byte {
							// TODO will this cap out at 1011_1111?
							// let byte = reverse(byte + 0b0011_0000); // TODO is there a way to collapse this. Or can we use a map
							let byte = byte + 0b0011_0000; // TODO is there a way to collapse this. Or can we use a map
							buf.push_codeword_lsb(&format!("{byte:08b}"));
						} else {
							todo!();
						}
					}
				}
				lz77::Section::Reference { length, distance } => {
					/// 7-bit wide code
					fn push_7code(buf: &mut Berg, code: u8) {
						buf.push_codeword_lsb(&format!("{code:07b}"));
					}

					/// 5-bit wide code
					fn push_code(buf: &mut Berg, code: u8) {
						buf.push_codeword_lsb(&format!("{code:05b}"));
					}

					fn push_extra(buf: &mut Berg, extra: u16, bits: u8) {
						let bits: &usize = &(bits as usize);
						buf.push_codeword_msb(&format!("{extra:0bits$b}"));
					}

					// length is between by 3..258
					// TODO abstract
					match length {
						0..=7 => {
							// special case
							push_7code(buf, *length + 1);
						}
						8..=9 => {
							push_7code(buf, 8 + 1);
							push_extra(buf, u16::from(*length) - 8, 1);
						}
						10..=11 => {
							push_7code(buf, 10 + 1);
							push_extra(buf, u16::from(*length) - 10, 1);
						}
						length => {
							todo!("{length:?}");
						}
					}

					// distance is between 1.. . add 1
					// Distance codes 0-31 are represented by (fixed-length) 5-bitcodes
					// TODO abstract
					match distance {
						0..=3 => {
							// special case
							push_code(buf, *distance as u8);
						}
						4..=5 => {
							push_code(buf, 4);
							push_extra(buf, *distance - 4, 1);
						}
						6..=7 => {
							push_code(buf, 5);
							push_extra(buf, *distance - 6, 1);
						}
						8..=11 => {
							push_code(buf, 6);
							push_extra(buf, *distance - 8, 2);
						}
						12..=15 => {
							push_code(buf, 7);
							push_extra(buf, *distance - 12, 2);
						}
						16..=23 => {
							push_code(buf, 8);
							push_extra(buf, *distance - 16, 3);
						}
						_distance => {
							todo!("use abstraction to do this better");
						}
					}
				}
			}
		}
		buf.push_codeword_lsb("000_000");
	}

	let mut buf = Berg::new();
	buf.push_codeword_msb("1");
	buf.push_codeword_msb("01");
	encode_static_tree(&mut buf, on);
	buf.into_buf_pad_zero()
}

pub fn dynamic_chunk(on: &[lz77::Section]) -> Vec<u8> {
	use huffman::{HuffmanTree, build_huffman_tree, build_huffman_tree_from_frequencies};

	// TODO section
	#[derive(PartialEq, Eq, Copy, Clone, Debug, Ord, PartialOrd)]
	struct Code(u16);

	impl Code {
		pub const END_OF_BLOCK: Self = Self(256);
	}

	enum CodeIterPart<T: Iterator<Item = Code>> {
		Code(Code),
		Run(T),
	}

	impl<T: Iterator<Item = Code>> Iterator for CodeIterPart<T> {
		type Item = Code;

		fn next(&mut self) -> Option<Self::Item> {
			match self {
				Self::Code(code) => Some(*code),
				Self::Run(run) => run.next(),
			}
		}
	}

	let lit_len_tree = {
		fn extract_parts(part: &lz77::Section) -> CodeIterPart<impl Iterator<Item = Code>> {
			match part {
				lz77::Section::Slice(slice) => {
					CodeIterPart::Run(slice.iter().copied().map(|byte| Code(u16::from(byte))))
				}
				lz77::Section::Reference {
					length,
					distance: _,
				} => {
					let code: u16 = match length {
						0 => 257,
						1 => 258,
						2 => 259,
						3 => 260,
						4 => 261,
						5 => 262,
						6 => 263,
						7 => 264,
						8 | 9 => 265,
						10 | 11 => 266,
						12 | 13 => 267,
						14 | 15 => 268,
						16..=19 => 269,
						20..=23 => 270,
						24..=27 => 271,
						28..=31 => 272,
						32..=39 => 273,
						40..=47 => 274,
						48..=55 => 275,
						56..=63 => 276,
						64..=79 => 277,
						80..=95 => 278,
						96..=111 => 279,
						112..=127 => 280,
						128..=159 => 281,
						160..=191 => 282,
						192..=223 => 283,
						224..=254 => 284,
						255 => 285,
					};
					CodeIterPart::Code(Code(code))
				}
			}
		}

		let lit_len_codes = on
			.iter()
			.flat_map::<CodeIterPart<_>, _>(extract_parts)
			// include end of block
			.chain(std::iter::once(Code::END_OF_BLOCK));

		build_huffman_tree(lit_len_codes)
	};

	fn compile_huffman_tree<T: Ord + std::fmt::Debug>(
		tree: &HuffmanTree<T>,
	) -> Vec<(&T, U16Codeword)> {
		use crate::order::OrderFirst;

		fn get_lengths<'a, T: Ord>(
			tree: &'a HuffmanTree<T>,
			depth: u16,
			values: &mut Vec<OrderFirst<u16, &'a T>>,
		) {
			match tree {
				HuffmanTree::Pair { left, right, .. } => {
					get_lengths(left, depth + 1, values);
					get_lengths(right, depth + 1, values);
				}
				HuffmanTree::Leaf { item, .. } => {
					values.push(OrderFirst(depth, item));
				}
			}
		}

		// TODO why does `BinaryHeap` not work here?
		// let mut map: BinaryHeap<_> = BinaryHeap::new();
		let mut map: Vec<_> = Vec::new();
		get_lengths(tree, 0, &mut map);
		map.sort_unstable();

		make_codes(map.as_slice())
	}

	fn get_codes_sorted<T: Ord + std::fmt::Debug>(tree: &HuffmanTree<T>) -> Vec<&T> {
		fn get_lengths<'a, T: Ord>(tree: &'a HuffmanTree<T>, values: &mut Vec<&'a T>) {
			match tree {
				HuffmanTree::Pair { left, right, .. } => {
					get_lengths(left, values);
					get_lengths(right, values);
				}
				HuffmanTree::Leaf { item, .. } => {
					values.push(item);
				}
			}
		}

		let mut lengths = Vec::new();
		get_lengths(tree, &mut lengths);
		lengths.sort_unstable();
		lengths
	}

	// This is for the Code -> Codeword
	let code_encodings = compile_huffman_tree(&lit_len_tree);
	let codes = get_codes_sorted(&lit_len_tree);

	fn produce_tree_thing(
		codes: &[&Code],
		code_encodings: &[(&Code, U16Codeword)],
		// technically could be U7Codeword
		mut cb: impl FnMut(u8, u8),
	) {
		let mut last = 0;
		for code in codes {
			let raw = code.0;
			let mut since_last = raw - last;
			while since_last > 0 {
				match since_last {
					0..3 => {
						cb(0, 0); //, U16Codeword::new());
						since_last -= 1;
					}
					3..=10 => {
						let extra = since_last as u8 - 3;
						cb(17, extra); //, U16Codeword::from_len(extra, 3));
						since_last = 0;
					}
					11.. => {
						let extra = (since_last - 11).min(0b111_1111) as u8;
						cb(18, extra); //, U16Codeword::from_len(extra, 7));
						since_last = since_last.saturating_sub(138);
					}
				}
			}
			let len = code_encodings
				.iter()
				.find_map(|(value, word)| (value == code).then_some(word.bit_len()))
				.unwrap();
			cb(len as u8, 0); //, U16Codeword::new());
			last = raw + 1;
		}

		// TODO other codes
		debug_assert!(last > 256);
	}

	let mut code_lengths: [u8; 19] = [0; 19];

	produce_tree_thing(&codes, &code_encodings, |code, _extra| {
		code_lengths[code as usize] += 1;
	});

	let code_length_frequencies: Vec<(usize, usize)> = code_lengths
		.iter()
		.enumerate()
		.filter_map(|(idx, count)| (*count > 0).then_some((idx, *count as usize)))
		.collect();

	let code_length_tree = build_huffman_tree_from_frequencies(code_length_frequencies);
	let code_length_encodings = compile_huffman_tree(&code_length_tree);

	let mut buf = Berg::new();
	{
		buf.push_codeword_msb("1");
		buf.push_codeword_msb("10");
	}

	let order_of_code_lengths: &[usize] = &[
		16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
	];

	let last_width = {
		let mut last_width = 0;
		for (order_idx, idx) in order_of_code_lengths.iter().enumerate() {
			if code_length_encodings
				.iter()
				.find_map(|(code, value)| (*code == idx).then_some(value.bit_len() as u8))
				.is_some()
			{
				last_width = order_idx;
			}
		}
		last_width + 1
	};

	// hlit + hdist + hclen
	{
		let hlit = 0u16.saturating_sub(257);
		let hdist = 0;
		let hclen = last_width.saturating_sub(4);

		// 5 Bits: HLIT, count of Literal/Length codes - 257 (257 - 286)
		buf.push_codeword_msb(&format!("{hlit:05b}"));
		// 5 Bits: HDIST, count of Distance codes - 1        (1 - 32)
		buf.push_codeword_msb(&format!("{hdist:05b}"));
		// 4 Bits: HCLEN, count of Code Length codes - 4     (4 - 19)
		buf.push_codeword_msb(&format!("{hclen:04b}"));
	}

	{
		for order in order_of_code_lengths.iter().take(last_width) {
			// TODO similar to above
			let count: u8 = code_length_encodings
				.iter()
				.find_map(|(code, value)| (*code == order).then_some(value.bit_len() as u8))
				.unwrap_or_default();
			debug_assert!(count < 7);
			buf.push_codeword_msb(&format!("{count:03b}"));
		}
	}

	produce_tree_thing(&codes, &code_encodings, |code, extra| {
		let word = code_length_encodings
			.iter()
			.find_map(|(key, value)| (code as usize == **key).then_some(*value))
			.unwrap();
		buf.push_u16_codeword(word);

		match code {
			0..=15 => {}
			16 => {
				todo!()
			}
			17 => {
				buf.push_codeword_msb(&format!("{extra:03b}"));
			}
			18 => {
				buf.push_codeword_msb(&format!("{extra:07b}"));
			}
			code => {
				unreachable!("{code:?}");
			}
		}
	});

	// code lengths for distance alphabet (one code, length 0)
	buf.push_codeword_lsb("00");

	// TODO
	{
		// TODO not `Code`
		// let dist_tree = {
		// 	let dist_codes = on.iter().filter_map(|part| -> Option<Code> {
		// 		match part {
		// 			lz77::Section::Slice(slice) => None,
		// 			lz77::Section::Reference { length: _, distance } => {
		// 				todo!("get_section_distance_code");
		// 			}
		// 		}
		// 	});
		// 	// One distance code of zero bits means that there are no distance codes used at all (the data is all literals)
		// 	if dist_codes.clone().any(|_| true) {
		// 		super::huffman::build_huffman_tree(dist_codes)
		// 	} else {
		// 		super::huffman::HuffmanTree::Leaf {
		// 			item: Code(0),
		// 			freq: 1
		// 		}
		// 	}
		// };
	}

	for section in on {
		match section {
			lz77::Section::Slice(slice) => {
				for byte in slice.iter().copied() {
					let word = code_encodings
						.iter()
						.find_map(|(value, word)| {
							(**value == Code(u16::from(byte))).then_some(*word)
						})
						.unwrap();
					buf.push_u16_codeword(word);
				}
			}
			lz77::Section::Reference {
				length: _,
				distance: _,
			} => {
				todo!();
			}
		}
	}

	// Last
	{
		let word = code_encodings
			.iter()
			.find_map(|(value, word)| (**value == Code::END_OF_BLOCK).then_some(*word))
			.unwrap();
		buf.push_u16_codeword(word);
	}

	buf.into_buf_pad_zero()
}

/// From the specification. A few improvements could be made
fn make_codes<'a, T>(len_seq: &[OrderFirst<u16, &'a T>]) -> Vec<(&'a T, U16Codeword)> {
	const MAX_BITS: usize = 15;

	// 1)
	let mut bl_count: [u8; MAX_BITS] = [0; MAX_BITS];
	let mut max_bits: u16 = 0;
	for OrderFirst(len, _) in len_seq {
		bl_count[*len as usize] += 1;
		max_bits = max_bits.max(*len);
	}

	// 2)
	let mut code: u16 = 0;
	// TODO we could preallocate etc
	let mut next_code: Vec<u16> = Vec::new();
	// 0..max_bits
	for bits in 1..=max_bits {
		code = (code + u16::from(bl_count[bits as usize - 1])) << 1;
		next_code.push(code);
	}

	// 3)
	let mut codes = Vec::new();
	for OrderFirst(len, value) in len_seq {
		let len_idx = *len as usize - 1;
		let code = U16Codeword::from_len(next_code[len_idx], *len);
		codes.push((*value, code));
		next_code[len_idx] += 1;
	}
	codes
}

// A match length code will always be followed by a distance code. Based on the distance
// code read, further "extra" bits may be read in order to produce the final distance.
// The distance tree contains space for 32 symbols:
// 288 symbols. Looking at u9/u16
#[allow(unused)]
enum Section {
	// 0..255
	Byte(u8),
	// 256
	EndOfBlock,
	// 257–285: combined with extra-bits, a match length of 3–258 bytes.
	MatchLength(u8),
	// 286, 287 are not used and are **illegal**
}

pub mod lz77 {
	/// TODO not sure if this structure is defined in lz77
	#[derive(Debug)]
	pub enum Section<'a> {
		Slice(&'a [u8]),
		Reference {
			/// shifted between 3-258
			length: u8,
			/// backwards distance.
			/// 15 bits shifted to be between 1..32,768
			distance: u16,
		},
	}

	impl Section<'_> {
		#[must_use]
		pub fn new_backreference(length: usize, distance: usize) -> Self {
			Self::Reference {
				length: u8::try_from(length - 3).unwrap(),
				distance: u16::try_from(distance - 1).unwrap(),
			}
		}
	}

	#[must_use]
	pub fn encode(on: &[u8]) -> Vec<Section<'_>> {
		let min_size = 3;
		let mut sections = Vec::new();
		let mut idx = min_size;
		let mut start = 0;
		let last = on.len().saturating_sub(min_size);
		while idx < last {
			let (prev, next) = on.split_at(idx);
			let matcher = &next[..min_size];

			let mut jdx = 0;
			let mut max_len = 0;
			let mut idx_of_max = 0;

			while jdx < prev.len() {
				let after = &prev[jdx..];
				if after.starts_with(matcher) {
					fn prefix_len(lhs: &[u8], rhs: &[u8], offset: usize) -> usize {
						let mut idx = offset;
						while idx < lhs.len() && idx < rhs.len() {
							if lhs[idx] != rhs[idx] {
								break;
							}
							idx += 1;
						}
						idx
					}

					let len = prefix_len(after, next, min_size);
					if len >= max_len {
						idx_of_max = jdx;
						max_len = len;
					}
					jdx += len;
				} else {
					jdx += 1;
				}
			}

			if max_len >= min_size {
				if start != idx {
					sections.push(Section::Slice(&on[start..idx]));
				}
				sections.push(Section::new_backreference(max_len, idx - idx_of_max));
				idx += max_len;
				start = idx;
			} else {
				idx += 1;
			}
		}

		let left = &on[start..];
		if !left.is_empty() {
			sections.push(Section::Slice(left));
		}

		sections
	}

	#[must_use]
	pub fn decode(from: &[Section<'_>]) -> Vec<u8> {
		let mut buf = Vec::new();
		for part in from {
			match part {
				Section::Slice(chunk) => {
					buf.extend_from_slice(chunk);
				}
				Section::Reference { length, distance } => {
					// TODO https://doc.rust-lang.org/stable/std/vec/struct.Vec.html#method.extend_from_within

					// perform unshifting (length is shifted as 0-2 values wasteful)
					let length = *length as usize + 3;
					let distance = *distance as usize + 1;

					if distance < length {
						// TODO wip
						let mut seen = distance;
						let after = &buf[buf.len() - distance..];
						let chunk = &after[..length.min(after.len())];
						let chunk = chunk.to_owned();
						while seen < length {
							buf.extend_from_slice(&chunk);
							seen += chunk.len();
						}
					} else {
						let after = &buf[buf.len() - distance..];
						let chunk = &after[..length];
						// have to clone to add back into itself. maybe faster method?
						// extend from within
						let chunk = chunk.to_owned();
						buf.extend_from_slice(&chunk);
					}
				}
			}
		}
		buf
	}
}

pub mod huffman {
	use std::cmp::Reverse;
	use std::cmp::{Ord, Ordering, PartialOrd};
	use std::collections::BinaryHeap;

	#[derive(Debug, PartialEq, Eq)]
	pub enum HuffmanTree<T> {
		Pair {
			// stored
			freq: usize,
			left: Box<HuffmanTree<T>>,
			right: Box<HuffmanTree<T>>,
		},
		Leaf {
			item: T,
			freq: usize,
		},
	}

	impl<T> HuffmanTree<T> {
		fn freq(&self) -> usize {
			match self {
				Self::Pair { freq, .. } | Self::Leaf { freq, .. } => *freq,
			}
		}
	}

	impl<T: PartialEq + Eq> Ord for HuffmanTree<T> {
		fn cmp(&self, other: &Self) -> Ordering {
			self.freq().cmp(&other.freq())
		}
	}

	impl<T: PartialEq + Eq> PartialOrd for HuffmanTree<T> {
		fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
			Some(self.cmp(other))
			// self.freq().partial_cmp(&other.freq())
		}
	}

	// generates a "prefix-free binary code" https://en.wikipedia.org/wiki/Prefix_code
	// https://en.wikipedia.org/wiki/Huffman_coding
	pub fn build_huffman_tree<T>(under: impl Iterator<Item = T>) -> HuffmanTree<T>
	where
		T: Eq + PartialEq,
	{
		let mut freq = Vec::<(T, usize)>::new();
		for part in under {
			if let Some(idx) = freq.iter().position(|pair| pair.0 == part) {
				freq[idx].1 += 1;
			} else {
				freq.push((part, 1));
			}
		}
		build_huffman_tree_from_frequencies(freq)
	}

	#[must_use]
	pub fn build_huffman_tree_from_frequencies<T>(freq: Vec<(T, usize)>) -> HuffmanTree<T>
	where
		T: Eq + PartialEq,
	{
		let mut heap: BinaryHeap<Reverse<HuffmanTree<T>>> = BinaryHeap::new();

		for (item, freq) in freq {
			heap.push(Reverse(HuffmanTree::Leaf { item, freq }));
		}

		while heap.len() > 2 {
			let left = heap.pop().unwrap().0;
			let right = heap.pop().unwrap().0;
			let tree = HuffmanTree::Pair {
				freq: left.freq() + right.freq(),
				left: Box::new(left),
				right: Box::new(right),
			};
			heap.push(Reverse(tree));
		}

		let left = heap.pop().unwrap().0;
		if let Some(right) = heap.pop() {
			let right = right.0;
			HuffmanTree::Pair {
				freq: left.freq() + right.freq(),
				left: Box::new(left),
				right: Box::new(right),
			}
		} else {
			left
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn try_deflate(bytes: &[u8]) -> String {
		use std::io::Read;

		let mut deflater = flate2::read::DeflateDecoder::new(bytes);
		let mut s = Vec::new();
		deflater.read_to_end(&mut s).unwrap();
		String::from_utf8_lossy(&s).into_owned()
	}

	fn to_lz77(text: &str) -> Vec<lz77::Section<'_>> {
		vec![lz77::Section::Slice(text.as_bytes())]
	}

	#[test]
	fn no_compression() {
		let source = "hello world";
		assert_eq!(
			try_deflate(&no_compression_chunk(source.as_bytes())),
			source
		);
	}

	#[test]
	fn fixed() {
		let source = "hello world";
		assert_eq!(try_deflate(&fixed_chunk(&to_lz77(source))), source);
	}

	#[test]
	fn dynamic() {
		let source = "hello world";
		assert_eq!(try_deflate(&dynamic_chunk(&to_lz77(source))), source);
	}
}
