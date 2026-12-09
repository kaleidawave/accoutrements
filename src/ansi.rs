use yansi::{Paint, Style};

/// TODO struct Args { foreground: Option<Colour>, background: Option<Colour>, bold: bool, italic: bool }
pub fn print_ansi<T: AsRef<str>>(text: T, args: impl Iterator<Item = T>) -> String {
	let mut style = Style::default();
	let mut debug = false;
	for arg in args {
		match arg.as_ref() {
			"red" => {
				style = style.red();
			}
			"blue" => {
				style = style.blue();
			}
			"cyan" => {
				style = style.cyan();
			}
			"green" => {
				style = style.green();
			}
			"magenta" => {
				style = style.magenta();
			}
			"white" => {
				style = style.white();
			}
			"yellow" => {
				style = style.yellow();
			}
			"black" => {
				style = style.black();
			}
			"on_red" => {
				style = style.on_red();
			}
			"on_grey" | "on_gray" => {
				style = style.on_bright_black();
			}
			"on_green" => {
				style = style.on_green();
			}
			"on_white" => {
				// TODO
				style = style.black();
				style = style.on_white();
			}
			"on_yellow" => {
				style = style.on_yellow();
			}
			"on_blue" => {
				style = style.on_blue();
			}
			"strike" => {
				style = style.strike();
			}
			"italic" => {
				style = style.italic();
			}
			"bold" => {
				style = style.bold();
			}
			"dim" | "grey" | "gray" => {
				style = style.dim();
			}
			// TODO parent
			"debug" => {
				debug = true;
			}
			style => {
				panic!("unknown style {style:?}");
			}
		}
	}

	let text: &str = text.as_ref();
	let text = text.paint(style).to_string();
	if debug {
		eprintln!("{text}");
	}
	let text = format!("{text:?}");
	// TODO lazy
	let text = text.strip_prefix('"').unwrap().strip_suffix('"').unwrap();
	text.to_owned()
}
