#![allow(
	clippy::unreadable_literal,
	clippy::many_single_char_names,
	clippy::tabs_in_doc_comments
)]

// TODO some functions could use `Wrapping` but `rotate_left` unstable + fine for now

/// The [`MD5` function](https://en.wikipedia.org/wiki/MD5)
///
/// ```rust
/// assert_eq!(md5(""), "d41d8cd98f00b204e9800998ecf8427e");
/// assert_eq!(md5("abc"), "900150983cd24fb0d6963f7d28e17f72");
/// assert_eq!(md5("The quick brown fox jumps over the lazy dog"), "9e107d9d372bb6826bd81d3542a419d6");
///
/// fn md5(on: &str) -> String {
/// 	to_hex(&*accoutrements::hash::md5(on.as_bytes()).unwrap())
/// }
///
/// fn to_hex(bytes: &[u8]) -> String {
/// 	use std::fmt::Write;
///
/// 	let mut buf = String::new();
/// 	for byte in bytes {
/// 		let _ = write!(&mut buf, "{byte:02x}");
/// 	}
/// 	buf
/// }
/// ```
pub fn md5(mut input: impl std::io::Read) -> std::io::Result<Box<[u8; 16]>> {
	#[rustfmt::skip]
	let s: [u32; 64] = [
		7, 12, 17, 22,  7, 12, 17, 22,  7, 12, 17, 22,  7, 12, 17, 22,
		5,  9, 14, 20,  5,  9, 14, 20,  5,  9, 14, 20,  5,  9, 14, 20,
		4, 11, 16, 23,  4, 11, 16, 23,  4, 11, 16, 23,  4, 11, 16, 23,
		6, 10, 15, 21,  6, 10, 15, 21,  6, 10, 15, 21,  6, 10, 15, 21,
	];

	// for i from 0 to 63 do
	// K[i] := floor(232 × abs(sin(i + 1)))
	// end for

	#[rustfmt::skip]
	let k: [u32; 64] = [
		0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee,
		0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
		0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be,
		0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
		0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa,
		0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
		0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
		0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
		0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c,
		0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
		0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05,
		0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
		0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039,
		0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
		0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1,
		0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
	];

	let mut a0: u32 = 0x67452301;
	let mut b0: u32 = 0xefcdab89;
	let mut c0: u32 = 0x98badcfe;
	let mut d0: u32 = 0x10325476;

	let mut total_read: usize = 0;
	let mut length_only_buffer = false;

	loop {
		let mut chunk: [u32; 16] = [0u32; 16];

		let last = if length_only_buffer {
			true
		} else {
			let mut inner = [0u8; 64];
			let mut read = input.read(&mut inner)?;
			total_read += read;
			let last = if read < 64 {
				inner[read] = 0b1000_0000;
				read += 1;
				// if read + 16 (length bytes) > 64
				if read > 56 {
					length_only_buffer = true;
					false
				} else {
					true
				}
			} else {
				false
			};

			for (byte, value) in chunk.iter_mut().zip(inner.as_chunks::<4>().0) {
				*byte = u32::from_le_bytes(*value);
			}

			last
		};

		if last {
			// write length
			let ml: u64 = total_read as u64 * 8;
			let [a, b, c, d, e, f, g, h] = ml.to_le_bytes();
			chunk[14] = u32::from_le_bytes([a, b, c, d]);
			chunk[15] = u32::from_le_bytes([e, f, g, h]);
		}

		let mut a: u32 = a0;
		let mut b: u32 = b0;
		let mut c: u32 = c0;
		let mut d: u32 = d0;

		for i in 0..64 {
			let (f, g) = match i {
				0..=15 => ((b & c) | (!b & d), i),
				16..=31 => ((d & b) | (!d & c), (5 * i + 1) % 16),
				32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
				_ => (c ^ (b | !d), (7 * i) % 16),
			};

			let mut temp = f;
			temp = temp.wrapping_add(a);
			temp = temp.wrapping_add(k[i]);
			temp = temp.wrapping_add(chunk[g]);
			let f = temp;
			a = d;
			d = c;
			c = b;
			b = b.wrapping_add(f.rotate_left(s[i]));
		}

		a0 = a0.wrapping_add(a);
		b0 = b0.wrapping_add(b);
		c0 = c0.wrapping_add(c);
		d0 = d0.wrapping_add(d);

		if last {
			break;
		}
	}

	let source: [u32; 4] = [a0, b0, c0, d0];
	let mut out = [0u8; 16];

	// TODO
	// ( 0 ≤ i ≤ 15): F := D xor (B and (C xor D))
	// (16 ≤ i ≤ 31): F := C xor (D and (B xor C))

	// Split the result array into mutable 4-byte chunks and zip with the u32s
	for (chunk, hi) in out.as_chunks_mut::<4>().0.iter_mut().zip(source.iter()) {
		chunk.copy_from_slice(&hi.to_le_bytes());
	}

	Ok(Box::new(out))
}

