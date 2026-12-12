use std::path::PathBuf;

use crate::{
  analyzer::{parser::Scope, KeywordsType, TokenType},
  util,
};

impl<T> From<Node> for Result<Node, T> {
  fn from(node: Node) -> Result<Node, T> {
    Ok(node)
  }
}
impl<T, U> From<Node> for Result<Result<Node, T>, U> {
  fn from(node: Node) -> Result<Result<Node, T>, U> {
    Ok(Ok(node))
  }
}
pub type BNode = Box<Node>;
#[derive(Clone, PartialEq, Debug, Default, Eq, Hash)]
pub enum Node {
  #[default]
  None,
  Module {
    body: NodeBlock,
    location: util::Location,
  },

  // Literals //
  String {
    value: util::List<StringData>,
    location: util::Location,
  },
  Number {
    base: u8,
    value: String,
    location: util::Location,
  },
  Object {
    properties: util::List<(NodeName, BNode)>,
    location: util::Location,
  },
  Array {
    elements: util::List<BNode>,
    location: util::Location,
  },
  Byte {
    value: u8,
    location: util::Location,
  },
  Identifier {
    name: NodeName,
    location: util::Location,
  },

  // Statements //
  VarDecl {
    name: NodeName,
    type_annotation: NodeTypeAnnotation,
    value: BNode,
    is_const: bool,
    location: util::Location,
  },
  VarDel {
    name: NodeName,
    location: util::Location,
  },
  Name {
    name: NodeName,
    location: util::Location,
  },
  Assignment {
    identifier: BNode,
    value: BNode,
    location: util::Location,
  },
  Struct {
    name: NodeName,
    //generics: util::List<(NodeName, NodeTypeAnnotation)>,
    properties: util::List<(NodeName, NodeTypeAnnotation, bool)>,
    location: util::Location,
  },
  Enum {
    name: NodeName,
    variants: util::List<NodeName>,
    location: util::Location,
  },
  Trait {
    name: NodeName,
    //generics: util::List<(NodeName, NodeTypeAnnotation)>,
    body: util::List<NodeObjectProperty>,
    location: util::Location,
  },
  Implement {
    object: NodeName,
    extends: NodeName,
    //generics: util::List<(NodeName, NodeTypeAnnotation)>,
    body: util::List<NodeObjectProperty>,
    location: util::Location,
  },
  Function {
    is_async: bool,
    is_const: bool,
    name: NodeName,
    params: util::List<(NodeName, NodeTypeAnnotation)>,
    //generics: util::List<(NodeName, NodeTypeAnnotation)>,
    return_type: NodeTypeAnnotation,
    body: NodeBlock,
    location: util::Location,
  },
  If {
    condition: BNode,
    body: NodeBlock,
    else_body: NodeBlock,
    location: util::Location,
  },
  Import {
    path: String,
    is_lazy: bool,
    name: NodeName,
    location: util::Location,
  },
  Export {
    value: BNode,
    location: util::Location,
  },
  For {
    init: BNode,
    condition: BNode,
    update: BNode,
    body: NodeBlock,
    location: util::Location,
  },
  While {
    condition: BNode,
    body: NodeBlock,
    location: util::Location,
  },
  DoWhile {
    condition: BNode,
    body: NodeBlock,
    location: util::Location,
  },
  Try {
    body: NodeBlock,
    catch: (NodeName, NodeBlock),
    finally: NodeBlock,
    location: util::Location,
  },
  Throw {
    value: BNode,
    location: util::Location,
  },
  Block(NodeBlock),
  Await {
    expression: BNode,
    location: util::Location,
  },
  Lazy {
    expression: BNode,
    location: util::Location,
  },
  Console(NodeConsole),

  // Expressions //
  UnaryFront {
    operator: NodeOperator,
    operand: BNode,
    location: util::Location,
  },
  Binary {
    operator: NodeOperator,
    left: BNode,
    right: BNode,
    location: util::Location,
  },
  Member {
    object: BNode,
    member: BNode,
    instance: bool,
    computed: bool,
    location: util::Location,
  },
  Call {
    callee: BNode,
    arguments: util::List<Node>,
    location: util::Location,
  },
  Return {
    value: BNode,
    location: util::Location,
  },
  LoopEdit {
    action: NodeLoopEditType,
    location: util::Location,
  },
}

