pub mod base64 {
	/// ```rust
	/// use accoutrements::encode::base64::encode;
	/// assert_eq!(encode(b"Many hands make light work."), "TWFueSBoYW5kcyBtYWtlIGxpZ2h0IHdvcmsu");
	/// assert_eq!(encode(b""), "");
	/// assert_eq!(encode(b"M"), "TQ==");
	/// assert_eq!(encode(b"Ma"), "TWE=");
	/// assert_eq!(encode(b"Man"), "TWFu");
	/// assert_eq!(encode(b"Many"), "TWFueQ==");
	/// ```
	#[must_use]
	pub fn encode(input: &[u8]) -> String {
		static ALPHABET: &[u8] =
			b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

		let mut buf = String::new();
		let mut acc: u8 = 0;
		for (idx, byte) in input.iter().copied().enumerate() {
			let offset = idx % 3;
			// AAAAAAAABBBBBBBBCCCCCCCC idx
			// aaaaaabbbbbbccccccdddddd
			match offset {
				0 => {
					let key = byte & 0b1111_1100;
					buf.push(ALPHABET[(key >> 2) as usize] as char);
					acc = byte << 6;
				}
				1 => {
					let key = acc | (byte & 0b1111_0000) >> 2;
					buf.push(ALPHABET[(key >> 2) as usize] as char);
					acc = byte << 4;
				}
				2 => {
					let key = acc | (byte & 0b1100_0000) >> 4;
					buf.push(ALPHABET[(key >> 2) as usize] as char);
					acc = byte << 2;

					// let key = acc | (byte & 0b0000_0000) >> 8; implies key = acc;
					buf.push(ALPHABET[(acc >> 2) as usize] as char);
					acc = 0;
				}
				_ => unreachable!(),
			}
		}

		if !buf.len().is_multiple_of(4) {
			buf.push(ALPHABET[(acc >> 2) as usize] as char);
		}

		let padding = match buf.len() % 4 {
			2 => "==",
			3 => "=",
			_ => "",
		};
		buf.push_str(padding);

		buf
	}

	/// ```rust
	/// use accoutrements::encode::base64::decode;
	/// assert_eq!("Many hands make light work.", decode("TWFueSBoYW5kcyBtYWtlIGxpZ2h0IHdvcmsu"));
	/// assert_eq!("", decode(""));
	/// assert_eq!("M", decode("TQ=="));
	/// assert_eq!("Ma", decode("TWE="));
	/// assert_eq!("Man", decode("TWFu"));
	/// assert_eq!("Many", decode("TWFueQ=="));
	/// ```
	#[must_use]
	pub fn decode(r#in: &str) -> String {
		let mut buffer = String::with_capacity((r#in.len() / 4) * 3);
		let mut acc: u8 = 0;
		for (idx, byte) in r#in.bytes().enumerate() {
			let key: u8 = match byte {
				b'A'..=b'Z' => byte - b'A',
				b'a'..=b'z' => (byte - b'a') + 26,
				b'0'..=b'9' => (byte - b'0') + 52,
				b'+' => 62,
				b'/' => 63,
				b'=' => {
					break;
				}
				byte => {
					panic!("{byte}");
				}
			};
			let key = key << 2;
			match idx % 4 {
				0 => {
					acc = key;
				}
				1 => {
					let value = acc | (key >> 6);
					buffer.push(value as char);
					acc = key << 2;
				}
				2 => {
					let value = acc | (key >> 4);
					buffer.push(value as char);
					acc = key << 4;
				}
				3 => {
					let value = acc | (key >> 2);
					buffer.push(value as char);
					acc = key << 6;
				}
				_ => unreachable!(),
			}
		}
		buffer
	}
}
