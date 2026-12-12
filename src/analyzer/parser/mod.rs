use std::path::Path;

pub mod ast;
pub mod string;

mod errors;

use super::lexer::tokens;

pub use ast::*;

use errors::ErrorMessage as _;

use crate::{
  analyzer::OperatorType,
  util::{self, List, Location},
};

macro_rules! edit_bit {
  ($value:expr, $bit:expr, $active:expr) => {
    if $active {
      $value |= 1 << $bit
    } else {
      $value &= !(1 << $bit)
    }
  };
}

#[derive(Clone, PartialEq, Debug, Eq, Hash)]
pub enum ReservedWork {
  This,
  True,
  False,
}
impl AsRef<str> for ReservedWork {
  fn as_ref(&self) -> &str {
    match self {
      Self::This => "esto",
      Self::True => "cierto",
      Self::False => "falso",
    }
  }
}
impl ReservedWork {
  pub fn as_name(&self) -> NodeName {
    NodeName::Identifier(self.as_ref().to_string())
  }
}

#[derive(Clone, PartialEq, Debug, Eq, Hash)]
pub struct FunctionSignature {
  is_async: bool,
  is_const: bool,
  name: NodeName,
  params: util::List<(NodeName, NodeTypeAnnotation)>,
  //generics: util::List<(NodeName, NodeTypeAnnotation)>,
  return_type: NodeTypeAnnotation,
  body: NodeBlock,
  location: util::Location,
}
impl From<FunctionSignature> for ast::Node {
  fn from(func: FunctionSignature) -> ast::Node {
    ast::Node::Function {
      is_const: func.is_const,
      is_async: func.is_async,
      name: func.name,
      params: func.params,
      return_type: func.return_type,
      body: func.body,
      location: func.location,
    }
  }
}
impl<T> From<FunctionSignature> for Result<ast::Node, T> {
  fn from(func: FunctionSignature) -> Result<ast::Node, T> {
    Ok(func.into())
  }
}

#[derive(Clone, PartialEq, Debug, Eq, Hash)]
pub struct Scope(u8);
impl Scope {
  pub fn new() -> Scope {
    Scope(0)
  }
  pub fn to_byte(&self) -> u8 {
    self.0
  }
  pub fn set_module(mut self, is_module: bool) -> Self {
    edit_bit!(self.0, 0, is_module);
    self
  }
  pub fn is_module(&self) -> bool {
    self.0 & (1 << 0) != 0
  }

  pub fn set_function(mut self, is_function: bool) -> Self {
    edit_bit!(self.0, 1, is_function);
    self
  }
  pub fn is_function(&self) -> bool {
    self.0 & (1 << 1) != 0
  }

  pub fn set_loop(mut self, is_loop: bool) -> Self {
    edit_bit!(self.0, 2, is_loop);
    self
  }
  pub fn is_loop(&self) -> bool {
    self.0 & (1 << 2) != 0
  }

  pub fn set_async(mut self, is_async: bool) -> Self {
    edit_bit!(self.0, 3, is_async);
    self
  }
  pub fn is_async(&self) -> bool {
    self.0 & (1 << 3) != 0
  }

  pub fn set_class(mut self, is_class: bool) -> Self {
    edit_bit!(self.0, 4, is_class);
    self
  }
  pub fn is_class(&self) -> bool {
    self.0 & (1 << 4) != 0
  }
}

const COLOR: util::Color = util::Color::Cyan;

pub fn node_error(error: &ast::NodeError, source: &str) -> super::ErrorTypes {
  let line: usize;
  let column_node: usize;
  let message: &str;

  if error.message == errors::MISSING_TOKEN {
    line = 0;
    column_node = 0;
    message = errors::MISSING_TOKEN;
  } else {
    line = error.location.start.line + 1;
    column_node = error.location.start.column + 1;
    message = &error.message;
  }

  let content = util::get_content(
    source,
    util::Position {
      line: error.location.start.line,
      column: 0,
    },
    error.location.end,
  )
  .unwrap();
  let lines = content.lines().collect::<Vec<&str>>();
  let data_line = *lines.first().unwrap_or(&"");
  let node_value_len = if error.location.end.line == error.location.start.line {
    error.location.end.column - error.location.start.column
  } else {
    data_line.len() - error.location.start.column
  };

  let str_line = line.to_string();
  let str_init = " ".repeat(str_line.len());

  let cyan_line = COLOR.apply("|");
  let cyan_arrow = COLOR.apply("-->");

  let pre_indicator = " ".repeat(error.location.start.column);
  let indicator = if node_value_len > 0 {
    format!("{}^", "-".repeat(node_value_len))
  } else {
    "^".to_string()
  };
  let lines = [
    message.to_string(),
    format!(
      "{}{cyan_arrow} {}:{}:{}",
      str_init,
      error.location.file_name.to_string_lossy(),
      line,
      column_node
    ),
    format!("{} {cyan_line}", str_init),
    format!("{} {cyan_line} {}", COLOR.apply(&str_line), data_line),
    format!(
      "{} {cyan_line} {pre_indicator}{}",
      str_init,
      COLOR.apply(&indicator)
    ),
    format!("{} {cyan_line}", str_init),
  ];
  let joined = lines.join("\n");
  super::ErrorTypes::String(joined)
}