#[derive(Clone, PartialEq, Debug, Eq, Hash, Default)]
pub enum NodeName {
  Identifier(String),
  #[default]
  Anonymous,
}
impl AsRef<str> for NodeName {
  fn as_ref(&self) -> &str {
    match self {
      NodeName::Identifier(name) => name.as_str(),
      NodeName::Anonymous => "<anónimo>",
    }
  }
}

impl Node {
  pub fn is_none(&self) -> bool {
    matches!(self, Self::None)
  }
  pub fn is_identifier(&self) -> bool {
    matches!(self, Self::Identifier { .. })
  }
  pub fn get_identifier(&self) -> &NodeName {
    match self {
      Node::Identifier { name, .. } => name,
      _ => &NodeName::Anonymous,
    }
  }
  pub fn into_box(self) -> BNode {
    Box::new(self)
  }
  pub fn get_location(&self) -> util::Location {
    match self {
      Node::Await { location, .. }
      | Node::Lazy { location, .. }
      | Node::Byte { location, .. }
      | Node::Module { location, .. }
      | Node::String { location, .. }
      | Node::Number { location, .. }
      | Node::Object { location, .. }
      | Node::Array { location, .. }
      | Node::Implement { location, .. }
      | Node::Identifier { location, .. }
      | Node::Name { location, .. }
      | Node::VarDel { location, .. }
      | Node::VarDecl { location, .. }
      | Node::Assignment { location, .. }
      | Node::Struct { location, .. }
      | Node::Enum { location, .. }
      | Node::Trait { location, .. }
      | Node::While { location, .. }
      | Node::DoWhile { location, .. }
      | Node::Try { location, .. }
      | Node::Function { location, .. }
      | Node::If { location, .. }
      | Node::Import { location, .. }
      | Node::Export { location, .. }
      | Node::Throw { location, .. }
      | Node::UnaryFront { location, .. }
      | Node::Binary { location, .. }
      | Node::Member { location, .. }
      | Node::Call { location, .. }
      | Node::Return { location, .. }
      | Node::LoopEdit { location, .. }
      | Node::For { location, .. } => location.clone(),
      Node::Block(node) => node.location.clone(),
      Node::Console(node) => match node {
        NodeConsole::Input { location, .. } => location,
        NodeConsole::Output { location, .. } => location,
        NodeConsole::Full { location, .. } => location,
      }
      .clone(),
      Node::None => util::Location {
        start: util::Position { line: 0, column: 0 },
        end: util::Position { line: 0, column: 0 },
        file_name: PathBuf::from("<Modulo Nativo>").into_boxed_path(),
      },
    }
  }
  pub fn get_file(&self) -> PathBuf {
    self.get_location().file_name.to_path_buf()
  }
  #[allow(dead_code)]
  fn get_type(&self) -> &str {
    match self {
      Node::Enum { .. } => "Enum",
      Node::Lazy { .. } => "Lazy",
      Node::Await { .. } => "Await",
      Node::Byte { .. } => "Byte",
      Node::Module { .. } => "Program",
      Node::String { .. } => "String",
      Node::Number { .. } => "Number",
      Node::Object { .. } => "Object",
      Node::Array { .. } => "List",
      Node::Implement { .. } => "Implement",
      Node::Identifier { .. } => "Identifier",
      Node::VarDecl { .. } => "Variable",
      Node::VarDel { .. } => "DeleteVariable",
      Node::Name { .. } => "Name",
      Node::Assignment { .. } => "Assignament",
      Node::Struct { .. } => "Class",
      Node::Trait { .. } => "Trait",
      Node::While { .. } => "While",
      Node::DoWhile { .. } => "DoWhile",
      Node::Try { .. } => "Try",
      Node::Function { .. } => "Function",
      Node::If { .. } => "If",
      Node::Import { .. } => "Import",
      Node::Export { .. } => "Export",
      Node::UnaryFront { .. } => "UnaryOperator",
      Node::Binary { .. } => "BinaryOperator",
      Node::Member { .. } => "Member",
      Node::Call { .. } => "Call",
      Node::Return { .. } => "Return",
      Node::LoopEdit { .. } => "LoopEditor",
      Node::For { .. } => "For",
      Node::Block(..) => "Block",
      Node::None => "None",
      Node::Console { .. } => "Console",
      Node::Throw { .. } => "Throw",
    }
  }
}

