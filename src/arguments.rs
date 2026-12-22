use std::io::{self, IsTerminal};

#[derive(Debug)]
pub struct FileSelfOrStdin(pub String);

impl lahl::FromArgs for FileSelfOrStdin {
	fn information() -> lahl::Parameter<'static> {
		// TODO
		lahl::Parameter::Unit
	}

	fn from_args_instep(args: &mut lahl::Arguments) -> Result<Self, lahl::BaseError> {
		// TODO map help through
		let arg = Option::<String>::from_args_instep(args)?;
		let value = if let Some(content) = arg
			&& content != "stdin"
		{
			if content == "clipboard" {
				crate::clipboard::get().unwrap()
			} else if std::path::Path::new(&content).exists() {
				std::fs::read_to_string(&content).unwrap()
			} else {
				content
			}
		} else {
			let stdin = io::stdin();
			assert!(!stdin.is_terminal());
			io::read_to_string(stdin).unwrap()
		};
		Ok(Self(value))
	}
}

#[derive(Debug)]
pub enum FileStdoutStderrOrClipboard {
	File(std::path::PathBuf),
	Clipboard,
	Stdout,
	Stderr,
}

impl lahl::FromArgs for FileStdoutStderrOrClipboard {
	fn information() -> lahl::Parameter<'static> {
		// TODO
		lahl::Parameter::Unit
	}

	fn from_args_instep(args: &mut lahl::Arguments) -> Result<Self, lahl::BaseError> {
		let arg: String = String::from_args_instep(args)?;
		match arg.as_str() {
			"clipboard" => Ok(Self::Clipboard),
			"stdout" => Ok(Self::Stdout),
			"stderr" => Ok(Self::Stderr),
			_ => Ok(Self::File(std::path::PathBuf::from(arg))),
		}
	}
}