/// The [`SHA-1` function](https://en.wikipedia.org/wiki/SHA-1)
///
/// ```rust
/// assert_eq!(sha1(""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
/// assert_eq!(sha1("abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
/// assert_eq!(sha1("The quick brown fox jumps over the lazy dog"), "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12");
///
/// fn sha1(on: &str) -> String {
/// 	to_hex(&*accoutrements::hash::sha1_160(on.as_bytes()).unwrap())
/// }
///
/// fn to_hex(bytes: &[u8]) -> String {
/// 	use std::fmt::Write;
///
/// 	let mut buf = String::new();
/// 	for byte in bytes {
/// 		let _ = write!(&mut buf, "{byte:02x}");
/// 	}
/// 	buf
/// }
/// ```
pub fn sha1_160(mut input: impl std::io::Read) -> std::io::Result<Box<[u8; 20]>> {
	let mut h0: u32 = 0x67452301;
	let mut h1: u32 = 0xefcdab89;
	let mut h2: u32 = 0x98badcfe;
	let mut h3: u32 = 0x10325476;
	let mut h4: u32 = 0xc3d2e1f0;

	let mut total_read: usize = 0;

	let mut length_only_buffer = false;
	loop {
		let mut chunk: [u32; 80] = [0u32; 80];

		let last = if length_only_buffer {
			true
		} else {
			let mut inner = [0u8; 64];
			let mut read = input.read(&mut inner)?;
			total_read += read;
			let last = if read < 64 {
				inner[read] = 0b1000_0000;
				read += 1;
				if read > 56 {
					length_only_buffer = true;
					false
				} else {
					true
				}
			} else {
				false
			};

			for (byte, value) in chunk.iter_mut().zip(inner.as_chunks::<4>().0) {
				*byte = u32::from_be_bytes(*value);
			}

			last
		};

		if last {
			// write length
			let ml: u64 = total_read as u64 * 8;
			let [a, b, c, d, e, f, g, h] = ml.to_be_bytes();
			chunk[14] = u32::from_be_bytes([a, b, c, d]);
			chunk[15] = u32::from_be_bytes([e, f, g, h]);
		}

		// Message schedule: extend the sixteen 32-bit words into eighty 32-bit words:
		for i in 16..chunk.len() {
			let temp = chunk[i - 3] ^ chunk[i - 8] ^ chunk[i - 14] ^ chunk[i - 16];
			// Note 3: SHA-0 differs by not having this leftrotate.
			chunk[i] = u32::rotate_left(temp, 1);
		}

		let mut a: u32 = h0;
		let mut b: u32 = h1;
		let mut c: u32 = h2;
		let mut d: u32 = h3;
		let mut e: u32 = h4;

		for i in 0..chunk.len() {
			let (f, k) = match i {
				0..=19 => ((b & c) | (!b & d), 0x5A827999),
				20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
				40..=59 => (b & c | b & d | c & d, 0x8F1BBCDC),
				_ => (b ^ c ^ d, 0xCA62C1D6),
			};

			let temp = a.rotate_left(5);
			let temp = temp.wrapping_add(f);
			let temp = temp.wrapping_add(e);
			let temp = temp.wrapping_add(k);
			let temp = temp.wrapping_add(chunk[i]);

			e = d;
			d = c;
			c = b.rotate_left(30);
			b = a;
			a = temp;
		}

		h0 = h0.wrapping_add(a);
		h1 = h1.wrapping_add(b);
		h2 = h2.wrapping_add(c);
		h3 = h3.wrapping_add(d);
		h4 = h4.wrapping_add(e);

		if last {
			break;
		}
	}

	let source: [u32; 5] = [h0, h1, h2, h3, h4];
	let mut out = [0u8; 20];

	// Split the result array into mutable 4-byte chunks and zip with the u32s
	for (chunk, hi) in out.as_chunks_mut::<4>().0.iter_mut().zip(source.iter()) {
		chunk.copy_from_slice(&hi.to_be_bytes());
	}

	Ok(Box::new(out))
}

fn _to_hex(bytes: &[u8]) -> String {
	use std::fmt::Write;

	let mut buf = String::new();
	for byte in bytes {
		let _ = write!(&mut buf, "{byte:02x}");
	}
	buf
}