macro_rules! operator {
  ($self:ident, $operator:ident) => {{
    if $self.match_join_token(tokens::OPERATOR_EQUAL) {
      NodeOperator::$operator.equal()
    } else {
      NodeOperator::$operator
    }
  }};
}
pub struct Parser {
  //source: String,
  tokens: Vec<util::Token<super::TokenType>>,
  index: usize,
  file_name: Box<Path>,
  token_error: bool,
}
impl Parser {
  pub fn new(source: &str, file_name: &Path) -> Parser {
    let (tokens, token_error) = super::tokenizer(source, file_name);
    Parser {
      tokens,
      token_error,
      //source: source.to_string(),
      index: 0,
      file_name: file_name.to_path_buf().into_boxed_path(),
    }
  }
  fn is_eof(&mut self) -> bool {
    self.index >= self.tokens.len()
  }
  fn prev(&self) -> util::Token<super::TokenType> {
    let token = if self.index > 0 {
      self.tokens.get(self.index - 1)
    } else {
      None
    };
    if token.is_none() {
      return util::Token::<super::TokenType> {
        token_type: super::TokenType::Error,
        value: errors::MISSING_TOKEN.to_string(),
        location: util::Location {
          start: util::Position { line: 0, column: 0 },
          end: util::Position { line: 0, column: 0 },
          file_name: self.file_name.clone(),
        },
      };
    }
    let token = token.unwrap();
    util::Token::<super::TokenType> {
      token_type: token.token_type,
      value: token.value.clone(),
      location: token.location.clone(),
    }
  }
  fn at(&self) -> util::Token<super::TokenType> {
    let token = self.tokens.get(self.index);
    if token.is_none() {
      let location = self.prev().location;
      return util::Token::<super::TokenType> {
        token_type: super::TokenType::Error,
        value: errors::EXPECTED_TOKEN.to_string(),
        location: location,
      };
    }
    let token = token.unwrap();
    util::Token::<super::TokenType> {
      token_type: token.token_type,
      value: token.value.clone(),
      location: token.location.clone(),
    }
  }
  fn eat(&mut self) -> util::Token<super::TokenType> {
    let token = self.at();
    self.index += 1;
    token
  }
  fn spit(&mut self) -> util::Token<super::TokenType> {
    if self.index > 0 {
      self.index -= 1;
    }
    self.at()
  }
  fn next(&self) -> util::Token<super::TokenType> {
    self.look(1)
  }
  fn look(&self, movement: usize) -> util::Token<super::TokenType> {
    let token = self.tokens.get(self.index + movement);
    if token.is_none() {
      let location = self.at().location;
      return util::Token::<super::TokenType> {
        token_type: super::TokenType::Error,
        value: errors::EXPECTED_TOKEN.to_string(),
        location: location,
      };
    }
    let token = token.unwrap();
    util::Token::<super::TokenType> {
      token_type: token.token_type,
      value: token.value.clone(),
      location: token.location.clone(),
    }
  }
  fn match_token(&mut self, token_type: super::TokenType) -> bool {
    let result = self.at().token_type == token_type;
    if result {
      self.eat();
    }
    result
  }
  fn match_join_token(&mut self, token_type: super::TokenType) -> bool {
    let result = {
      let current = self.at();
      let prev = self.prev();
      current.token_type == token_type
        && current.location.start.line == prev.location.start.line
        && current.location.start.column == prev.location.end.column
    };
    if result {
      self.eat();
    }
    result
  }
  fn check_token(&mut self, token_type: super::TokenType) -> bool {
    self.at().token_type == token_type
  }
  fn check_in_tokens(&mut self, token_types: Vec<super::TokenType>) -> bool {
    token_types.iter().any(|t| self.check_token(*t))
  }
  fn expect(
    &mut self,
    token_type: super::TokenType,
    err: &'static str,
  ) -> Result<util::Token<super::TokenType>, NodeError> {
    let token = self.eat();
    if token.token_type != token_type {
      err.throw(token.location)?
    } else {
      Ok(util::Token::<super::TokenType> {
        token_type: token.token_type,
        value: token.value.clone(),
        location: token.location,
      })
    }
  }
  pub fn produce_ast(&mut self) -> Result<ast::Node, NodeError> {
    if self.token_error {
      Err(NodeError {
        message: errors::TODO.to_string(),
        location: Location {
          start: Default::default(),
          end: Default::default(),
          file_name: self.file_name.clone(),
        },
      })?
    }
    let scope = Scope::new()
      .set_module(true)
      .set_function(false)
      .set_loop(false)
      .set_async(true);
    let body = self.parse_block(scope, super::TokenType::EndOfFile)?;
    let location = body.clone().location;
    ast::Node::Module { body, location }.into()
  }
  fn parse_stmt(&mut self, scope: Scope) -> Result<ast::Node, NodeError> {
    let token_type = self.at().token_type;
    match token_type {
      super::TokenType::Keyword(key) => match key {
        // Module statements //
        super::KeywordsType::Import => {
          let location = self.eat().location;
          if !scope.is_module() {
            return errors::TODO.throw(self.eat().location);
          }
          let path = self
          .expect(super::TokenType::StringLiteral, errors::EXPECTED_LITERAL_STRING)?
          .value;
          let (name, is_lazy) = if self.match_token(super::TokenType::Keyword(super::KeywordsType::As)) {
            let name = self
              .expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?
              .value
              .to_identifier();
            if self.match_token(super::TokenType::Keyword(super::KeywordsType::Lazy)){
              (name, true)
            } else {
              (name, false)
            }
          } else {
            (NodeName::Anonymous, false)
          };
          self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
          Ok(ast::Node::Import { path, name, location, is_lazy })
        },
        super::KeywordsType::Module => {
          let location = self.eat().location;
          if !scope.is_module() {
            return errors::TODO.throw(self.eat().location);
          }
          self.expect(
            tokens::START_BLOCK_TOKEN,
            errors::EXPECTED_BRACKET_OPEN,
          )?;
          let body = self.parse_block(
            Scope::new()
              .set_async(true),
            tokens::END_BLOCK_TOKEN,
          )?;
          Ok(ast::Node::Module { body, location })
        },
        super::KeywordsType::Export => {
          let location = self.eat().location;

          if !scope.is_module() {
            return errors::TODO.throw(location);
          }

          let node = self.parse_exportable_stmt()?;
          Ok(ast::Node::Export {
            value: node.into_box(),
            location,
          })
        }

        // Exportable statements //
        super::KeywordsType::Trait
        | super::KeywordsType::Async
        // Declaration statements //
        | super::KeywordsType::Define
        | super::KeywordsType::Constant
        | super::KeywordsType::Function
        | super::KeywordsType::Struct
        | super::KeywordsType::Enum
         => self.parse_exportable_stmt(),

        // POO statements //
        super::KeywordsType::Public | super::KeywordsType::Mutable => errors::INVALID_KEYWORD.throw(self.eat().location)?,
        super::KeywordsType::Implement => {
          let location = self.eat().location;

          let mut extends = self
            .expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?
            .value
            .to_identifier();


          let class = match self.expect(super::TokenType::Keyword(super::KeywordsType::For), ""){
            Err(_) => {
              let tmp = extends;
              extends = NodeName::Anonymous;
              tmp
            }
            Ok(_) => self
            .expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?
            .value
            .to_identifier()
          };
          self.expect(
            tokens::START_BLOCK_TOKEN,
            errors::EXPECTED_CIRCULAR_BRACKET_OPEN,
          )?;

          let mut body = List::new();
          while !self.match_token(tokens::END_BLOCK_TOKEN) {
            body.push(self.parse_node_object_property(false, true)?);
          }
          Ok(ast::Node::Implement {
            object: class,
            location,
            body,
            extends,
          })
        },

        // Loop statements //
        super::KeywordsType::For => {
          let location = self.eat().location;
          self.expect(tokens::START_PAREN_TOKEN, errors::EXPECTED_CIRCULAR_BRACKET_OPEN)?;
          let scope = scope.clone().set_module(false).set_loop(true);
          let init = self.parse_stmt(scope.clone())?.into_box();
          let condition = self.parse_expr(0.0)?.into_box();
          self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
          let update = self.parse_expr(0.0)?.into_box();
          self.expect(tokens::END_PAREN_TOKEN, errors::EXPECTED_CIRCULAR_BRACKET_OPEN)?;
          self.expect(tokens::START_BLOCK_TOKEN, errors::EXPECTED_BRACKET_OPEN)?;
          let body = self.parse_block(scope, tokens::END_BLOCK_TOKEN)?;

          Ok(ast::Node::For {
            init,
            condition,
            update,
            body,
            location,
          })
        },
        super::KeywordsType::Do => {
          let location = self.eat().location;
          self.expect(tokens::START_BLOCK_TOKEN, errors::EXPECTED_BRACKET_OPEN)?;
          let body = self.parse_block(scope.clone().set_module(false).set_loop(true), tokens::END_BLOCK_TOKEN)?;

          self.expect(super::TokenType::Keyword(super::KeywordsType::While), errors::EXPECTED_KEYWORD(super::KeywordsType::While).as_ref())?;
          let condition = self.parse_expr(0.0)?.into_box();
          self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
          Ok(ast::Node::DoWhile {
            body,
            condition,
            location,
          })
        },
        super::KeywordsType::While => {
          let location = self.eat().location;
          let condition = self.parse_expr(0.0)?.into_box();
          self.expect(tokens::START_BLOCK_TOKEN, errors::EXPECTED_BRACKET_OPEN)?;
          let body = self.parse_block(scope.clone().set_module(false).set_loop(true), tokens::END_BLOCK_TOKEN)?;

          Ok(ast::Node::While {
            body,
            condition,
            location,
          })
        },
        super::KeywordsType::Continue => {
          if !scope.is_loop() {
            errors::TODO.throw(self.eat().location)?;
          }
          let location = self.eat().location;
          self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
          Ok(ast::Node::LoopEdit { action: NodeLoopEditType::Continue, location })
        },
        super::KeywordsType::Break => {
          if !scope.is_loop() {
            errors::TODO.throw(self.eat().location)?;
          }
          let location = self.eat().location;
          self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
          Ok(ast::Node::LoopEdit { action: NodeLoopEditType::Break, location })
        },

        // Control flow statements //
        super::KeywordsType::If => {
          let location = self.eat().location;
          let condition = self.parse_expr(0.0)?.into_box();
          let body = self.parse_block_expr(&scope)?;
          let else_body = if self.match_token(super::TokenType::Keyword(super::KeywordsType::Else)){
            self.parse_block_expr(&scope)?
          } else {
            NodeBlock::default(location.clone())
          };
          Ok(ast::Node::If {
            condition,
            body,
            else_body,
            location,
          })
        },
        super::KeywordsType::Try => {
          let location = self.eat().location;
          let body = self.parse_block_expr(&scope)?;
          let catch = if self.match_token(super::TokenType::Keyword(super::KeywordsType::Catch)) {
            let name = if self.check_token(super::TokenType::Identifier) {
              self.eat().value.to_identifier()
            } else {
              ast::NodeName::Anonymous
            };
            let body = self.parse_block_expr(&scope)?;
            (name, body)
          } else {
            (ast::NodeName::Anonymous, NodeBlock::default(location.clone()))
          };

          let finally = if self.match_token(super::TokenType::Keyword(super::KeywordsType::Finally)) {
            self.parse_block_expr(&scope)?
          } else {
            NodeBlock::default(location.clone())
          };
          Ok(ast::Node::Try { body, catch, finally, location })
        },
        super::KeywordsType::Throw => {
          let location = self.eat().location;
          let value = if self.match_token(tokens::SEMICOLON_TOKEN) {
            ast::Node::None.into_box()
          } else {
            self.parse_expr(0.0)?.into_box()
          };
          self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
          Ok(ast::Node::Return { value, location })
        },
        super::KeywordsType::Return => {
          let location = self.eat().location;
          if !scope.is_function() {
            return errors::TODO.throw(location);
          }
          let value = if self.match_token(tokens::SEMICOLON_TOKEN) {
            ast::Node::None.into_box()
          } else {
            self.parse_expr(0.0)?.into_box()
          };
          self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
          Ok(ast::Node::Return { value, location })
        },

        // Async statements //
        super::KeywordsType::Await => {
          let location = self.eat().location;
          if !scope.is_async() {
            return errors::TODO.throw(location);
          }
          let expression = self.parse_expr(0.0)?.into_box();
          self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
          Ok(ast::Node::Await { expression, location })
        },

        // Other statements //
        super::KeywordsType::Delete => {
          let location = self.eat().location;
          let name = self.expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?.value.to_identifier();
          self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
          Ok(ast::Node::VarDel { name, location })
        },
        super::KeywordsType::Console => {
          let location = self.eat().location;
          if self.match_token(super::TokenType::Operator(super::OperatorType::GreaterThan)) && self.match_join_token(super::TokenType::Operator(super::OperatorType::GreaterThan)) {
            let identifier = self.expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?.value.to_identifier();
            self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
            Ok(ast::Node::Console(ast::NodeConsole::Input { location, identifier }))
          } else if self.match_token(super::TokenType::Operator(super::OperatorType::LessThan)) && self.match_join_token(super::TokenType::Operator(super::OperatorType::LessThan)){
            let value = self.parse_expr(0.0)?.into_box();
            self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
            Ok(ast::Node::Console(ast::NodeConsole::Output { location, value }))
          } else {
            errors::TODO.throw(location)?
          }
        },

        // Invalid statements //
        super::KeywordsType::Catch
        | super::KeywordsType::Finally
        | super::KeywordsType::Else
        | super::KeywordsType::Lazy
        | super::KeywordsType::As
        | super::KeywordsType::Name
        | super::KeywordsType::None => errors::TODO.throw(self.eat().location)?,
      },
      super::TokenType::EndOfFile => errors::EXPECTED_TOKEN.throw(self.at().location),
      super::TokenType::None
      | super::TokenType::Error => panic!(
        "Impossible state: should not be present in the token stream. This indicates a bug in the tokenizer."
      ),
      _ => {
        let value = self.parse_expr(0.0)?;
        self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
        Ok(value)
      },
    }
  }
  fn parse_exportable_stmt(&mut self) -> Result<ast::Node, NodeError> {
    let token_type = self.at().token_type;
    match token_type {
      super::TokenType::Keyword(super::KeywordsType::Name) => {
        let location = self.eat().location;
        let name = self
          .expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?
          .value
          .to_identifier();
        self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
        Ok(ast::Node::Name { name, location })
      }
      super::TokenType::Keyword(super::KeywordsType::Define) => self.parse_define_stmt(),
      super::TokenType::Keyword(super::KeywordsType::Constant) => {
        self.eat();
        self.expect(
          super::TokenType::Keyword(super::KeywordsType::Function),
          errors::TODO,
        )?;
        self.parse_function_decl(false, false, true, false)?.into()
      }
      super::TokenType::Keyword(
        super::KeywordsType::Function
        | super::KeywordsType::Async
        | super::KeywordsType::Trait
        | super::KeywordsType::Enum
        | super::KeywordsType::Struct,
      ) => self.parse_declaration_stmt(false),
      _ => errors::TODO.throw(self.eat().location)?,
    }
  }
  /// The "is_value" parameter determines whether anonymous declarations are allowed. (valid in functions and classes)
  fn parse_declaration_stmt(&mut self, is_value: bool) -> Result<ast::Node, NodeError> {
    let token = self.eat();
    match token.token_type {
      super::TokenType::Keyword(key) => match key {
        super::KeywordsType::Function => self
          .parse_function_decl(false, is_value, false, false)?
          .into(),
        super::KeywordsType::Constant => {
          self.expect(
            super::TokenType::Keyword(super::KeywordsType::Function),
            errors::TODO,
          )?;
          self
            .parse_function_decl(false, is_value, true, false)?
            .into()
        }
        super::KeywordsType::Async => {
          self.expect(
            super::TokenType::Keyword(super::KeywordsType::Function),
            errors::EXPECTED_FUNCTION,
          )?;
          self
            .parse_function_decl(true, is_value, false, false)?
            .into()
        }
        super::KeywordsType::Struct => self.parse_struct_decl(is_value),
        super::KeywordsType::Trait => self.parse_trait_decl(is_value),
        super::KeywordsType::Enum => self.parse_enum_decl(is_value),
        _ => errors::EXPECTED_DECLARATION.throw(token.location)?,
      },
      _ => errors::EXPECTED_DECLARATION.throw(token.location)?,
    }
  }
  fn parse_enum_decl(&mut self, is_value: bool) -> Result<ast::Node, NodeError> {
    let location = self.prev().location;
    let class = self
      .expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)
      .map(|t| t.value.to_identifier())
      .or_else(|e| {
        if is_value {
          self.spit();
          Ok(Default::default())
        } else {
          Err(e)
        }
      })?;
    self.expect(
      tokens::START_BLOCK_TOKEN,
      errors::EXPECTED_CIRCULAR_BRACKET_OPEN,
    )?;
    let mut variants = List::new();
    loop {
      if self.match_token(tokens::END_BLOCK_TOKEN) {
        break;
      }
      let name = self
        .expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?
        .value
        .to_identifier();
      variants.push(name);
    }
    Ok(ast::Node::Enum {
      name: class,
      location,
      variants,
    })
  }
  fn parse_struct_decl(&mut self, is_value: bool) -> Result<ast::Node, NodeError> {
    let location = self.prev().location;
    let class = self
      .expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)
      .map(|t| t.value.to_identifier())
      .or_else(|e| {
        if is_value {
          self.spit();
          Ok(Default::default())
        } else {
          Err(e)
        }
      })?;
    let mut dependencies = List::new();
    if self.match_token(tokens::DOUBLE_DOT_TOKEN) {
      loop {
        let dependency = self.parse_type_annotation(false)?;
        dependencies.push(dependency);
        if !self.match_token(tokens::COMMA_TOKEN) {
          break;
        }
      }
    }
    self.expect(
      tokens::START_BLOCK_TOKEN,
      errors::EXPECTED_CIRCULAR_BRACKET_OPEN,
    )?;
    let mut properties = List::new();
    loop {
      if self.match_token(tokens::END_BLOCK_TOKEN) {
        break;
      }
      let is_public = self.match_token(super::TokenType::Keyword(super::KeywordsType::Public));

      let name = self
        .expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?
        .value
        .to_identifier();

      self.expect(tokens::DOUBLE_DOT_TOKEN, errors::EXPECTED_LITERAL_EXPR)?;
      let type_annotation = self.parse_type_annotation(false)?;
      properties.push((name, type_annotation, is_public));
    }
    Ok(ast::Node::Struct {
      name: class,
      location,
      properties,
    })
  }
  fn parse_trait_decl(&mut self, is_value: bool) -> Result<ast::Node, NodeError> {
    let location = self.prev().location;
    let class = self
      .expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)
      .map(|t| t.value.to_identifier())
      .or_else(|e| {
        if is_value {
          self.spit();
          Ok(Default::default())
        } else {
          Err(e)
        }
      })?;
    let mut dependencies = List::new();
    if self.match_token(tokens::DOUBLE_DOT_TOKEN) {
      loop {
        let dependency = self.parse_type_annotation(false)?;
        dependencies.push(dependency);
        if !self.match_token(tokens::COMMA_TOKEN) {
          break;
        }
      }
    }
    self.expect(
      tokens::START_BLOCK_TOKEN,
      errors::EXPECTED_CIRCULAR_BRACKET_OPEN,
    )?;
    let mut body = List::new();
    loop {
      if self.match_token(tokens::END_BLOCK_TOKEN) {
        break;
      }
      body.push(self.parse_node_object_property(false, true)?);
    }
    Ok(ast::Node::Trait {
      name: class,
      location,
      body,
    })
  }
  fn parse_node_object_property(
    &mut self,
    force_value: bool,
    is_method: bool,
  ) -> Result<NodeObjectProperty, NodeError> {
    let is_public = self.match_token(super::TokenType::Keyword(super::KeywordsType::Public));

    let (name, type_annotation, value) = if is_method {
      let is_const = self.match_token(super::TokenType::Keyword(super::KeywordsType::Constant));
      let is_async = self.match_token(super::TokenType::Keyword(super::KeywordsType::Async));
      let function = self.parse_function_decl(is_async, false, is_const, is_method)?;
      let (name, params, return_type) = {
        let function = function.clone();
        (function.name, function.params, function.return_type)
      };
      (
        name,
        NodeTypeAnnotation::Function {
          is_async,
          params,
          return_type: Box::new(return_type),
        },
        Some(Box::new(function.into())),
      )
    } else {
      let name = self
        .expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?
        .value
        .to_identifier();
      let type_annotation = if self.match_token(tokens::DOUBLE_DOT_TOKEN) {
        self.parse_type_annotation(false)?
      } else {
        NodeTypeAnnotation::Unknown
      };

      let value = if self.match_token(super::TokenType::Operator(super::OperatorType::Equals)) {
        Some(self.parse_expr(0.0)?.into_box())
      } else {
        None
      };
      (name, type_annotation, value)
    };

    let value = if force_value && value.is_none() {
      return errors::EXPECTED_LITERAL_EXPR.throw(self.at().location);
    } else {
      value.unwrap()
    };

    Ok(NodeObjectProperty {
      name,
      type_annotation,
      value,
      is_public,
    })
  }
  fn parse_function_decl(
    &mut self,
    is_async: bool,
    is_value: bool,
    is_const: bool,
    is_method: bool,
  ) -> Result<FunctionSignature, NodeError> {
    let location = self.prev().location;
    let name = self
      .expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)
      .map(|t| t.value.to_identifier())
      .or_else(|e| {
        if is_value {
          self.spit();
          Ok(Default::default())
        } else {
          Err(e)
        }
      })?;
    self.expect(
      tokens::START_PAREN_TOKEN,
      errors::EXPECTED_CIRCULAR_BRACKET_OPEN,
    )?;
    let mut params = List::new();
    while !self.match_token(tokens::END_PAREN_TOKEN) {
      let param_name = self.expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?;
      let param_type_annotation =
        if is_method && params.is_empty() && param_name.value == ReservedWork::This.as_ref() {
          NodeTypeAnnotation::Type(ReservedWork::This.as_name())
        } else if self.match_token(tokens::DOUBLE_DOT_TOKEN) {
          self.parse_type_annotation(false)?
        } else {
          NodeTypeAnnotation::Unknown
        };
      params.push((param_name.value.to_identifier(), param_type_annotation));
      if self.match_token(tokens::END_PAREN_TOKEN) {
        break;
      } else {
        self.expect(tokens::COMMA_TOKEN, errors::EXPECTED_TOKEN)?;
      }
    }
    let return_type = if self.match_token(tokens::DOUBLE_DOT_TOKEN) {
      self.parse_type_annotation(false)?
    } else {
      NodeTypeAnnotation::Unknown
    };
    self.expect(
      tokens::START_BLOCK_TOKEN,
      errors::EXPECTED_CIRCULAR_BRACKET_OPEN,
    )?;
    let body = self.parse_block(
      Scope::new()
        .set_module(false)
        .set_function(true)
        .set_loop(false)
        .set_async(is_async),
      tokens::END_BLOCK_TOKEN,
    )?;
    Ok(FunctionSignature {
      name,
      is_async,
      is_const,
      params,
      return_type,
      location,
      body,
    })
  }
  fn parse_define_stmt(&mut self) -> Result<ast::Node, NodeError> {
    let location = self.eat().location;
    let is_const = !self.check_token(super::TokenType::Keyword(super::KeywordsType::Mutable));
    let token = self.expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?;
    let name = token.value.to_identifier();
    let type_annotation = if self.match_token(tokens::DOUBLE_DOT_TOKEN) {
      self.parse_type_annotation(false)?
    } else {
      NodeTypeAnnotation::Unknown
    };
    let value = if self.match_token(tokens::OPERATOR_EQUAL) {
      self.parse_expr(0.0)?.into_box()
    } else {
      Err(NodeError {
        location: self.at().location,
        message: errors::EXPECTED_LITERAL_EXPR.to_string(),
      })?
    };
    self.expect(tokens::SEMICOLON_TOKEN, errors::EXPECTED_SEMICOLON)?;
    Ok(ast::Node::VarDecl {
      name,
      type_annotation,
      value,
      is_const,
      location,
    })
  }
  // TODO: Implement type expressions for complex type annotations
  fn parse_generic_type_annotation(&mut self) -> Result<ast::NodeTypeAnnotation, NodeError> {
    let token_type = self.at().token_type;
    match token_type {
      super::TokenType::Identifier => {
        let name = self.eat().value.to_identifier();
        let mut type_annotation =
          if self.check_token(super::TokenType::Operator(OperatorType::LessThan)) {
            let mut params = vec![];
            while !self.match_token(super::TokenType::Operator(OperatorType::GreaterThan)) {
              let param = self.parse_type_annotation(false)?;
              params.push(param);
              if self.match_token(super::TokenType::Operator(OperatorType::GreaterThan)){
                break;
              }else if !self.match_token(tokens::COMMA_TOKEN) {
                return Err(NodeError {
                  location: self.at().location,
                  message: errors::EXPECTED_TOKEN.to_string(),
                });
              }
            }
            ast::NodeTypeAnnotation::Parameter(name, params)
          } else {
            ast::NodeTypeAnnotation::Type(name)
          };
        loop {
          if self.match_token(tokens::DOUBLE_DOT_TOKEN) {
            self.expect(tokens::DOUBLE_DOT_TOKEN, errors::EXPECTED_DOUBLE_DOT)?;
            let property =
              self.expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?;
            let name = property.value.to_identifier();
            type_annotation = NodeTypeAnnotation::Member(type_annotation.into_box(), name);
          } else {
            break;
          }
        }
        Ok(type_annotation)
      }
      super::TokenType::Keyword(super::KeywordsType::Implement) => {
        self.eat();
        self.expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?;
        self.spit();
        Ok(NodeTypeAnnotation::Trait(
          self.parse_generic_type_annotation()?.into_box(),
        ))
      }
      _ => Err(NodeError {
        location: self.eat().location,
        message: errors::EXPECTED_TYPE.to_string(),
      }),
    }
  }
  fn parse_generic_type_annotation_expr(
    &mut self,
    min_bp: u8,
  ) -> Result<ast::NodeTypeAnnotation, NodeError> {
    let mut lhs = self.parse_generic_type_annotation()?;
    while !self.is_eof() {
      let op = match self.at().token_type {
        super::TokenType::Operator(OperatorType::Plus) => NodeOperator::Plus,
        super::TokenType::Operator(OperatorType::Or) => NodeOperator::Or,
        super::TokenType::Operator(OperatorType::And) => NodeOperator::And,
        _ => break,
      };
      let current_bp = match op {
        NodeOperator::Plus => 3,
        NodeOperator::Or => 2,
        NodeOperator::And => 1,
        _ => unreachable!(),
      } * 2;
      if current_bp < min_bp {
        self.spit();
        break;
      }
      let rhs = self.parse_generic_type_annotation_expr(current_bp + 1)?;

      lhs = match op {
        NodeOperator::Plus => 
          NodeTypeAnnotation::Union(lhs.into_box(), rhs.into_box()),
        NodeOperator::Or =>
          NodeTypeAnnotation::Or(lhs.into_box(), rhs.into_box()),
        NodeOperator::And =>
          NodeTypeAnnotation::And(lhs.into_box(), rhs.into_box()),
        _ => unreachable!(),
      }
    }
    Ok(lhs)
  }
  fn parse_type_annotation(
    &mut self,
    is_generic: bool,
  ) -> Result<ast::NodeTypeAnnotation, NodeError> {
    let token_type = self.at().token_type;
    if is_generic {
      self.parse_generic_type_annotation_expr(0)
    } else {
      match token_type {
        super::TokenType::Identifier => {
          let name = self.eat().value.to_identifier();
          if self.check_token(super::TokenType::Operator(OperatorType::LessThan)) {
            let mut params = vec![];
            while !self.match_token(super::TokenType::Operator(OperatorType::GreaterThan)) {
              let param = self.parse_type_annotation(false)?;
              params.push(param);
              if !self.match_token(tokens::COMMA_TOKEN) {
                break;
              }
            }
            Ok(ast::NodeTypeAnnotation::Parameter(name, params))
          } else {
            Ok(ast::NodeTypeAnnotation::Type(name))
          }
        }
        _ => Err(NodeError {
          location: self.eat().location,
          message: errors::EXPECTED_TYPE.to_string(),
        }),
      }
    }
    .or_else(|e| {
      Err(NodeError {
        location: e.location,
        message: errors::EXPECTED_TYPE.to_string(),
      })
    })
  }
  fn parse_expr(&mut self, min_bp: f32) -> Result<ast::Node, NodeError> {
    let mut lhs = self.parse_literal_expr(errors::EXPECTED_LITERAL_EXPR)?;
    while !self.is_eof() {
      let op = match self.at().token_type {
        super::TokenType::Operator(_) => {
          let op = self.parse_operator();
          match op {
            NodeOperator::Assign => {
              return Ok(ast::Node::Assignment {
                location: lhs.get_location(),
                identifier: lhs.into_box(),
                value: self.parse_expr(0.0)?.into_box(),
              })
            }
            NodeOperator::AndEqual
            | NodeOperator::ShiftLeftEqual
            | NodeOperator::ShiftRightEqual
            | NodeOperator::DivisionEqual
            | NodeOperator::ModuloEqual
            | NodeOperator::MultiplyEqual
            | NodeOperator::ExponentialEqual
            | NodeOperator::MinusEqual
            | NodeOperator::NullishEqual
            | NodeOperator::PlusEqual
            | NodeOperator::OrEqual
            | NodeOperator::TruncDivisionEqual => {
              let identifier = lhs.clone();
              return Ok(ast::Node::Assignment {
                location: identifier.get_location(),
                identifier: identifier.into_box(),
                value: ast::Node::Binary {
                  location: lhs.get_location(),
                  operator: op.unequal(),
                  left: lhs.into_box(),
                  right: self.parse_expr(0.0)?.into_box(),
                }
                .into_box(),
              });
            }
            NodeOperator::QuestionMark
            | NodeOperator::Approximate
            | NodeOperator::Not
            | NodeOperator::At => Err(NodeError {
              location: self.at().location,
              message: errors::EXPECTED_BINARY_OPERATOR.to_string(),
            })?,
            _ => op,
          }
        }
        super::TokenType::Punctuation(puntuaction) => match puntuaction {
          super::PunctuationType::Dot => {
            self.eat();
            let property =
              self.expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?;
            let name = property.value.to_identifier();
            let property_location = property.location;
            let lhs_location = lhs.get_location();
            let location = Location {
              start: lhs_location.start,
              end: property_location.end,
              file_name: self.file_name.clone(),
            };
            lhs = ast::Node::Member {
              object: lhs.into_box(),
              member: ast::Node::Identifier {
                name,
                location: property_location,
              }
              .into_box(),
              instance: false,
              computed: false,
              location,
            };
            continue;
          }
          super::PunctuationType::DoubleDot => {
            self.eat();
            self.expect(tokens::DOUBLE_DOT_TOKEN, errors::EXPECTED_DOUBLE_DOT)?;
            let property =
              self.expect(super::TokenType::Identifier, errors::EXPECTED_IDENTIFIER)?;
            let name = property.value.to_identifier();
            let property_location = property.location;
            let lhs_location = lhs.get_location();
            let location = Location {
              start: lhs_location.start,
              end: property_location.end,
              file_name: self.file_name.clone(),
            };
            lhs = ast::Node::Member {
              object: lhs.into_box(),
              member: ast::Node::Identifier {
                name,
                location: property_location,
              }
              .into_box(),
              instance: true,
              computed: false,
              location,
            };
            continue;
          }
          super::PunctuationType::CircularBracketOpen => {
            self.eat();
            let mut arguments = List::new();
            while !self.match_token(tokens::END_PAREN_TOKEN) {
              let arg = self.parse_expr(0.0)?;
              arguments.push(arg);
              if !self.match_token(tokens::COMMA_TOKEN) {
                self.expect(
                  tokens::END_PAREN_TOKEN,
                  errors::EXPECTED_CIRCULAR_BRACKET_CLOSE,
                )?;
                break;
              }
            }
            let lhs_location = lhs.get_location();
            let end_location = self.prev().location;
            let location = Location {
              start: lhs_location.start,
              end: end_location.end,
              file_name: self.file_name.clone(),
            };
            lhs = ast::Node::Call {
              location,
              callee: lhs.into_box(),
              arguments,
            };
            continue;
          }
          super::PunctuationType::QuadrateBracketOpen => {
            self.eat();
            let property = self.parse_expr(0.0)?;
            self.expect(
              tokens::END_LIST_TOKEN,
              errors::EXPECTED_SQUARE_BRACKET_CLOSE,
            )?;
            let property_location = property.get_location();
            let lhs_location = lhs.get_location();
            let location = Location {
              start: lhs_location.start,
              end: property_location.end,
              file_name: self.file_name.clone(),
            };
            lhs = ast::Node::Member {
              object: lhs.into_box(),
              member: property.into_box(),
              instance: false,
              computed: true,
              location,
            };
            continue;
          }
          super::PunctuationType::SemiColon => {
            return Ok(lhs);
          }
          _ => break,
        },
        _ => break,
      };
      let (l_bp, r_bp) = op.binding_power();
      if l_bp < min_bp {
        self.spit();
        break;
      }
      let rhs = self.parse_expr(r_bp)?;

      let lhs_location = lhs.get_location();
      let rhs_location = rhs.get_location();

      let location = Location {
        start: lhs_location.start,
        end: rhs_location.end,
        file_name: self.file_name.clone(),
      };

      lhs = ast::Node::Binary {
        operator: op,
        left: lhs.into_box(),
        right: rhs.into_box(),
        location,
      };
    }
    Ok(lhs)
  }
  fn parse_operator(&mut self) -> NodeOperator {
    let token = self.eat();
    match token.token_type {
      super::TokenType::Operator(op) => match op {
        super::OperatorType::Plus => operator!(self, Plus),
        super::OperatorType::Minus => operator!(self, Minus),
        super::OperatorType::Multiply => operator!(self, Multiply),
        super::OperatorType::Division => operator!(self, Division),
        super::OperatorType::Modulo => operator!(self, Modulo),
        super::OperatorType::And => operator!(self, And),
        super::OperatorType::Or => operator!(self, Or),
        super::OperatorType::Exponential => operator!(self, Exponential),
        super::OperatorType::Approximate => operator!(self, Approximate),
        super::OperatorType::Not => operator!(self, Not),
        super::OperatorType::Equals => operator!(self, Equal),
        super::OperatorType::LessThan => {
          if self.match_join_token(tokens::OPERATOR_LESS_THAN) {
            operator!(self, ShiftLeft)
          } else {
            operator!(self, LessThan)
          }
        }
        super::OperatorType::GreaterThan => {
          if self.match_join_token(tokens::OPERATOR_GREATER_THAN) {
            operator!(self, ShiftRight)
          } else {
            operator!(self, GreaterThan)
          }
        }
        super::OperatorType::QuestionMark => {
          if !self.match_join_token(tokens::OPERATOR_QUESTION) {
            NodeOperator::QuestionMark
          } else {
            operator!(self, Nullish)
          }
        }
        super::OperatorType::At => NodeOperator::At,
      },
      _ => panic!("Expected operator, but got {:?}", token.token_type),
    }
  }
  fn parse_literal_expr(&mut self, message: &str) -> Result<ast::Node, NodeError> {
    let token_type = self.at().token_type;
    match token_type {
      super::TokenType::Number => {
        let location = self.at().location;
        let value = self.eat().value;
        let data = value.strip_prefix("0n").unwrap_or(&value);
        let (base, digits) = data.split_once('|').unwrap_or(("10", data));
        let base = base.parse::<u8>().unwrap();
        let value = digits.to_string();
        Ok(ast::Node::Number {
          base,
          value,
          location,
        })
      }
      super::TokenType::NumberLiteral => {
        let location = self.at().location;
        Ok(ast::Node::Number {
          base: 10,
          value: self.eat().value.clone(),
          location,
        })
      }
      super::TokenType::String => Ok(super::string::complex_string(self.eat())?),
      super::TokenType::StringLiteral => {
        let location = self.at().location;
        let mut value = List::new();
        value.push(StringData::Str(self.eat().value));
        Ok(ast::Node::String { value, location })
      }
      super::TokenType::Byte => {
        use crate::util::OnError;
        let location = self.at().location;
        Ok(ast::Node::Byte {
          value: u8::from_str_radix(&self.eat().value, 2)
            .on_error(|_| self.prev())
            .on_error(|token| NodeError {
              message: if !message.is_empty() {
                message.to_string()
              } else {
                token.value
              },
              location: token.location,
            })?,
          location,
        })
      }
      super::TokenType::Identifier => {
        let location = self.at().location;
        Ok(ast::Node::Identifier {
          name: self.eat().value.to_identifier(),
          location,
        })
      }
      super::TokenType::Error => Err(NodeError {
        location: self.at().location,
        message: self.eat().value.clone(),
      }),
      super::TokenType::Punctuation(super::PunctuationType::CircularBracketOpen) => {
        self.eat();
        let value = self.parse_expr(0.0);
        self.expect(tokens::END_PAREN_TOKEN, errors::EXPECTED_CIRCULAR_BRACKET_CLOSE)?;
        value
      }
      super::TokenType::Punctuation(super::PunctuationType::RegularBracketOpen) => {
        self.eat();
        let block = self.parse_block(Scope::new(), tokens::END_BLOCK_TOKEN)?;
        Ok(ast::Node::Block(block))
      }
      super::TokenType::Operator(OperatorType::QuestionMark
        | OperatorType::And
        | OperatorType::Approximate
        | OperatorType::Not
        | OperatorType::At) => {
        let location = self.at().location;
        Ok(ast::Node::UnaryFront {
          operator: self.parse_operator(),
          operand: self.parse_expr(0.0)?.into_box(),
          location
        })
      }
      super::TokenType::Keyword(super::KeywordsType::Trait
        | super::KeywordsType::Async
        // Declaration statements //
        | super::KeywordsType::Function
        | super::KeywordsType::Constant
        | super::KeywordsType::Enum
        | super::KeywordsType::Struct) => self.parse_declaration_stmt(true),
      _ => Err(NodeError {
        location: self.eat().location,
        message: message.to_string(),
      }),
    }
  }
  fn parse_block(
    &mut self,
    scope: Scope,
    end_token_type: super::TokenType,
  ) -> Result<NodeBlock, NodeError> {
    let mut body = List::new();
    let start_location = self.at().location;
    while !self.is_eof() && !self.match_token(end_token_type) {
      let stmt = self.parse_stmt(scope.clone())?;
      body.push(stmt);
    }
    let end_location = self.at().location;
    let location = Location {
      start: start_location.start,
      end: end_location.end,
      file_name: self.file_name.clone(),
    };
    Ok(NodeBlock {
      body,
      location,
      scope,
    })
  }
  fn parse_block_expr(&mut self, scope: &Scope) -> Result<NodeBlock, NodeError> {
    let scope = scope.clone().set_module(false);
    if self.match_token(tokens::START_BLOCK_TOKEN) {
      let block = self.parse_block(scope, tokens::END_BLOCK_TOKEN)?;
      Ok(block)
    } else {
      let stmt = self.parse_stmt(scope.clone())?;
      let location = stmt.get_location();
      let mut body = List::new();
      body.push(stmt);
      Ok(NodeBlock {
        body,
        location,
        scope,
      })
    }
  }
}
