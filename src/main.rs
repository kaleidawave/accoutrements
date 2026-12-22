use std::fs::File;
use std::io::BufReader;
use std::io::Read;
use std::io::{self, IsTerminal, read_to_string};

use accoutrements::arguments::{FileSelfOrStdin, FileStdoutStderrOrClipboard};

use lahl::FromArgs;
use std::path::PathBuf;

/// A collection of tools
#[derive(FromArgs, Debug)]
pub enum Accoutrements {
	Env,
	#[lahl(alias = "pwd")]
	PrintWorkingDirectory,
	// Strings
	/// Split
	Split {
		#[lahl(positional)]
		content: FileSelfOrStdin,
		/// defaults to `---`
		splitter: Option<String>,
		/// the nth slice
		nth: usize,
	},
	/// Slice string by start and end (byte-range)
	Slice {
		#[lahl(positional)]
		content: FileSelfOrStdin,
		#[lahl(alias = "--from")]
		start: usize,
		#[lahl(alias = "--to")]
		end: usize,
	},
	/// Slice string by start and end
	ChangeCase {
		#[lahl(positional)]
		to: Case,
		#[lahl(positional)]
		under: FileSelfOrStdin,
	},
	/// Frequency
	Frequency {
		#[lahl(positional)]
		path: PathBuf,
		chars: bool,
		merge: bool,
		skip_non_alphabetic: bool,
		after: Option<String>,
	},
	/// TODO ...?
	Debug(PathBuf),

	Wrap {
		#[lahl(positional)]
		input: FileSelfOrStdin,
		limit: usize,
		// if true breaks after the line overflows. aka not hard
		soft: bool,
	},

	// TODO could we have more than one input?
	Columns {
		#[lahl(positional)]
		input1: FileSelfOrStdin,
		#[lahl(positional)]
		input2: FileSelfOrStdin,
		divider: Option<String>,
	},

	ListenTCP {
		port: Option<String>,
	},

	// Files
	/// Present a path
	Show(PathBuf),
	/// Creates folders
	#[lahl(alias = "move")]
	Move(PathBuf, PathBuf),

	MakeSymlink {
		reference: PathBuf,
		r#in: PathBuf,
	},

	/// fails if two file contents are not equal
	Equal {
		#[lahl(positional)]
		path1: PathBuf,
		#[lahl(positional)]
		path2: PathBuf,
	},

	FromEditor,

	Difference {
		#[lahl(positional)]
		path1: PathBuf,
		#[lahl(positional)]
		path2: PathBuf,
	},

	/// A key-path store of paths
	#[lahl(alias = "pa")]
	PathAlias(PathAlias),

	/// A key-path store containing status of directories
	Status(Status),

	IsTTY,

	// Interactive
	/// Interactivly generate `out` by line-by-line based on lines of `in`
	Port {
		/// input/reference buffer
		#[lahl(positional)]
		r#in: PathBuf,
		/// can be the same as `in` if you want
		#[lahl(positional)]
		out: PathBuf,
	},

	/// Change `path`.
	Replace {
		#[lahl(positional)]
		path: PathBuf,
		/// `abc -> 123` and `123 -> abc`
		swap: Option<(String, String)>,
		// skip_confirm: bool,
	},
	/// Transform
	Transform {
		#[lahl(positional)]
		input: FileSelfOrStdin,
	},

	// Clipboard
	/// Pushes to clipboard
	Copy(FileSelfOrStdin),
	/// Get from clipboard
	Paste,

	// FS
	/// Create a file, do nothing if the path is taken
	CreateIfNotExists {
		#[lahl(positional)]
		path: PathBuf,
		/// Copy from this file if `path` does not exist
		template: Option<PathBuf>,
	},

	/// Moves all files out of the folder and deletes
	Expand(PathBuf),

	ChangeCRLF(PathBuf),

	Swap {
		#[lahl(positional)]
		path1: PathBuf,
		#[lahl(positional)]
		path2: PathBuf,
	},

	/// Delete but move to bin
	#[lahl(alias = "trash")]
	Bin(PathBuf),

	/// WIP
	Write(FileStdoutStderrOrClipboard, String),
	/// WIP
	Exists(PathBuf),

	/// Size of file
	/// TODO assert < etc
	SizeOf {
		#[lahl(positional)]
		pattern: String,
	},

	// pick (non-empty) line from a file
	ChooseLine(PathBuf),