/// The [`SHA-2` function](https://en.wikipedia.org/wiki/SHA-2)
///
/// ```rust
/// assert_eq!(sha256(""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
/// assert_eq!(sha256("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
/// assert_eq!(sha256("The quick brown fox jumps over the lazy dog"), "d7a8fbb307d7809469ca9abcb0082e4f8d5651e46d3cdb762d02d0bf37c9e592");
///
/// fn sha256(on: &str) -> String {
/// 	to_hex(&*accoutrements::hash::sha2_256(on.as_bytes()).unwrap())
/// }
///
/// fn to_hex(bytes: &[u8]) -> String {
/// 	use std::fmt::Write;
///
/// 	let mut buf = String::new();
/// 	for byte in bytes {
/// 		let _ = write!(&mut buf, "{byte:02x}");
/// 	}
/// 	buf
/// }
/// ```
pub fn sha2_256(mut input: impl std::io::Read) -> std::io::Result<Box<[u8; 32]>> {
	let mut h0 = 0x6a09e667;
	let mut h1 = 0xbb67ae85;
	let mut h2 = 0x3c6ef372;
	let mut h3 = 0xa54ff53a;
	let mut h4 = 0x510e527f;
	let mut h5 = 0x9b05688c;
	let mut h6 = 0x1f83d9ab;
	let mut h7 = 0x5be0cd19;

	#[rustfmt::skip]
	let k: [u32; 64] = [
		0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
		0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
		0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
		0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
		0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
		0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
		0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
		0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
	];

	let mut total_read: usize = 0;

	let mut length_only_buffer = false;
	loop {
		let mut chunk: [u32; 64] = [0u32; 64];

		let last = if length_only_buffer {
			true
		} else {
			// 512 bits = 64 u8s, 16 u32s
			let mut inner = [0u8; 64];
			let mut read = input.read(&mut inner)?;
			total_read += read;
			let last = if read < 64 {
				inner[read] = 0b1000_0000;
				read += 1;
				if read > 56 {
					length_only_buffer = true;
					false
				} else {
					true
				}
			} else {
				false
			};

			for (byte, value) in chunk.iter_mut().zip(inner.as_chunks::<4>().0) {
				*byte = u32::from_be_bytes(*value);
			}

			last
		};

		if last {
			// write length
			let ml: u64 = total_read as u64 * 8;
			let [a, b, c, d, e, f, g, h] = ml.to_be_bytes();
			chunk[14] = u32::from_be_bytes([a, b, c, d]);
			chunk[15] = u32::from_be_bytes([e, f, g, h]);
		}

		for i in 16..chunk.len() {
			let s0 = (chunk[i - 15].rotate_right(7))
				^ (chunk[i - 15].rotate_right(18))
				^ (chunk[i - 15] >> 3);
			let s1 = (chunk[i - 2].rotate_right(17))
				^ (chunk[i - 2].rotate_right(19))
				^ (chunk[i - 2] >> 10);
			chunk[i] = chunk[i - 16]
				.wrapping_add(s0)
				.wrapping_add(chunk[i - 7])
				.wrapping_add(s1);
		}

		let mut a: u32 = h0;
		let mut b: u32 = h1;
		let mut c: u32 = h2;
		let mut d: u32 = h3;
		let mut e: u32 = h4;
		let mut f: u32 = h5;
		let mut g: u32 = h6;
		let mut h: u32 = h7;

		// Compression function main loop
		for i in 0..chunk.len() {
			let s1 = (e.rotate_right(6)) ^ (e.rotate_right(11)) ^ (e.rotate_right(25));
			let ch = (e & f) ^ ((!e) & g);
			let temp1 = h
				.wrapping_add(s1)
				.wrapping_add(ch)
				.wrapping_add(k[i])
				.wrapping_add(chunk[i]);
			let s0 = (a.rotate_right(2)) ^ (a.rotate_right(13)) ^ (a.rotate_right(22));
			let maj = (a & b) ^ (a & c) ^ (b & c);
			let temp2 = s0.wrapping_add(maj);

			h = g;
			g = f;
			f = e;
			e = d.wrapping_add(temp1);
			d = c;
			c = b;
			b = a;
			a = temp1.wrapping_add(temp2);
		}

		h0 = h0.wrapping_add(a);
		h1 = h1.wrapping_add(b);
		h2 = h2.wrapping_add(c);
		h3 = h3.wrapping_add(d);
		h4 = h4.wrapping_add(e);
		h5 = h5.wrapping_add(f);
		h6 = h6.wrapping_add(g);
		h7 = h7.wrapping_add(h);

		if last {
			break;
		}
	}

	let source: [u32; 8] = [h0, h1, h2, h3, h4, h5, h6, h7];
	let mut out = [0u8; 32];

	// Split the result array into mutable 4-byte chunks and zip with the u32s
	for (chunk, hi) in out.as_chunks_mut::<4>().0.iter_mut().zip(source.iter()) {
		chunk.copy_from_slice(&hi.to_be_bytes());
	}

	Ok(Box::new(out))
}

