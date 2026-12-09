pub fn get() -> Result<String, arboard::Error> {
	arboard::Clipboard::new()?.get_text()
}

pub fn set(text: &str) -> Result<(), arboard::Error> {
	arboard::Clipboard::new()?.set_text(text)
}
