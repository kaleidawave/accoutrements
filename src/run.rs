use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;
use std::time::Instant;

/// Run some command
#[derive(lahl::FromArgs, Debug)]
pub struct Run {
	r#loop: bool,
	timings: bool,
	#[allow(unused)]
	exit_code: bool,
	// before: Option<String>,
	// after: Option<String>,
	discern_stdin_stdout: bool,
	// strip_lines_beginning_with: Option<String>,
	/// Change the current dir
	r#in: Option<PathBuf>,
	/// parameters. WIP
	/// split with ' '
	parameter: lahl::collections::Pairings,
	/// WIP
	#[lahl(alias = "--env")]
	environment_variable: lahl::collections::Pairings,

	#[lahl(alias = "--no-envs")]
	clean_environment: bool,

	#[lahl(unknown_or_after_dash_dash)]
	command_and_args: lahl::collections::TrailingArguments,
}

fn get_command(name: String, mut parent_args: Vec<String>) -> (String, Vec<String>) {
	/// Splits `value` into command and arguments. Replaces `$*name*` with matching values from `parent_args`
	fn value_to_command_args(value: &str, mut parent_args: Vec<String>) -> (String, Vec<String>) {
		let mut argument_iter = utilities::ArgumentIter::new(value);
		let name: String = argument_iter.next().unwrap().to_owned();

		let mut arguments = Vec::new();
		for arg in argument_iter {
			if let Some(after) = arg.strip_prefix('$') {
				if let "rest" = after {
					arguments.append(&mut parent_args);
				} else if let Some(idx) = parent_args
					.iter()
					.position(|arg| arg.strip_prefix("--").is_some_and(|name| name == after))
				{
					let _key = parent_args.remove(idx);
					arguments.push(parent_args.remove(idx));
				} else {
					panic!("Could not find value for {after:?}")
				}
			} else {
				arguments.push(arg.to_owned());
			}
		}

		if !parent_args.is_empty() {
			eprintln!("Did not eat all arguments {parent_args:?}");
		}

		(name, arguments)
	}

	fn parse_cargo_toml(source: &str, to_run: &str, commands: &mut Vec<String>) -> Option<String> {
		use simple_toml_parser::{RootTOMLValue, TOMLKey, parse_toml};

		let mut selected = None;
		parse_toml(source, |keys, value| {
			if let &[
				TOMLKey::Slice("package"),
				TOMLKey::Slice("metadata"),
				TOMLKey::Slice("commands" | "scripts"),
				ref rest @ ..,
			] = keys
			{
				if let &[TOMLKey::Slice(key)] = rest {
					if utilities::specifier_matches(key, to_run) {
						if let RootTOMLValue::String(value) = value {
							selected = Some(value.raw().trim().to_owned());
							// TODO early return from `parse_toml`
						} else {
							panic!("expected string, found {value:?}");
						}
					} else {
						commands.push(key.to_owned());
					}
				} else {
					eprintln!("complex chain {rest:?}");
				}
			}
		})
		.unwrap();

		selected
	}

	fn parse_package_json(
		source: &str,
		to_run: &str,
		commands: &mut Vec<String>,
	) -> Option<String> {
		use simple_json_parser::{JSONKey, RootJSONValue, parse as parse_json};

		let mut selected = None;
		parse_json(source, |keys, value| {
			let path = &[JSONKey::Slice("scripts")];
			if let Some(rest) = keys.strip_prefix(path)
				&& let &[JSONKey::Slice(key)] = rest
			{
				if utilities::specifier_matches(key, to_run) {
					if let RootJSONValue::String(value) = value {
						selected = Some(value.value().into_owned());
						// TODO break
					} else {
						panic!("expected string, found {value:?}");
					}
				} else {
					commands.push(key.to_owned());
				}
			}
		})
		.unwrap();

		selected
	}

	let cwd = std::env::current_dir().unwrap();
	let mut _listed_commands: Vec<_> = Vec::new();
	for path in cwd.ancestors() {
		let path_cargo_toml = path.join("Cargo.toml");
		if path_cargo_toml.exists() {
			let content = std::fs::read_to_string(&path_cargo_toml).unwrap();
			if let Some(value) = parse_cargo_toml(&content, &name, &mut _listed_commands) {
				return value_to_command_args(&value, parent_args);
			}
			// TODO after this point stop reading Cargo.toml?
		}

		let path_package_json = path.join("package.json");
		if path_package_json.exists() {
			let content = std::fs::read_to_string(&path_package_json).unwrap();
			if let Some(value) = parse_package_json(&content, &name, &mut _listed_commands) {
				// TODO might need to look into `node_modules/.bin` folder
				return value_to_command_args(&value, parent_args);
			}
			// TODO after this point stop reading package.json?
		}

		let scripts_with_name = path.join(format!(".scripts/{name}.sh"));
		if scripts_with_name.exists() {
			let mut args = vec![scripts_with_name.display().to_string()];
			args.append(&mut parent_args);
			return ("bash".to_owned(), args);
		}
	}

	(name, parent_args)
}