fn keccak<const B: usize>(
	mut input: impl std::io::Read,
	delimited_suffix: u8,
) -> std::io::Result<Box<[u8; B]>> {
	use std::array;

	fn keccak_f1600(state: &mut [u8; 200]) {
		let mut lanes = array::from_fn::<_, 5, _>(|x| {
			array::from_fn::<_, 5, _>(|y| {
				let idx = 8 * (x + (5 * y));
				u64::from_le_bytes(state[idx..][..8].try_into().unwrap())
			})
		});

		keccak_f1600_on_lanes(&mut lanes);

		for x in 0..5 {
			for y in 0..5 {
				let idx = 8 * (x + (5 * y));
				state[idx..][..8].copy_from_slice(&u64::to_le_bytes(lanes[x][y]));
			}
		}
	}

	fn keccak_f1600_on_lanes(lanes: &mut [[u64; 5]; 5]) {
		let mut r: u8 = 1;

		for _ in 0..24 {
			let c = array::from_fn::<_, 5, _>(|x| {
				lanes[x][0] ^ lanes[x][1] ^ lanes[x][2] ^ lanes[x][3] ^ lanes[x][4]
			});
			let d = array::from_fn::<_, 5, _>(|x| c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1));
			for x in 0..5 {
				for y in 0..5 {
					lanes[x][y] ^= d[x];
				}
			}

			// ρ and π
			let (mut x, mut y) = (1, 0);
			let mut current = lanes[x][y];
			for t in 0..24 {
				(x, y) = (y, (2 * x + 3 * y) % 5);
				(current, lanes[x][y]) = (lanes[x][y], current.rotate_left((t + 1) * (t + 2) / 2));
			}

			// x
			for y in 0..5 {
				// we allocate here as lanes is mutate in the process
				let t = array::from_fn::<_, 5, _>(|x| lanes[x][y]);
				for x in 0..5 {
					lanes[x][y] = t[x] ^ (!t[(x + 1) % 5] & t[(x + 2) % 5]);
				}
			}

			// ι
			// TODO tidy up
			for j in 0..7 {
				fn lfsr86540(lfsr: &mut u8) -> bool {
					let result = ((*lfsr) & 0x01) != 0;
					if (*lfsr & 0x80) != 0 {
						// Primitive polynomial over gf(2): x^8 + x^6 + x^5 + x^4 + 1
						*lfsr = (*lfsr << 1) ^ 0x71;
					} else {
						*lfsr <<= 1;
					}
					result
				}

				let bit_position: u8 = (1 << j) - 1; // (2^j) - 1

				if lfsr86540(&mut r) {
					lanes[0][0] ^= 1 << bit_position;
				}
			}
		}
	}

	let n: usize = B * 8;

	let capacity: usize = 2 * n;
	let rate: usize = 1600 - capacity;

	let mut state = [0u8; 200];
	let rate_in_bytes = rate / 8;

	let mut block_size;
	loop {
		let mut buf = vec![0u8; rate_in_bytes];

		let read = input.read(&mut buf)?;

		block_size = read.min(rate_in_bytes);
		for i in 0..block_size {
			state[i] ^= buf[i];
		}
		if block_size == rate_in_bytes {
			keccak_f1600(&mut state);
		} else {
			break;
		}
	}

	state[block_size] ^= delimited_suffix;

	if ((delimited_suffix & 0x80) != 0) && block_size == (rate_in_bytes - 1) {
		keccak_f1600(&mut state);
	}

	state[rate_in_bytes - 1] ^= 0x80;

	keccak_f1600(&mut state);

	let mut output_bytes: Box<[u8; B]> = Box::new([0u8; B]);

	let mut idx = 0;
	while idx < B {
		block_size = B.min(rate_in_bytes);
		output_bytes[idx..][..block_size].clone_from_slice(&state[0..block_size]);
		idx += block_size;
		if idx > B {
			keccak_f1600(&mut state);
		}
	}

	Ok(output_bytes)
}

/// ```rust
/// assert_eq!(
/// sha3(""),
/// "a7ffc6f8bf1ed76651c14756a061d662f580ff4de43b49fa82d80a4b80f8434a"
/// );
/// assert_eq!(
/// sha3("abc"),
/// "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"
/// );
/// assert_eq!(
/// sha3("The quick brown fox jumps over the lazy dog"),
/// "69070dda01975c8c120c3aada1b282394e7f032fa9cf32f4cb2259a0897dfc04"
/// );
///
/// fn sha3(on: &str) -> String {
/// to_hex(&*accoutrements::hash::sha3_256(on.as_bytes()).unwrap())
/// }
///
/// fn to_hex(bytes: &[u8]) -> String {
/// use std::fmt::Write;
///
/// let mut buf = String::new();
/// for byte in bytes {
/// let _ = write!(&mut buf, "{byte:02x}");
/// }
/// buf
/// }
/// ```
pub fn sha3_256(input: impl std::io::Read) -> std::io::Result<Box<[u8; 32]>> {
	keccak::<32>(input, 0x06)
}