impl NodeBlock {
  fn join(&self, separator: &str) -> String {
    self.body.map_ref(|node| node.to_string()).join(separator)
  }
}
impl std::fmt::Display for NodeName {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      NodeName::Identifier(name) => write!(f, "{}", name),
      NodeName::Anonymous => write!(f, "<anónimo>"),
    }
  }
}
impl std::fmt::Display for NodeBlock {
  fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
    let str_body = self.body.map_ref(|node| node.to_string()).join("\n");
    write!(f, "{}", data_format(str_body))
  }
}
impl std::fmt::Display for Node {
  fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
    let str = match self {
      Node::Lazy { expression, .. } => format!("NodeLazy:\n  {}", expression),
      Node::Await { expression, .. } => format!("NodeAwait:\n  {}", expression),
      Node::Byte { value, .. } => format!("NodeByte: {}", value),
      Node::Block(node) => node.body.to_string(),
      Node::Module { body, .. } => format!("NodeProgram:\n{}", data_format(body.to_string())),
      Node::String { value, .. } => {
        let str_value = value.map_ref(|data| match data {
          StringData::Str(str) => format!("\"{}\"", str).replace("\n", "\\n"),
          StringData::Id(id) => id.to_string(),
        });
        format!("NodeString: {}", str_value)
      }
      Node::Number { base, value, .. } => {
        format!("NodeNumber: {} en base {}", value, base)
      }
      Node::Object { properties, .. } => {
        let str_properties = properties.map_ref(|(name, value)| format!("  {}: {}", name, value));
        format!(
          "NodeObject: {{\n{}\n}}",
          data_format(str_properties.join(",\n"))
        )
      }
      Node::Array { elements, .. } => {
        let str_elements = elements.map_ref(|element| format!("  {}", element));
        format!("NodeArray: [\n{}\n]", data_format(str_elements.join(",\n")))
      }
      Node::Enum { variants, .. } => format!(
        "NodeEnum: {}",
        variants.map_ref(|v| format!("{}", v)).join(", ")
      ),
      Node::Identifier { name, .. } => format!("NodeIdentifier: {name}"),
      Node::VarDel { name, .. } => format!("NodeVarDel: {name}"),
      Node::VarDecl {
        name,
        is_const,
        value,
        type_annotation,
        ..
      } => {
        let keyword = if *is_const {
          KeywordsType::Constant
        } else {
          KeywordsType::Define
        };
        let keyword = keyword.as_str();
        format!(
          "NodeVarDecl: {keyword} {name}: {type_annotation}\n{}",
          data_format(value.to_string())
        )
      }
      Node::Assignment {
        identifier, value, ..
      } => format!(
        "NodeAssignment: {identifier}\n{}",
        data_format(value.to_string())
      ),
      Node::Name { name, .. } => format!("NodeName: {name}"),
      Node::Struct {
        properties, name, ..
      } => {
        let str_body = properties.map_ref(|p| format!("  {}: {}", p.0, p.1));
        format!("NodeClass: {name}\n{}", data_format(str_body.join("\n")))
      }
      Node::Trait { body, name, .. } => {
        let str_body = body.map_ref(|p| {
          format!(
            "  {}{}: {} = {}",
            if p.is_public { "public " } else { "" },
            p.name,
            p.type_annotation,
            p.value
          )
        });
        format!("NodeClass: {name}\n{}", data_format(str_body.join("\n")))
      }
      Node::Implement {
        object: class,
        extends,
        ..
      } => {
        format!(
          "NodeImplement: {class}\n{}",
          data_format(extends.to_string())
        )
      }
      Node::While {
        body, condition, ..
      }
      | Node::DoWhile {
        body, condition, ..
      } => format!(
        "NodeWhile:\n{}\n  <==>\n{}",
        data_format(condition.to_string()),
        data_format(body.join("\n"))
      ),
      Node::Try {
        body,
        catch,
        finally,
        ..
      } => {
        let str_catch = format!("NodeTryCatch: {}:\n{}", catch.0, catch.1);
        let str_finally = format!("NodeTryFinally:\n{finally}");
        format!(
          "NodeTry:\n  {}\n  <==>\n{}\n  <==>\n{}",
          body,
          data_format(str_catch),
          data_format(str_finally)
        )
      }
      Node::Function {
        name, params, body, ..
      } => {
        let str_params = params
          .map_ref(|(arg, type_annotation)| format!("{arg}: {type_annotation}"))
          .join(", ");
        format!(
          "NodeFunction: {name} ({str_params})\n{}",
          data_format(body.join("\n"))
        )
      }
      Node::If {
        condition,
        body,
        else_body,
        ..
      } => {
        let str_else_body = format!("\n  <==>\n{}", data_format(else_body.join("\n")));
        format!(
          "NodeIf:\n{}\n  <==>\n{}{}",
          data_format(condition.to_string()),
          data_format(body.join("\n")),
          str_else_body
        )
      }
      Node::Import { name, path, .. } => match &name {
        NodeName::Identifier(identifier) => format!("NodeImport: {path} como {identifier}"),
        NodeName::Anonymous => format!("NodeImport: {path}"),
      },
      Node::Export { value, .. } | Node::Throw { value, .. } => {
        format!("NodeValue: \n{}", data_format(value.to_string()))
      }
      Node::For {
        init,
        condition,
        update,
        body,
        ..
      } => format!(
        "NodeFor: \n{}\n{}\n{}\n  <==>\n{}",
        data_format(init.to_string()),
        data_format(condition.to_string()),
        data_format(update.to_string()),
        data_format(body.join("\n"))
      ),
      Node::UnaryFront {
        operator, operand, ..
      } => format!(
        "NodeUnary: \"{operator:?}\" para {{\n{}\n}}",
        data_format(operand.to_string())
      ),
      Node::Binary {
        left,
        operator,
        right,
        ..
      } => format!(
        "NodeBinary:\n{}\n {operator:?}\n{}",
        data_format(left.to_string()),
        data_format(right.to_string())
      ),
      Node::Member { object, member, .. } => format!(
        "NodeMember:\n{}\n{}",
        data_format(object.to_string()),
        data_format(member.to_string())
      ),
      Node::Call {
        callee, arguments, ..
      } => {
        let str_arguments = arguments
          .map_ref(|argument| format!("  {}", argument))
          .join("\n");
        format!(
          "NodeCall:\n{}\n  ({})",
          data_format(callee.to_string()),
          data_format(str_arguments)
        )
      }
      Node::Return { value, .. } => format!("NodeReturn:\n{}", data_format(value.to_string())),
      Node::LoopEdit { action, .. } => format!(
        "NodeLoopEdit: {}",
        match action {
          NodeLoopEditType::Break => "break",
          NodeLoopEditType::Continue => "continue",
        }
      ),
      Node::None => "NodeNone".to_string(),
      Node::Console(NodeConsole::Input { identifier, .. }) => {
        format!("NodeConsole: Input ({identifier})")
      }
      Node::Console(NodeConsole::Output { value, .. }) => {
        format!("NodeConsole: Output\n{}", data_format(value.to_string()))
      }
      Node::Console(NodeConsole::Full {
        identifier, value, ..
      }) => format!(
        "NodeConsole: Output\n{}\nInput ({identifier})",
        data_format(value.to_string())
      ),
    };
    write!(f, "{}", str)
  }
}
impl std::fmt::Display for NodeOperator {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let str = match self {
      Self::LessThan => "<",
      Self::LessThanOrEqual => "<=",
      Self::ShiftLeft => "<<",
      Self::ShiftLeftEqual => "<<=",
      Self::GreaterThan => ">",
      Self::GreaterThanOrEqual => ">=",
      Self::ShiftRight => ">>",
      Self::ShiftRightEqual => ">>=",
      Self::Equal => "==",
      Self::Plus => "+",
      Self::PlusEqual => "+=",
      Self::Minus => "-",
      Self::MinusEqual => "-",
      Self::Multiply => "*",
      Self::MultiplyEqual => "*=",
      Self::Modulo => "%",
      Self::ModuloEqual => "%=",
      Self::Exponential => "^",
      Self::ExponentialEqual => "^=",
      Self::Division => "/",
      Self::DivisionEqual => "/=",
      Self::TruncDivision => "//",
      Self::TruncDivisionEqual => "//=",
      Self::QuestionMark => "?",
      Self::Nullish => "??",
      Self::NullishEqual => "??=",
      Self::And => "&",
      Self::AndEqual => "&=",
      Self::Or => "||",
      Self::OrEqual => "||=",
      Self::Approximate => "~",
      Self::ApproximateEqual => "~=",
      Self::Not => "!",
      Self::NotEqual => "!=",
      Self::Assign => "=",
      Self::PipeLine => "|>",
      Self::At => "@",
    };
    write!(f, "{}", str)
  }
}
impl std::fmt::Display for NodeTypeAnnotation {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let str = match self {
      NodeTypeAnnotation::Member(object, member) => format!("{}::{}", object, member),
      NodeTypeAnnotation::Parameter(name, params) => {
        let str_type_annotations = params
          .iter().map(|type_annotation| format!("{type_annotation}"))
          .collect::<Vec<String>>()
          .join(", ");
        format!("{name}<{str_type_annotations}>")
      }
      NodeTypeAnnotation::Const(node) => format!("const {}", node),
      NodeTypeAnnotation::Type(identifier) => identifier.to_string(),
      NodeTypeAnnotation::Trait(identifier) => format!("impl {}", identifier.to_string()),
      NodeTypeAnnotation::Or(a, b) => format!("{} | {}", a, b),
      NodeTypeAnnotation::Union(a, b) => format!("{} & {}", a, b),
      NodeTypeAnnotation::And(a, b) => format!("{} + {}", a, b),
      NodeTypeAnnotation::Function {
        is_async,
        params,
        return_type,
      } => {
        let str_params = params
          .map_ref(|(arg, type_annotation)| format!("{arg}: {type_annotation}"))
          .join(", ");
        format!(
          "{}({str_params}): {return_type}",
          if *is_async { "async " } else { "" }
        )
      }
      NodeTypeAnnotation::Unknown => "Unknown".to_string(),
    };
    write!(f, "{}", str)
  }
}

