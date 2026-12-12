#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum OperatorType {
  /// +
  Plus,
  /// -
  Minus,
  /// *
  Multiply,
  /// /
  Division,
  /// %
  Modulo,
  /// &
  And,
  /// |
  Or,
  /// ^
  Exponential,
  /// ~
  Approximate,
  /// !
  Not,
  /// =
  Equals,
  /// <
  LessThan,
  /// >
  GreaterThan,
  /// ?
  QuestionMark,
  /// @
  At,
}
impl OperatorType {
  #[allow(dead_code)]
  pub const fn as_str(&self) -> &str {
    match self {
      Self::Plus => "+",
      Self::Minus => "-",
      Self::Multiply => "*",
      Self::Division => "/",
      Self::Modulo => "%",
      Self::And => "&",
      Self::Or => "|",
      Self::Exponential => "^",
      Self::Approximate => "~",
      Self::Not => "!",
      Self::Equals => "=",
      Self::LessThan => "<",
      Self::GreaterThan => ">",
      Self::QuestionMark => "?",
      Self::At => "@",
    }
  }
  pub fn from(c: char) -> Self {
    match c {
      '+' => Self::Plus,
      '-' => Self::Minus,
      '*' => Self::Multiply,
      '/' => Self::Division,
      '%' => Self::Modulo,
      '&' => Self::And,
      '|' => Self::Or,
      '^' => Self::Exponential,
      '~' => Self::Approximate,
      '!' => Self::Not,
      '=' => Self::Equals,
      '<' => Self::LessThan,
      '>' => Self::GreaterThan,
      '?' => Self::QuestionMark,
      '@' => Self::At,
      _ => panic!("Invalid operator character: {}", c),
    }
  }
}