pub fn run(mut options: Run) {
	let name: String = options.command_and_args.0.remove(0);
	let (command, args) = get_command(name, options.command_and_args.0);

	// TODO temp, integrate with below
	if !options.parameter.0.is_empty() {
		eprintln!("Running parameters");
		let parameters = crate::cartesian::BigCartesianProductMap::new(
			options
				.parameter
				.0
				.iter()
				.map(|(k, v)| (k.to_owned(), v.split(' ').collect::<Vec<_>>())),
		);
		let mut run_options = Options {
			discern_stdin_stdout: options.discern_stdin_stdout,
			timings: options.timings,
			// Set in loop below
			parameter_arguments: Vec::new(),
			environment_variables: options.environment_variable.0,
			r#in: options.r#in,
			clean_environment: options.clean_environment,
		};
		for arguments in parameters {
			run_options.parameter_arguments = arguments;
			run_debug(&command, &args, &run_options);
		}
		return;
	}

	let run_options = Options {
		discern_stdin_stdout: options.discern_stdin_stdout,
		timings: options.timings,
		parameter_arguments: Vec::new(),
		environment_variables: options.environment_variable.0,
		r#in: options.r#in,
		clean_environment: options.clean_environment,
	};

	if options.r#loop {
		loop {
			use std::io::{Read, Write};

			run_debug(&command, &args, &run_options);

			// TODO raw mode confirm
			let mut stdout = std::io::stdout();
			{
				let _ = stdout.write(b"Continue (y/n)? ").unwrap();
				stdout.flush().unwrap();
			}
			let mut buf: [u8; 1] = [0];
			let _ = std::io::stdin().read(&mut buf).unwrap();
			if &buf != b"\n" {
				let _ = stdout.write(b"\n").unwrap();
				stdout.flush().unwrap();
			}
			if let &[b'n'] = &buf {
				break;
			}
		}
	} else {
		run_debug(&command, &args, &run_options);
	}
}

