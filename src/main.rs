// use std::collections::VecDeque;
use std::path::Path;
use std::{collections::HashMap, process::ExitCode};

pub use crate::util::{MultiRefHash, OnError, OnSome};

mod compiler;
mod functions_names;
mod util;

const EXTENSION_BYTECODE: &str = "agab";
const EXTENSION: &str = "aga";

fn main() -> ExitCode {
  let args = Arguments::init();

  if args.action == Action::Help {
    println!("Ayudando...");
    return ExitCode::SUCCESS;
  }
  if let Action::Unknown(action) = args.action {
    eprintln!("Acción '{action}' desconocida");
    return ExitCode::FAILURE;
  }

  let file_name = if args.file.is_empty() {
    let blue_usage = "\x1b[94m\x1b[1mUsage\x1b[39m:\x1b[0m";
    eprintln!("{} {} <filename>", blue_usage, args.binary);
    return ExitCode::FAILURE;
  } else {
    args.file.clone()
  };
  let path = Path::new(&file_name);
  if args.action == Action::SyntaxisTokens
    && path
      .extension()
      .unwrap_or_default()
      .to_str()
      .unwrap_or_default()
      == EXTENSION
  {
    let code = read_code(path).on_some_option(|file| {
      compiler::Parser::new(&file, path)
        .produce_ast()
        .on_error(|e| {
          if !e.message.is_empty() {
            compiler::print_error(compiler::error_to_string(
              &compiler::ErrorNames::SyntaxError,
              compiler::node_error(&e, &file),
            ));
          }
          ""
        })
        .ok()
    });
    return match code {
      Some(node) => ExitCode::SUCCESS,
      None => ExitCode::FAILURE,
    };
  }
  ExitCode::SUCCESS
}

fn read_code(path: &Path) -> Option<String> {
  let contents = std::fs::read_to_string(path);
  match contents {
    Ok(contents) => Some(contents),
    Err(err) => {
      let type_err = compiler::ErrorNames::PathError;
      let err = compiler::ErrorTypes::Io(err);
      compiler::show_error(&type_err, err);
      None
    }
  }
}
fn read_bin(path: &Path) -> Option<Vec<u8>> {
  let contents = std::fs::read(path);
  match contents {
    Ok(contents) => Some(contents),
    Err(err) => {
      let type_err = compiler::ErrorNames::PathError;
      let err = compiler::ErrorTypes::Io(err);
      compiler::show_error(&type_err, err);
      None
    }
  }
}

#[derive(PartialEq, Eq, Hash)]
enum FlagName {
  Run,
  Name,
  Compress,
  Help,
  None,
}
impl From<String> for FlagName {
  fn from(value: String) -> Self {
    match value.as_str() {
      "ejecutar" | "run" | "e" | "r" => Self::Run,
      "comprimir" | "compress" | "c" => Self::Compress,
      "ayuda" | "help" | "a" | "h" => Self::Help,
      "nombre" | "name" | "n" => Self::Name,
      _ => Self::None,
    }
  }
}

enum FlagValue {
  String(String),
  Boolean(bool),
}
#[derive(PartialEq, Eq)]
enum Action {
  Compile,
  Run,
  Help,
  SyntaxisTokens,
  Unknown(String),
}
impl Action {
  pub fn is_unknown(&self) -> bool {
    matches!(self, Self::Unknown(_))
  }
}
impl From<String> for Action {
  fn from(value: String) -> Self {
    match value.to_lowercase().as_str() {
      "ejecutar" | "run" | "e" | "r" => Action::Run,
      "compilar" | "compile" | "c" => Action::Compile,
      "ayuda" | "help" | "a" | "h" => Action::Help,
      "tokens" => Action::SyntaxisTokens,
      _ => Action::Unknown(value),
    }
  }
}
struct Arguments {
  binary: String,
  flags: HashMap<FlagName, FlagValue>,
  action: Action,
  file: String,
  _args: Vec<String>,
}
fn remove_first_and_last(s: &str) -> String {
  let mut chars = s.chars();
  chars.next();
  chars.next_back();
  chars.collect()
}
impl Arguments {
  fn init() -> Self {
    let mut cmd_args = std::env::args().skip(1).peekable(); // skip the binary name
    let binary = std::env::args().next().unwrap_or_default();

    let mut flags = HashMap::new();
    let mut action = Action::Unknown(String::new());
    let mut file = String::new();
    let mut args = vec![];

    let mut on_string_arg = false;
    let mut string_arg = String::new();

    while let Some(arg) = cmd_args.next() {
      if !file.is_empty() {
        args.push(arg);
        continue;
      }
      if on_string_arg {
        if string_arg.ends_with('"') {
          on_string_arg = false;
        }
        string_arg.push_str(&arg);
      }
      let arg = if string_arg.is_empty() {
        arg
      } else {
        let data = remove_first_and_last(&string_arg);
        string_arg.clear();
        data
      };
      if arg.starts_with('"') {
        string_arg.push_str(&arg);
        on_string_arg = true;
      } else if arg.starts_with("--") {
        let key: FlagName = arg.trim_start_matches("--").to_string().into();
        let next = cmd_args.peek(); // peek
        if let Some(v) = next {
          if !v.starts_with('-') {
            flags.insert(key, FlagValue::String(cmd_args.next().unwrap()));
          } else {
            flags.insert(key, FlagValue::Boolean(true));
          }
        } else {
          flags.insert(key, FlagValue::Boolean(true));
        }
      } else if arg.starts_with("-") {
        let key = arg.trim_start_matches("-").to_string();
        flags.insert(key.into(), FlagValue::Boolean(true));
      } else if action.is_unknown() {
        action = arg.into();
      } else {
        file = arg;
      }
    }
    Self {
      flags,
      binary,
      action,
      file,
      _args: args,
    }
  }
  fn get_bool(&self, key: &FlagName) -> bool {
    match self.flags.get(key) {
      Some(FlagValue::Boolean(b)) => *b,
      Some(FlagValue::String(s)) => {
        s.to_uppercase()
          .as_str()
          .chars()
          .collect::<Vec<char>>()
          .first()
          != Some(&'N')
      }
      _ => false,
    }
  }
  fn get_string(&self, key: &FlagName) -> &str {
    match self.flags.get(key) {
      Some(FlagValue::String(s)) => s,
      _ => "",
    }
  }
}
