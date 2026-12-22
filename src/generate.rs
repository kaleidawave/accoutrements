#[derive(lahl::FromArgs, Debug)]
pub enum Request {
	Words(usize),
	Sentences(usize),
	Paragraphs(usize),
}

pub fn lorem_ipsum(request: Request) -> &'static str {
	static LOREM_IPSUM: &str = include_str!("../include/lorem_ipsum.txt");

	let (splitter, count) = match request {
		Request::Words(count) => (" ", count),
		Request::Sentences(count) => (".", count),
		Request::Paragraphs(count) => ("\n\n", count),
	};
	let Some(end) = LOREM_IPSUM.split(splitter).nth(count) else {
		return LOREM_IPSUM;
	};
	let amount = end.as_ptr() as usize - LOREM_IPSUM.as_ptr() as usize;
	let out = &LOREM_IPSUM[..amount];
	out.strip_suffix(['.', ',']).unwrap_or(out)
}
