// For performance benchmarking only

static LOREM_IPSUM: &str = include_str!("../include/lorem_ipsum.txt");

fn main() {
	let algorithm = std::env::args().nth(1).expect("Expected algorithm");
	match algorithm.as_str() {
		"base64" => {
			use accoutrements::encode::base64;

			let encoded = std::hint::black_box(base64::encode(LOREM_IPSUM.as_bytes()));
			let out = std::hint::black_box(base64::decode(&encoded));
			debug_assert_eq!(out, LOREM_IPSUM);
		}
		"sha3" => {
			use accoutrements::hash::sha3_256;

			let hash = std::hint::black_box(sha3_256(LOREM_IPSUM.as_bytes()));
			debug_assert_eq!(&*hash.unwrap(), b"\xd1\x05\x75\x66\xd7\x25\xfe\xf3\x1c\x3c\xa6\xbd\x14\xd8\x17\x0a\x0c\x85\x18\xb6\xe7\xf9\x7c\xa9\x65\x48\x3a\x3e\x3f\x95\xc4\x96");
		}
		"wrap" => {
			use accoutrements::wrap::wrap;

			#[allow(unused)]
			let wrapped: Vec<_> = std::hint::black_box(wrap(LOREM_IPSUM, 32, false).collect());

			#[cfg(debug_assertions)]
			{
				for line in wrapped {
					assert!(line.len() <= 32, "{line:?} greater than 32 characters");
				}
			}
		}
		algorithm => {
			panic!("unknown algorithm {algorithm:?}");
		}
	}
}
