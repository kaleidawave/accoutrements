use std::io::{self, IsTerminal};

/// TODO clipboard
#[derive(Debug)]
pub struct FileSelfOrStdin(pub String);

impl lahl::FromArgs for FileSelfOrStdin {
	fn information() -> lahl::Parameter<'static> {
		// TODO
		lahl::Parameter::Unit
	}

	fn from_args_instep(args: &mut lahl::Arguments) -> Result<Self, lahl::BaseError> {
		let arg = args.next_arg2::<Self>()?;
		let value = if let Some(content) = arg
			&& content != "stdin"
		{
			if std::path::Path::new(&content).exists() {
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