/// TODO loop, `strip_lines`, stderr -> stdout etc
pub struct Options<'a> {
	// pub before: Option<String>,
	// pub after: Option<String>,
	pub discern_stdin_stdout: bool,
	pub timings: bool,
	// pub strip_lines_beginning_with: Option<String>,
	pub r#in: Option<PathBuf>,
	/// used for interpolating the final values
	pub parameter_arguments: Vec<(String, &'a str)>,
	pub environment_variables: Vec<(String, String)>,
	pub clean_environment: bool,
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub enum Channel {
	Stdout,
	Stderr,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ProcessNotification {
	Message(Channel, String),
	Completed,
}

pub fn run_debug(command: &str, args: &[String], options: &Options) {
	let name: String = command.to_owned();
	let mut command = Command::new(&name);
	if let Some(ref current_dir) = options.r#in {
		command.current_dir(current_dir);
	}

	if options.clean_environment {
		command.env_clear();
	}

	for (key, value) in &options.environment_variables {
		if value == "unset" {
			// WIP, what happens if we want actually want a `unset` value?
			command.env_remove(key);
		} else {
			command.env(key, value);
		}
	}

	if options.parameter_arguments.is_empty() {
		command.args(args);
	} else {
		for arg in args {
			if let Some(name) = arg.strip_prefix("$") {
				let Some(arg) = options
					.parameter_arguments
					.iter()
					.find_map(|(k, v)| (k == name).then_some(v))
				else {
					panic!("no parameter named {name:?}");
				};
				command.arg(arg);
			} else {
				command.arg(arg);
			}
		}
	}

	let collect_stdin_stdout = options.discern_stdin_stdout;
	// || options.before.is_some()
	// || options.after.is_some()
	// || options.strip_lines_beginning_with.is_some();

	if collect_stdin_stdout {
		command.stdout(Stdio::piped());
		command.stderr(Stdio::piped());

		let mut child = command.spawn().unwrap();

		let stdout = BufReader::new(child.stdout.take().expect("Failed to capture stdout"));
		let stderr = BufReader::new(child.stderr.take().expect("Failed to capture stderr"));
		let (sender, receiver) = std::sync::mpsc::sync_channel::<ProcessNotification>(0);

		// Thread to read `stdout`
		let sender_stdout = sender.clone();
		let stdout_handle = std::thread::spawn(move || {
			for line in stdout.lines().map_while(Result::ok) {
				// TODO `expect` here
				sender_stdout
					.send(ProcessNotification::Message(Channel::Stdout, line))
					.expect("Failed to send stdout");
			}

			// TODO `expect` here
			sender_stdout
				.send(ProcessNotification::Completed)
				.expect("Failed to send stdout");
		});

		// Thread to read `stderr`
		let sender_stderr = sender; // .clone();
		let stderr_handle = std::thread::spawn(move || {
			for line in stderr.lines().map_while(Result::ok) {
				// TODO `expect` here
				sender_stderr
					.send(ProcessNotification::Message(Channel::Stderr, line))
					.expect("Failed to send stderr");
			}
		});

		let mut messages = Vec::new();
		loop {
			// let out = receiver.recv_timeout(timeout);
			let out = receiver.recv();
			match out {
				Ok(item) => match item {
					ProcessNotification::Message(channel, message) => {
						// we need to collect, printing is not fast enough
						messages.push((channel, message));
					}
					ProcessNotification::Completed => {
						break;
					}
				},
				Err(err) => {
					dbg!(err);
					// let result = Err(o::Error::new(
					//     io::ErrorKind::TimedOut,
					//     "timed out reading notification",
					// ));
					break;
				}
			}
		}

		let start = options.timings.then(Instant::now);
		let result = child.wait();
		let duration = start.as_ref().map(Instant::elapsed);
		stdout_handle.join().unwrap();
		stderr_handle.join().unwrap();
		let result = result.unwrap();
		let code = result.code().unwrap();

		// if let Some(ref after) = options.after {
		// 	let mut found = false;
		// 	for (channel, message) in messages {
		// 		if message == *after {
		// 			found = true;
		// 		} else if found {
		// 			println!("{channel:?}: {message}");
		// 		}
		// 	}
		// } else if let Some(ref before) = options.before {
		// 	for (channel, message) in messages {
		// 		if message == *before {
		// 			break;
		// 		}
		// 		println!("{channel:?}: {message}");
		// 	}
		// } else {
		// }
		for (channel, message) in messages {
			if options.discern_stdin_stdout {
				println!("{channel:?}: {message}");
			} else {
				// TODO --only-stdout --only-stdin --stdin-to-stdout etc
				print!("{message}");
			}
		}

		eprintln!();
		eprintln!(
			"  \u{1b}[2m{name} {args:?}. Ran in {duration:?}. Returned code {code:?}\u{1b}[0m"
		);
		eprintln!();
	} else {
		let start = options.timings.then(Instant::now);
		let Ok(mut child) = command.spawn() else {
			eprintln!("Could not find {name:?}");
			return;
		};
		let result = child.wait();
		let duration = start.as_ref().map(Instant::elapsed);
		let code = result.unwrap();
		// TODO if duration etc
		eprintln!();
		eprintln!(
			"  \u{1b}[2m{name} {args:?}. Ran in {duration:?}. Returned code {code:?}\u{1b}[0m"
		);
		eprintln!();
	}
}

#[allow(unused)]
struct UserCommand {
	to_run: Vec<(String, Vec<String>)>,
}

#[allow(unused)]
impl UserCommand {
	pub fn new(arguments: &[String]) -> Self {
		let split = arguments.split(|arg| arg == "&&");
		let mut to_run = Vec::new();
		for group in split {
			let name = group.first().expect("no command name").clone();
			let arguments = group[1..].to_vec();
			to_run.push((name, arguments));
		}
		Self { to_run }
	}

	pub fn spawn(&self) -> std::io::Result<std::process::Child> {
		let last = self.to_run.len() - 1;
		for (name, arguments) in &self.to_run[..last] {
			let mut command = Self::build_command(name, arguments);
			let mut child = command.spawn()?;
			let out = child.wait()?;
			if !out.success() {
				return Err(std::io::Error::other(format!(
					"process '{name}' did not exit successfully"
				)));
			}
		}
		let (name, arguments) = &self.to_run[last];
		Self::build_command(name, arguments).spawn()
	}

	fn build_command(name: &str, arguments: &[String]) -> Command {
		let mut command = Command::new(name);
		command.args(arguments);
		command.stdin(Stdio::inherit());
		command.stdout(Stdio::inherit());
		command.stderr(Stdio::inherit());
		command
	}
}

pub mod utilities {
	/// For parsing string fields in JSON and TOML
	/// ```rust
	/// use accoutrements::run::utilities::ArgumentIter;
	/// let args = ArgumentIter::new("a b c").collect::<Vec<_>>();
	/// assert_eq!(args, vec!["a", "b", "c"]);
	/// let args = ArgumentIter::new("a \"b c\" d").collect::<Vec<_>>();
	/// assert_eq!(args, vec!["a", "b c", "d"]);
	/// ```
	pub struct ArgumentIter<'a> {
		on: &'a str,
	}

	impl<'a> ArgumentIter<'a> {
		#[must_use]
		pub fn new(on: &'a str) -> Self {
			Self { on: on.trim() }
		}
	}

	impl<'a> Iterator for ArgumentIter<'a> {
		type Item = &'a str;

		fn next(&mut self) -> Option<Self::Item> {
			if self.on.is_empty() {
				return None;
			}
			if let Some((chr @ ("\"" | "'"), after)) = self.on.split_at_checked(1) {
				let idx = after
					.match_indices(chr)
					.find_map(|(idx, _)| {
						let rev = after[..idx].bytes();
						let last = rev.rev().take_while(|chr: &u8| *chr == b'\\').count();
						(last % 2 == 0).then_some(idx)
					})
					.unwrap();
				self.on = self.on[idx + 2..].trim_start();
				Some(&after[..idx])
			} else {
				let (this, after) = self.on.split_once(' ').unwrap_or((self.on, ""));
				self.on = after.trim_start();
				Some(this)
			}
		}
	}

	/// ```rust
	/// use accoutrements::run::utilities::specifier_matches;
	/// assert!(specifier_matches("tests", "tests"));
	/// assert!(specifier_matches("tests", "t"));
	/// assert!(specifier_matches("test-parser", "tp"));
	/// assert!(specifier_matches("test_parser", "tp"));
	///
	/// assert!(!specifier_matches("test_parser", "t"));
	/// assert!(!specifier_matches("test_parser", "tpa"));
	/// ```
	#[must_use]
	pub fn specifier_matches(key: &str, selected: &str) -> bool {
		if key == selected {
			true
		} else {
			let mut selected = selected.chars();
			if let Some(s_first) = selected.next()
				&& let Some(rest) = key.strip_prefix(s_first)
			{
				for (idx, _) in rest.match_indices(['_', '-']) {
					if let Some(after) = rest[idx..][1..].chars().next()
						&& selected.next().is_none_or(|sc| sc != after)
					{
						return false;
					}
				}
				selected.next().is_none()
			} else {
				false
			}
		}
	}
}
