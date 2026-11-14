
pub const TODO: &'static str = "???";
pub const MISSING_TOKEN: &'static str = "\x1b[81mMissing token\x1b[0m";
pub const EXPECTED_TOKEN: &'static str = "Se esperaba un token";
pub const EXPECTED_BRACKET_OPEN: &'static str = "Se esperaba un token de apertura de bloque";
pub const EXPECTED_LITERAL_EXPR: &'static str = "Se esperaba una expresión literal";
pub const EXPECTED_LITERAL_STRING: &'static str = "Se esperaba una cadena literal";
pub const EXPECTED_IDENTIFIER: &'static str = "Se esperaba un identificador";
pub const EXPECTED_DECLARATION: &'static str = "Se esperaba una declaración";
pub const EXPECTED_CIRCULAR_BRACKET_OPEN: &'static str = "Se esperaba un paréntesis de apertura";
pub const EXPECTED_CIRCULAR_BRACKET_CLOSE: &'static str = "Se esperaba un paréntesis de cierre";
pub const EXPECTED_SQUARE_BRACKET_OPEN: &'static str = "Se esperaba un corchete de apertura";
pub const EXPECTED_SQUARE_BRACKET_CLOSE: &'static str = "Se esperaba un corchete de cierre";
pub const EXPECTED_FUNCTION: &'static str = "Se esperaba una declaración de función";
pub const EXPECTED_CLASS: &'static str = "Se esperaba una declaración de clase";
pub const EXPECTED_TYPE: &'static str = "Se esperaba una declaración de tipo";
pub const EXPECTED_MODULE: &'static str = "Se esperaba una declaración de módulo";
pub const EXPECTED_EXPRESSION: &'static str = "Se esperaba una expresión";
pub const EXPECTED_SEMICOLON: &'static str = "Se esperaba un punto y coma";
pub const EXPECTED_DOUBLE_DOT: &'static str = "Se esperaba dos puntos";
pub const EXPECTED_BINARY_OPERATOR: &'static str = "Se esperaba un operador binario";
pub const INVALID_KEYWORD: &'static str = "Palabra clave inválida en este contexto";

pub const INVALID_PUNTUACTION: &'static str = "Puntuación inválida en este contexto";

#[allow(non_camel_case_types)]
pub struct EXPECTED_KEYWORD(pub crate::compiler::KeywordsType);
impl AsRef<str> for EXPECTED_KEYWORD {
  fn as_ref(&self) -> &'static str {
    match self.0 {
      crate::compiler::KeywordsType::None => "Se esperaba una palabra clave",
      crate::compiler::KeywordsType::Define => "Se esperaba la palabra clave 'def'",
      crate::compiler::KeywordsType::Constant => "Se esperaba la palabra clave 'const'",
      crate::compiler::KeywordsType::Function => "Se esperaba la palabra clave 'fn'",
      crate::compiler::KeywordsType::Class => "Se esperaba la palabra clave 'clase'",
      crate::compiler::KeywordsType::Extend => "Se esperaba la palabra clave 'extiende'",
      crate::compiler::KeywordsType::Public => "Se esperaba la palabra clave 'pub'",
      crate::compiler::KeywordsType::Static => "Se esperaba la palabra clave 'est'",
      crate::compiler::KeywordsType::Implement => "Se esperaba la palabra clave 'impl'",
      crate::compiler::KeywordsType::Abstract => "Se esperaba la palabra clave 'abst'",
      crate::compiler::KeywordsType::Module => "Se esperaba la palabra clave 'mod'",
      crate::compiler::KeywordsType::For => "Se esperaba la palabra clave 'para'",
      _ => EXPECTED_KEYWORD(crate::compiler::KeywordsType::None).as_ref(),
    }
  }
}

pub trait ErrorMessage: ToString {
  fn throw<T>(&self, location: crate::util::Location) -> Result<T, super::NodeError> {
    Err(super::NodeError {
      message: self.to_string(),
      location,
    })
  }
}
impl ErrorMessage for &'static str {}
impl ErrorMessage for String {}
