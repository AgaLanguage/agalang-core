use std::collections::VecDeque;
use std::path::Path;

pub use util::{MultiRefHash, OnError, OnSome};
use compiler::binary::{Decode, Encode, StructTag};

pub mod agal_parser;
pub mod compiler;

mod functions_names;
mod interpreter;
mod tokens;
mod util;

pub const EXTENSION_BYTECODE: &str = "agab";
pub const EXTENSION: &str = "aga";

/// Lee un archivo `.aga` y devuelve su contenido.
pub fn read_code(path: &Path) -> Option<String> {
  let contents = std::fs::read_to_string(path);

  match contents {
    Ok(contents) => Some(contents),
    Err(err) => {
      let type_err = agal_parser::ErrorNames::PathError;
      let err = agal_parser::ErrorTypes::Io(err);

      agal_parser::show_error(&type_err, err);
      None
    }
  }
}

/// Lee un archivo de bytecode `.agab`.
pub fn read_bin(path: &Path) -> Option<Vec<u8>> {
  let contents = std::fs::read(path);

  match contents {
    Ok(contents) => Some(contents),
    Err(err) => {
      let type_err = agal_parser::ErrorNames::PathError;
      let err = agal_parser::ErrorTypes::Io(err);

      agal_parser::show_error(&type_err, err);
      None
    }
  }
}

/// Convierte bytecode en un `Compiler`.
pub fn compile_bytecode(vec: Vec<u8>) -> Result<compiler::Compiler, String> {
  compiler::Compiler::decode(&mut VecDeque::from(vec))
}

/// Compila un archivo `.aga` o carga un `.agab`.
pub fn compile(path: &Path) -> Result<(compiler::Compiler, &str), String> {
  match path.extension().and_then(|v| v.to_str()) {
    Some(EXTENSION) => {
      let file = read_code(path).on_error(|_| "No se pudo leer el archivo")?;

      let ast = agal_parser::Parser::new(&file, path)
        .produce_ast()
        .on_error(|e| {
          if !e.message.is_empty() {
            agal_parser::print_error(agal_parser::error_to_string(
              &agal_parser::ErrorNames::SyntaxError,
              agal_parser::node_error(&e, &file),
            ));
          }

          ""
        })?;

      Ok(((&ast).try_into()?, EXTENSION))
    }

    Some(EXTENSION_BYTECODE) => Ok((
      compile_bytecode(read_bin(path).on_error(|_| "")?)?,
      EXTENSION_BYTECODE,
    )),

    _ => Err("Se esperaba un archivo con extension valida".to_string()),
  }
}

/// Compila un archivo y devuelve el bytecode generado.
pub fn compile_to_bytecode(path: &Path) -> Result<Vec<u8>, String> {
  let (compiler, extension) = compile(path)?;

  if extension != EXTENSION {
    return Err("El archivo ya es bytecode".to_string());
  }

  compiler.encode().map_err(|e| e.to_string())
}

/// Ejecuta un programa AgaLang.
pub fn run(path: &Path, modules: Vec<(String, compiler::Value)>) -> Result<(), String> {
  let (compiler, _) = compile(path)?;

  interpreter::interpret_modules(compiler, modules)
    .map(|_| ())
    .map_err(|_| format!("Error al ejecutar el programa: {}", "Desconocido"))
}

/// Compila y guarda el bytecode en un archivo `.agab`.
pub fn compile_file(path: &Path, output_name: Option<&str>) -> Result<std::path::PathBuf, String> {
  let code = compile_to_bytecode(path)?;

  let default_name = path
    .file_stem()
    .and_then(|v| v.to_str())
    .ok_or_else(|| "No se pudo obtener el nombre del archivo".to_string())?;

  let name = output_name
    .filter(|name| !name.is_empty())
    .unwrap_or(default_name);

  let output = Path::new(name).with_extension(EXTENSION_BYTECODE);

  std::fs::write(&output, &code).map_err(|e| e.to_string())?;

  Ok(output)
}

/// Analiza sintácticamente un archivo `.aga` y devuelve su AST.
pub fn parse(path: &Path) -> Result<agal_parser::Node, String> {
  let file = read_code(path).ok_or_else(|| "No se pudo leer el archivo".to_string())?;

  agal_parser::Parser::new(&file, path)
    .produce_ast()
    .map_err(|e| {
      agal_parser::error_to_string(
        &agal_parser::ErrorNames::SyntaxError,
        agal_parser::node_error(&e, &file),
      )
    })
}