	Sleep {
		#[lahl(positional)]
		seconds: usize,
	},

	// Transforms
	Zlib(PathBuf),
	EscapeHTML(Option<String>),

	Hash {
		#[lahl(positional)]
		input: FileSelfOrStdin,
		#[lahl(positional)]
		algorithm: HashAlgorithm,
	},

	// Generation
	/// Print ANSI text
	ANSI {
		/// The text to print
		#[lahl(positional)]
		text: String,
		/// Argument TODO
		#[lahl(positional)]
		args: lahl::Bucket,
	},

	ListASCII {
		from: Option<usize>,
		to: Option<usize>,
	},

	/// Runs a command with some arguments
	Run(accoutrements::run::Run),

	/// Builds a template
	Interpolate {
		#[lahl(positional)]
		template_path: PathBuf,
		/// a JSON file containing data
		/// TODO or string
		data: Option<PathBuf>,
	},

	/// Print numbers in range
	Range {
		#[lahl(positional)]
		start: usize,
		#[lahl(positional)]
		end: usize,
	},

	Alter {
		#[lahl(positional)]
		input: FileSelfOrStdin,
		#[lahl(positional)]
		mode: Alter,
	},

	#[lahl(alias = "bin-dump")]
	BinaryDump {
		#[lahl(positional)]
		path: PathBuf,
		/// WIP show byte in msb
		reverse: bool,
		/// print characters
		ascii: bool,
	},
	HexDump {
		#[lahl(positional)]
		path: PathBuf,
		/// print characters
		ascii: bool,
	},

	// more
	LinesOfCode {
		#[lahl(positional)]
		pattern: String,
		count_function_sizes: bool,
	},
	Tasks {
		#[lahl(positional)]
		pattern: Option<String>,
		github_actions_command: bool,
		json: bool,
	},
	Encode {
		#[lahl(positional)]
		form: Encoding,
		#[lahl(positional)]
		input: FileSelfOrStdin,
	},
	Decode {
		#[lahl(positional)]
		form: Encoding,
		#[lahl(positional)]
		input: FileSelfOrStdin,
	},
	/// Returns the closest match to the first string
	Closest {
		#[lahl(positional)]
		on: String,
		#[lahl(positional)]
		others: lahl::collections::TrailingArguments,
	},
	LoremIpsum(accoutrements::generate::Request),
}

#[derive(FromArgs, Debug)]
pub enum PathAlias {
	Add(String, Option<PathBuf>),
	List,
	#[lahl(fall_through)]
	Get(String),
}

#[derive(FromArgs, Debug)]
pub enum Status {
	Append(String),
	Set(String),
	List,
	#[lahl(fall_through)]
	Get,
}

// TODO needs more detail
#[derive(FromArgs, Debug)]
pub enum HashAlgorithm {
	MD5,
	SHA1,
	SHA2,
	SHA3,
}

// TODO needs more detail
#[derive(FromArgs, Debug)]
pub enum Case {
	Pascal,
	Snake,
	Camel,
	Kebab,
}

// TODO needs more detail
#[derive(FromArgs, Debug)]
pub enum Encoding {
	Base64,
}

#[derive(FromArgs, Debug)]
pub enum Alter {
	Increment(usize),
	Decrement(usize),
}