fn data_format(data: String) -> String {
  data
    .split("\n")
    .map(|line| format!("  {}", line))
    .collect::<Vec<String>>()
    .join("\n")
}
#[derive(Clone, PartialEq, Debug, Eq, Hash)]
pub enum NodeConsole {
  Output {
    value: BNode,
    location: util::Location,
  },
  Input {
    location: util::Location,
    identifier: NodeName,
  },
  Full {
    value: BNode,
    location: util::Location,
    identifier: NodeName,
  },
}
#[derive(Clone, PartialEq, Debug, Eq, Hash)]
pub struct NodeBlock {
  pub body: util::List<Node>,
  pub scope: Scope,
  pub location: util::Location,
}
impl NodeBlock {
  #[allow(dead_code)]
  fn len(&self) -> usize {
    self.body.len()
  }
  #[allow(dead_code)]
  fn is_empty(&self) -> bool {
    self.body.is_empty()
  }
  #[allow(dead_code)]
  fn into_node(self) -> Node {
    Node::Block(self)
  }
  #[allow(dead_code)]
  fn to_node(&self) -> Node {
    Node::Block(self.clone())
  }
  #[allow(dead_code)]
  fn iter(&'_ self) -> std::slice::Iter<'_, Node> {
    self.body.iter()
  }
  pub fn default(location: util::Location) -> Self {
    Self {
      body: util::List::new(),
      scope: Scope::new(),
      location,
    }
  }
}
impl IntoIterator for NodeBlock {
  type Item = Node;
  type IntoIter = std::vec::IntoIter<Node>;
  fn into_iter(self) -> Self::IntoIter {
    self.body.into_iter()
  }
}

#[derive(Clone, PartialEq, Debug, Eq, Hash)]
pub enum StringData {
  Str(String),
  Id(NodeName),
}

#[derive(Clone, PartialEq, Debug, Eq, Hash)]
pub struct NodeError {
  pub message: String,
  pub location: util::Location,
}
impl NodeError {
  #[allow(dead_code)]
  fn new(token: &util::Token<TokenType>, message: Option<String>) -> Self {
    Self {
      location: token.location.clone(),
      message: match message {
        Some(msg) => msg,
        None => format!("Error en {}", token.value),
      },
    }
  }
}
#[derive(Clone, PartialEq, Debug, Eq, Hash, Copy)]
pub enum NodeOperator {
  /// <
  LessThan,
  /// <=
  LessThanOrEqual,
  /// <<
  ShiftLeft,
  /// <<=
  ShiftLeftEqual,
  /// >
  GreaterThan,
  /// >=
  GreaterThanOrEqual,
  /// >>
  ShiftRight,
  /// >>=
  ShiftRightEqual,
  /// +
  Plus,
  /// +=
  PlusEqual,
  /// -
  Minus,
  /// -=
  MinusEqual,
  /// *
  Multiply,
  /// *=
  MultiplyEqual,
  /// %
  Modulo,
  /// %=
  ModuloEqual,
  /// ^
  Exponential,
  /// ^=
  ExponentialEqual,
  /// /
  Division,
  /// /=
  DivisionEqual,
  /// //
  TruncDivision,
  /// //=
  TruncDivisionEqual,
  /// ?
  QuestionMark,
  /// ??
  Nullish,
  /// ??=
  NullishEqual,
  /// &
  And,
  /// &=
  AndEqual,
  /// |
  Or,
  /// |=
  OrEqual,
  /// ~
  Approximate,
  /// ~=
  ApproximateEqual,
  /// !
  Not,
  /// !=
  NotEqual,
  /// =
  Assign,
  /// ==
  Equal,
  /// |>
  PipeLine,
  /// @
  At,
}
impl NodeOperator {
  pub fn equal(&self) -> Self {
    match self {
      Self::LessThan => Self::LessThanOrEqual,
      Self::ShiftLeft => Self::ShiftLeftEqual,
      Self::GreaterThan => Self::GreaterThanOrEqual,
      Self::ShiftRight => Self::ShiftRightEqual,
      Self::Plus => Self::PlusEqual,
      Self::Minus => Self::MinusEqual,
      Self::Multiply => Self::MultiplyEqual,
      Self::Modulo => Self::ModuloEqual,
      Self::Exponential => Self::ExponentialEqual,
      Self::Division => Self::DivisionEqual,
      Self::TruncDivision => Self::TruncDivisionEqual,
      Self::Nullish => Self::NullishEqual,
      Self::And => Self::AndEqual,
      Self::Or => Self::OrEqual,
      Self::Approximate => Self::ApproximateEqual,
      Self::Not => Self::NotEqual,
      Self::Assign => Self::Equal,
      _ => *self,
    }
  }
  pub fn unequal(&self) -> Self {
    match self {
      Self::ShiftLeftEqual => Self::ShiftLeft,
      Self::ShiftRightEqual => Self::ShiftRight,
      Self::PlusEqual => Self::Plus,
      Self::MinusEqual => Self::Minus,
      Self::MultiplyEqual => Self::Multiply,
      Self::ModuloEqual => Self::Modulo,
      Self::ExponentialEqual => Self::Exponential,
      Self::DivisionEqual => Self::Division,
      Self::TruncDivisionEqual => Self::TruncDivision,
      Self::NullishEqual => Self::Nullish,
      Self::AndEqual => Self::And,
      Self::OrEqual => Self::Or,
      Self::NotEqual => Self::Not,
      _ => *self,
    }
  }
  pub fn binding_power(&self) -> (f32, f32) {
    match self {
      Self::Plus | Self::Minus => (1.0, 1.1),
      Self::Multiply | Self::Division | Self::Modulo | Self::TruncDivision => (2.0, 2.1),
      Self::Exponential => (3.1, 3.0),

      Self::ShiftLeft | Self::ShiftRight => (4.1, 4.0),

      Self::Nullish => (5.0, 5.1),

      Self::ApproximateEqual
      | Self::LessThan
      | Self::LessThanOrEqual
      | Self::GreaterThan
      | Self::GreaterThanOrEqual => (6.0, 6.1),
      Self::Or => (7.0, 7.1),
      Self::And => (8.0, 8.1),

      Self::PipeLine => (9.0, 9.1),

      Self::Equal | Self::NotEqual => (10.0, 10.1),
      _ => panic!("Operador binario desconocido: {:?}", self),
    }
  }
}
#[derive(Clone, PartialEq, Debug, Eq, Hash)]
pub enum NodeLoopEditType {
  Break,
  Continue,
}
#[derive(Clone, PartialEq, Debug, Eq, Hash)]
pub struct NodeObjectProperty {
  pub name: NodeName,
  pub value: BNode,
  pub type_annotation: NodeTypeAnnotation,
  pub is_public: bool,
}

#[derive(Clone, PartialEq, Debug, Eq, Hash, Default)]
pub enum NodeTypeAnnotation {
  Const(BNode),
  Function {
    is_async: bool,
    params: util::List<(NodeName, NodeTypeAnnotation)>,
    return_type: Box<NodeTypeAnnotation>,
  },
  Trait(Box<NodeTypeAnnotation>),
  Type(NodeName),
  Or(Box<NodeTypeAnnotation>, Box<NodeTypeAnnotation>),
  Union(Box<NodeTypeAnnotation>, Box<NodeTypeAnnotation>),
  And(Box<NodeTypeAnnotation>, Box<NodeTypeAnnotation>),
  Parameter(NodeName, Vec<NodeTypeAnnotation>),
  Member(Box<NodeTypeAnnotation>, NodeName),
  #[default]
  Unknown,
}
impl NodeTypeAnnotation {
  pub fn into_box(self) -> Box<Self> {
    Box::new(self)
  }
}

pub trait ToIdentifier {
  fn to_identifier(&self) -> NodeName;
}
impl ToIdentifier for String {
  fn to_identifier(&self) -> NodeName {
    NodeName::Identifier(self.clone())
  }
}