#[allow(clippy::too_many_lines, clippy::unnecessary_debug_formatting)]
fn main() {
	let arg = match Accoutrements::from_env_args() {
		Ok(value) => value,
		Err(err) => {
			err.print();
			return;
		}
	};
	match arg {
		Accoutrements::PrintWorkingDirectory => {
			let path = std::env::current_dir().unwrap();
			print(path.display());
		}
		Accoutrements::Env => {
			for (key, value) in std::env::vars() {
				println!("{key}: {value}");
			}
		}
		Accoutrements::Columns {
			input1,
			input2,
			divider,
		} => {
			let (input1, input2): (String, String) = (input1.0, input2.0);
			let divider: &str = divider.as_deref().unwrap_or(" ");
			let max = input1
				.lines()
				.map(|line| line.len())
				.max()
				.unwrap_or_default();
			let (mut lines1, mut lines2) = (input1.lines(), input2.lines());
			loop {
				let (line1, line2) = (lines1.next(), lines2.next());
				if line1.is_none() && line2.is_none() {
					break;
				}
				let divider = if line2.is_none() {
					divider.trim_end()
				} else {
					divider
				};
				let (line1, line2) = (line1.unwrap_or_default(), line2.unwrap_or_default());
				let whitespace = pad_whitespace(max - line1.len()).unwrap();
				println!("{line1}{whitespace}{divider}{line2}");
			}
		}
		Accoutrements::Transform { input } => {
			let out = accoutrements::transform::transform(input.0.as_bytes());
			print(out);
		}
		Accoutrements::LoremIpsum(request) => {
			let out = accoutrements::generate::lorem_ipsum(request);
			print(out);
		}
		Accoutrements::IsTTY => {
			if std::io::IsTerminal::is_terminal(&std::io::stdout()) {
				print("in terminal");
			} else {
				print("NOT in terminal");
			}
		}
		Accoutrements::Exists(path) => {
			if path.exists() {
				print(format_args!("{path:?} exists"));
			} else {
				print(format_args!("{path:?} does not exist"));
			}
		}
		Accoutrements::Write(destination, content) => match destination {
			FileStdoutStderrOrClipboard::File(path) => {
				if let Some(parent) = path.parent() {
					std::fs::create_dir_all(parent).unwrap();
				}
				std::fs::write(path, content).unwrap();
			}
			FileStdoutStderrOrClipboard::Clipboard => {
				accoutrements::clipboard::set(&content).unwrap();
			}
			FileStdoutStderrOrClipboard::Stdout => {
				println!("{content}");
			}
			FileStdoutStderrOrClipboard::Stderr => {
				eprintln!("{content}");
			}
		},
		Accoutrements::Encode { form, input } => {
			let content: String = input.0;
			match form {
				Encoding::Base64 => {
					let out = accoutrements::encode::base64::encode(content.as_bytes());
					print(&out);
				}
			}
		}
		Accoutrements::Decode { form, input } => {
			let content: String = input.0;
			match form {
				Encoding::Base64 => {
					let out = accoutrements::encode::base64::decode(&content);
					print(&out);
				}
			}
		}
		Accoutrements::FromEditor => {
			static TEMP_FILE: &str = "temp-from-editor.txt";

			let editor = std::env::vars()
				.find_map(|(k, v)| (k == "EDITOR").then_some(v))
				.expect("no EDITOR variable set");
			let mut command = std::process::Command::new(&editor);
			command.arg(TEMP_FILE);
			if editor == "zed" {
				command.arg("--wait");
			}
			let mut child = command.spawn().unwrap();
			let _out = child.wait().unwrap();
			let content = std::fs::read_to_string(TEMP_FILE).unwrap();
			std::fs::remove_file(TEMP_FILE).unwrap();
			print!("{content}");
		}
		// Move
		Accoutrements::ListenTCP { port } => {
			fn listen(address: &str) -> std::io::Result<()> {
				use std::io::{BufRead, BufReader};
				use std::net::TcpListener;

				let listener = TcpListener::bind(address)?;

				println!("connection opened to {address:?}");
				let connection = listener.incoming().next().unwrap()?;
				for line in BufReader::new(connection).lines() {
					let line = line?;
					println!("{line}");
				}
				println!("connection closed");

				Ok(())
			}

			let port = port.as_deref().unwrap_or("12321");
			let address = format!("127.0.0.1:{port}");
			listen(&address).unwrap();
		}
		Accoutrements::ListASCII { from, to } => {
			let from: u32 = from.unwrap_or(0).try_into().unwrap();
			let to: u32 = to.unwrap_or(127).try_into().unwrap();

			debug_assert!(to - from < 1000);

			for point in from..to {
				let chr = char::from_u32(point).unwrap();
				println!("{point:x} {chr:?}");
			}
		}
		Accoutrements::Split {
			content,
			splitter,
			nth,
		} => {
			let content: String = content.0;

			let splitter = splitter.as_deref().unwrap_or("---");
			let mut split = content.split(splitter);
			let content = split.nth(nth).unwrap();
			print(content);
		}
		Accoutrements::Debug(path) => {
			// let content: String = content.0;
			let content = std::fs::read(&path).unwrap();
			let content = String::from_utf8_lossy(&content);
			for line in content.split('\n') {
				println!("{line:?}");
			}
		}
		Accoutrements::Wrap { input, limit, soft } => {
			let content: String = input.0;
			let lines = accoutrements::wrap::wrap(&content, limit, soft);
			for line in lines {
				println!("{line}");
			}
			// print(&out);
		}
		Accoutrements::Show(path) => {
			if path.is_dir() {
				let dir = path.read_dir().unwrap();
				println!("\u{1b}[34m{path}\u{1b}[0m", path = path.display());
				for entry in dir {
					let entry = entry.unwrap();
					let entry_path = entry.path();
					let path = entry_path.strip_prefix(&path).unwrap();
					let path = path.display();
					match entry.file_type() {
						Ok(kind) if kind.is_file() => {
							println!(" \u{1b}[33m/{path}\u{1b}[0m");
						}
						Ok(kind) if kind.is_dir() => {
							println!(" \u{1b}[34m/{path}\u{1b}[0m");
						}
						_ => {
							println!(" /{path}");
						}
					}
				}
			} else {
				let content = std::fs::read_to_string(&path).unwrap();
				println!("{content}");
			}
		}
		Accoutrements::Move(path1, mut path2) => {
			if let Some(parent) = path2.parent() {
				std::fs::create_dir_all(parent).unwrap();
			}
			if path2.exists() {
				if path2.is_dir() && path1.is_file() {
					// mv
					path2 = path2.join(path1.file_name().unwrap());
				} else {
					panic!("path exists");
				}
			}
			if let Some(extension) = path1.extension()
				&& path2.extension().is_none()
			{
				path2.set_extension(extension);
			}
			std::fs::rename(&path1, &path2).unwrap();
			eprintln!("\u{1b}[2mmoved {path1:?} to {path2:?}\u{1b}[0m");
		}
		Accoutrements::Status(status) => {
			let path = get_config("PATH_STATUS", "path-status.nlkv");
			let mut store = accoutrements::nlkv::NewLineKeyValueFile::open(path).unwrap();
			let current = std::env::current_dir().unwrap();
			let current_name = current.display().to_string();
			eprintln!("Currently in {current_name:?}");
			match status {
				Status::Append(value) => {
					let new = store
						.modify(&current_name, |existing| {
							if existing.is_empty() {
								value
							} else {
								format!("{existing}. {value}")
							}
						})
						.unwrap();
					println!(
						"Updated \u{1b}[31m{current_name:?}\u{1b}[0m to \u{1b}[34m{new}\u{1b}[0m"
					);
				}
				Status::Set(value) => {
					let existing = store.set(&current_name, &value).unwrap();
					if let Some(existing) = existing {
						println!(
							"Updated \u{1b}[31m{current_name:?}\u{1b}[0m from \u{1b}[34m{existing}\u{1b}[0m to \u{1b}[34m{value}\u{1b}[0m"
						);
					} else {
						eprintln!(
							"Set \u{1b}[31m{current_name:?}\u{1b}[0m to \u{1b}[34m{value}\u{1b}[0m"
						);
					}
				}
				Status::List => {
					for (key, value) in store.list() {
						println!("\u{1b}[31m{key}\u{1b}[0m -> \u{1b}[34m{value}\u{1b}[0m");
					}
				}
				Status::Get => {
					let mut found = false;
					for path in current.ancestors() {
						let name = path.display().to_string();
						let out = store.get(&name);
						if let Some(out) = out {
							println!("\u{1b}[31m{name}\u{1b}[0m -> \u{1b}[34m{out}\u{1b}[0m");
							found = true;
						}
					}
					if !found {
						print(format_args!("no matching status in {current:?}"));
					}
				}
			}
		}
		Accoutrements::MakeSymlink {
			reference,
			mut r#in,
		} => {
			// TODO check exists etc
			cfg_select! {
				unix => {
					if r#in.is_dir() {
						r#in.push(reference.file_name().unwrap());
					}
					std::os::unix::fs::symlink(&reference, &r#in).unwrap();
					eprintln!("Created {in:?}, a symbolic link to {reference:?}");
				}
				_ => {
					eprintln!("make symlink not supported on this platform");
				}
			}
		}
		Accoutrements::ChangeCase { to, under } => {
			use string_cases::StringCasesExt;

			let content: String = under.0;
			let out: std::borrow::Cow<str> = match to {
				Case::Pascal => content.to_pascal_case(),
				Case::Snake => content.to_snake_case(),
				Case::Camel => content.to_camel_case(),
				Case::Kebab => content.to_kebab_case(),
			};
			print(&out);
		}
		Accoutrements::Slice {
			content,
			start,
			end,
		} => {
			let content: String = content.0;

			if start >= content.len() {
				todo!()
			}
			if end >= content.len() {
				todo!()
			}
			print(&content[start..end]);
		}
		Accoutrements::Hash { input, algorithm } => {
			use accoutrements::hash;

			fn to_hex(bytes: &[u8]) -> String {
				use std::fmt::Write;

				let mut buf = String::new();
				for byte in bytes {
					let _ = write!(&mut buf, "{byte:02x}");
				}
				buf
			}

			let content: String = input.0;
			match algorithm {
				HashAlgorithm::MD5 => {
					let out = hash::md5(content.as_bytes()).unwrap();
					print(to_hex(&*out));
				}
				HashAlgorithm::SHA1 => {
					let out = hash::sha1_160(content.as_bytes()).unwrap();
					print(to_hex(&*out));
				}
				HashAlgorithm::SHA2 => {
					let out = hash::sha2_256(content.as_bytes()).unwrap();
					print(to_hex(&*out));
				}
				HashAlgorithm::SHA3 => {
					let out = hash::sha3_256(content.as_bytes()).unwrap();
					print(to_hex(&*out));
				}
			}
		}
		Accoutrements::EscapeHTML(content) => {
			let content = if let Some(content) = content {
				if std::path::Path::new(&content).exists() {
					std::fs::read_to_string(&content).unwrap()
				} else {
					content
				}
			} else {
				let stdin = io::stdin();
				assert!(!stdin.is_terminal());
				read_to_string(stdin).unwrap()
			};

			let out = accoutrements::escape::escape_html(&content, true);
			print(out);
		}
		// TODO other way as well
		Accoutrements::ChangeCRLF(path) => {
			let content = std::fs::read_to_string(&path).unwrap();
			let content = content.replace('\r', "");
			std::fs::write(&path, &content).unwrap();
		}
		Accoutrements::Zlib(path) => {
			let mut file = std::fs::File::open(path).unwrap();
			let mut decoder = flate2::read::ZlibDecoder::new(&mut file);

			let mut out = Vec::new();
			decoder.read_to_end(&mut out).unwrap();
			let out = String::from_utf8_lossy(&out);
			print(out);
		}
		// Clipboard
		Accoutrements::Copy(value) => {
			accoutrements::clipboard::set(&value.0).unwrap();
		}
		Accoutrements::Paste => {
			let out = accoutrements::clipboard::get().unwrap();
			print(&out);
		}
		// Interactive
		Accoutrements::Port { r#in, out } => {
			accoutrements::port::port(&r#in, &out).unwrap();
		}
		Accoutrements::Equal { path1, path2 } => {
			let file1 = std::fs::read(path1).unwrap();
			let file2 = std::fs::read(path2).unwrap();
			if file1 != file2 {
				println!("Not equal");
			}
			// assert_eq!(file1, file2);
			// TODO List differences?
		}
		Accoutrements::Difference { path1, path2 } => {
			use accoutrements::difference::{Change, diff};

			let a = std::fs::read_to_string(path1).unwrap();
			let b = std::fs::read_to_string(path2).unwrap();

			let a = a.lines().collect::<Vec<_>>();
			let b = b.lines().collect::<Vec<_>>();

			let diff = diff(&a, &b);
			for (kind, chunk) in diff {
				match kind {
					Change::Removed => {
						for line in chunk {
							println!("\u{1b}[31m-{line}\u{1b}[0m");
						}
					}
					Change::Same => {
						for line in chunk {
							println!(" {line}");
						}
					}
					Change::New => {
						for line in chunk {
							println!("\u{1b}[32m+{line}\u{1b}[0m");
						}
					}
				}
			}
		}
		Accoutrements::Sleep { seconds } => {
			use std::io::{IsTerminal, stdout};
			use std::thread::sleep;
			use std::time::Duration;

			if seconds == 0 {
				panic!();
			}

			let stdout = stdout();
			if stdout.is_terminal() {
				println!("Running\x1b[?25l"); // needed because the first is cleared
				for i in 1..=seconds {
					let s = if i == 1 { "" } else { "s" };
					println!("\x1b[F\x1b[KRunning for {i} second{s}");
					sleep(Duration::from_secs(1));
				}
				print!("\x1b[?25h");
			} else {
				sleep(Duration::from_secs(seconds as u64));
			}
		}
		Accoutrements::BinaryDump {
			path,
			reverse,
			ascii,
		} => {
			let file = std::fs::read(path).unwrap();
			let width = 8;
			for row in file.chunks(width) {
				for byte in row {
					if reverse {
						let byte = accoutrements::binary::reverse_byte(*byte);
						print!("{byte:08b} ");
					} else {
						print!("{byte:08b} ");
					}
				}
				if ascii {
					print!("{}| ", pad_whitespace(9 * (width - row.len())).unwrap());
					for byte in row {
						match byte {
							b'\n' => {
								print!("\u{1b}[2mn\u{1b}[0m");
							}
							b'\r' => {
								print!("\u{1b}[2mr\u{1b}[0m");
							}
							b'\0' => {
								print!("\u{1b}[2m0\u{1b}[0m");
							}
							b' '..=b'~' => {
								print!("{}", *byte as char);
							}
							_ => {
								print!("\u{1b}[31m?\u{1b}[0m");
							}
						}
					}
				}
				println!();
			}
		}
		Accoutrements::HexDump { path, ascii } => {
			let file = std::fs::read(path).unwrap();
			for row in file.chunks(16) {
				for byte in row {
					print!("{byte:02x} ");
				}
				if ascii {
					print!("{}| ", pad_whitespace(3 * (16 - row.len())).unwrap());
					for byte in row {
						let char = char::from_u32(u32::from(*byte)).unwrap_or('?');
						print!("{char}");
					}
				}
				println!();
			}
		}
		Accoutrements::Replace { .. } => {
			todo!();
		}
		Accoutrements::Expand(path) => {
			assert!(path.is_dir());
			// let cwd = std::env::current_dir().unwrap();
			let dest = path.parent().unwrap().parent().unwrap();
			let path_name = path.file_name().unwrap();
			for entry in std::fs::read_dir(&path).unwrap().filter_map(Result::ok) {
				let old = entry.path();
				let name = entry.file_name();
				let mut new = dest.join(&name);
				if new.exists() {
					let mut new_name: std::ffi::OsString = path_name.to_owned();
					new_name.push("-");
					new_name.push(&name);
					new = dest.join(&new_name);
				}
				assert!(!new.exists());
				std::fs::rename(old, new).unwrap();
			}
			std::fs::remove_dir(&path).unwrap();
			eprintln!("expanded {path:?}");
		}
		Accoutrements::SizeOf { pattern } => {
			let paths = new_glob(&pattern)
				.filter_map(Result::ok)
				.filter(|path| path.is_file());

			for path in paths {
				let size = accoutrements::fs::path_size(&path).unwrap();
				let bytes = accoutrements::postfix::with_postfix(size.try_into().unwrap(), "b");
				print(format_args!("{bytes}"));
			}
		}
		Accoutrements::CreateIfNotExists { path, template } => {
			if !path.exists() {
				if let Some(parent) = path.parent() {
					let _ = std::fs::create_dir_all(parent);
				}
				if let Some(template) = template {
					std::fs::copy(template, path).unwrap();
				} else {
					std::fs::write(path, "").unwrap();
				}
			}
		}
		Accoutrements::Bin(path) => {
			let name = path.file_name().expect("no name");
			// TODO other systems
			let to = std::env::home_dir().unwrap().join(".Trash").join(name);
			std::fs::rename(name, to).expect("could not move to trash");
		}
		Accoutrements::Swap { path1, path2 } => {
			std::fs::rename(&path1, "accoutrements-temp-swap").unwrap();
			std::fs::rename(&path2, &path1).unwrap();
			std::fs::rename("accoutrements-temp-swap", &path2).unwrap();
		}
		Accoutrements::PathAlias(pa) => {
			let path = get_config("PATH_ALIASES", "path-aliases.nlkv");
			let mut store = accoutrements::nlkv::NewLineKeyValueFile::open(path).unwrap();

			match pa {
				PathAlias::Add(name, path) => {
					let resolved_path = if let Some(path) = path {
						path.canonicalize().unwrap()
					} else {
						std::env::current_dir().unwrap()
					};
					let resolved_path_string: String = resolved_path.display().to_string();

					let existing = store.set(&name, &resolved_path_string).unwrap();

					if let Some(existing) = existing {
						if existing == resolved_path_string {
							println!(
								"updated {name:?} from {existing:?} to {resolved_path_string:?}"
							);
						} else {
							println!("left {name:?} unchanged ({existing:?})");
						}
					}
				}
				PathAlias::List => {
					for (key, value) in store.list() {
						println!("\u{1b}[31m{key}\u{1b}[0m -> \u{1b}[34m{value}\u{1b}[0m");
					}
				}
				PathAlias::Get(name) => {
					let out = store.get(&name);
					if let Some(name) = out {
						// TODO escaping?
						print(name);
					} else {
						print(format_args!("no matching value for {name:?}"));
					}
				}
			}
		}
		Accoutrements::ANSI { text, args } => {
			print(accoutrements::ansi::print_ansi(text, args.0.into_iter()));
		}
		Accoutrements::Alter { input, mode } => {
			// fn not<T>(fun: impl FnOnce(T) -> bool) -> impl FnOnce(T) -> bool {
			// 	|t: T| !fun(t)
			// }

			let input: &str = &input.0;
			let mut upto = 0;
			while upto < input.len() {
				let after = &input[upto..];
				let size;
				if after.starts_with(|c: char| c.is_ascii_digit()) {
					size = after
						.find(|c: char| !c.is_ascii_digit())
						.unwrap_or(after.len());
					// TODO f64
					let part: usize = after[..size].parse().unwrap();
					let out = match mode {
						Alter::Increment(shift) => part + shift,
						Alter::Decrement(shift) => part - shift,
					};
					print!("{out}");
				} else {
					size = after
						.find(|c: char| c.is_ascii_digit())
						.unwrap_or(after.len());
					let part = &after[..size];
					print!("{part}");
				}
				upto += size;
			}
		}
		Accoutrements::Run(command) => accoutrements::run::run(command),
		Accoutrements::Frequency {
			path,
			chars: _,
			merge: _,
			after,
			skip_non_alphabetic: _,
		} => {
			let options = accoutrements::frequencies::Options { after };
			accoutrements::frequencies::frequencies(&path, options);
		}
		Accoutrements::ChooseLine(path) => {
			use std::io::{BufRead, BufReader};
			use std::time::SystemTime;

			let mut lines: Vec<String> = Vec::new();
			let file = File::open(path).unwrap();
			for line in BufReader::new(file).lines() {
				let line = line.unwrap();
				let line = line.trim();
				if line.is_empty() || line.starts_with("(skip)") || line.starts_with("(done)") {
					continue;
				}
				if line == "Skip" {
					break;
				}
				lines.push(line.to_owned());
			}
			let random = SystemTime::now()
				.duration_since(SystemTime::UNIX_EPOCH)
				.expect("REASON")
				.as_millis();
			let idx = random % (lines.len() as u128);
			let line = &lines[idx as usize];
			print(format_args!("Chose: {line}"));
		}
		Accoutrements::Interpolate {
			template_path,
			data: _,
		} => {
			let source = std::fs::read_to_string(template_path).unwrap();
			let template = accoutrements::templates::Template::new(&source);
			let interpolated = template.interpolate(|name| {
				let prompt = format!("value for '{name}': ");
				let value = read_terminal_input(&prompt);
				std::borrow::Cow::Owned(value)
			});
			print(interpolated);
		}
		Accoutrements::Range { start, end } => {
			assert!(start <= end);
			assert!(end - start < 1000);
			print!("{start}");
			for idx in (start + 1)..=end {
				print!(" {idx}");
			}
		}
		Accoutrements::LinesOfCode {
			pattern,
			count_function_sizes,
		} => {
			use accoutrements::lines_of_code::{Kind, RustSection, RustStatistics};
			let paths = new_glob(&pattern)
				.filter_map(Result::ok)
				.filter(|path| path.is_file());

			let mut count = RustSection {
				kind_and_name: (Kind::Package, String::new()),
				statistics: RustStatistics::default(),
				nested: Vec::new(),
			};

			for path in paths {
				use std::fs::File;

				// if trace {
				//     eprintln!("Reading {path}", path = path.display());
				// }
				count.statistics.modules += 1;

				let content = File::open(&path).unwrap();
				let mut inner_count = accoutrements::lines_of_code::measure_package(
					BufReader::new(content),
					count_function_sizes,
				);

				let path_str = path.as_os_str().to_str();
				if path_str.is_some_and(|path| path.contains("examples")) {
					count.statistics.example_lines += inner_count.statistics.lines;
				} else if path_str.is_some_and(|path| path.contains("tests")) {
					count.statistics.test_lines += inner_count.statistics.lines;
				} else {
					count.statistics += inner_count.statistics;
				}

				count.nested.append(&mut inner_count.nested);
			}

			let json = json_builder_macro::ToJSON::as_json_string(&count);
			println!("{json}");
		}
		Accoutrements::Tasks {
			pattern,
			json,
			github_actions_command,
		} => {
			let pattern = pattern.unwrap_or("src/**".to_string());
			let paths = new_glob(&pattern)
				.filter_map(Result::ok)
				.filter(|path| path.is_file());

			for path in paths {
				eprintln!("Scanning {path:?}");
				let content = std::fs::File::open(&path).unwrap();
				let mut buffer_reader = BufReader::new(content);
				let items = accoutrements::issue_scan::scan(&mut buffer_reader);
				if !items.is_empty() {
					if json {
						for item in items {
							// TODO better message
							let json = json_builder_macro::json! {
								start: item.byte_range.start as u64,
								end: item.byte_range.end as u64,
								line: item.line as u64,
								column: item.column as u64,
								kind: item.kind,
								path: path.display().to_string()
							};
							println!("{json}");
						}
					} else if github_actions_command {
						for item in items {
							// TODO separate library maybe?
							println!(
								"::error file={name},line={line},col={col},title=temporary item found::{message}",
								name = path.display(),
								line = item.line,
								col = item.column,
								message = item.kind
							);
						}
					} else {
						use codespan_reporting::diagnostic::{Diagnostic, Label};
						use codespan_reporting::files::SimpleFile;
						use codespan_reporting::term::termcolor::{ColorChoice, StandardStream};
						use codespan_reporting::term::{self, Config};

						let file = SimpleFile::new(
							path.display().to_string(),
							// TODO double read
							std::fs::read_to_string(path).unwrap(),
						);
						let writer = StandardStream::stderr(ColorChoice::Auto);
						let config = Config::default();

						for item in items {
							let label = Label::primary((), item.byte_range).with_message(item.kind);
							let diagnostic = Diagnostic::error()
								.with_message("unexpected item")
								.with_label(label);
							term::emit_to_write_style(
								&mut writer.lock(),
								&config,
								&file,
								&diagnostic,
							)
							.unwrap();
						}
					}
				}
			}
		}
		Accoutrements::Closest { on, others } => {
			let mut others = others.into_iter();
			let mut cur = others.next().expect("no first");
			let mut lowest =
				accoutrements::distance::levenshtein_distance(on.as_bytes(), cur.as_bytes());
			for other in others {
				let value =
					accoutrements::distance::levenshtein_distance(on.as_bytes(), other.as_bytes());
				if value < lowest {
					lowest = value;
					cur = other;
				}
			}
			print(&cur);
		}
	}
}

#[must_use]
pub fn get_config(name: &str, file: &str) -> PathBuf {
	if let Ok(env_path) = std::env::var(name) {
		PathBuf::from(env_path)
	} else {
		let dot_accoutrements = std::env::home_dir().unwrap().join(".accoutrements");
		dot_accoutrements.join(file)
	}
}

#[must_use]
pub fn read_terminal_input(prompt: &str) -> String {
	use std::io::{self, IsTerminal};

	let stdin = io::stdin();

	if stdin.is_terminal() {
		let options = multiline_terminal_input::Options {
			prompt,
			..multiline_terminal_input::Options::default()
		};
		multiline_terminal_input::read_to_string(options).unwrap()
	} else {
		std::io::read_to_string(stdin).unwrap()
	}
}

fn print(out: impl std::fmt::Display) {
	use std::io::{self, IsTerminal, Write};
	let mut stdout = io::stdout().lock();
	if stdout.is_terminal() {
		writeln!(&mut stdout, "{out}").unwrap();
	} else {
		write!(&mut stdout, "{out}").unwrap();
	}
}

#[must_use]
pub fn pad_whitespace(a: usize) -> Option<&'static str> {
	[b' '; 64]
		.get(..a)
		.map(|slice| str::from_utf8(slice).unwrap())
}

#[must_use]
pub fn new_glob(pattern: &str) -> glob::Paths {
	if let Ok(entry) = std::fs::metadata(pattern)
		&& entry.is_dir()
	{
		glob::glob(&format!("{pattern}/**/*")).unwrap()
	} else {
		glob::glob(pattern).unwrap()
	}
}
