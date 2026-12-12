use super::{OperatorType, PunctuationType, TokenType};

pub const START_BLOCK_TOKEN: TokenType =
  TokenType::Punctuation(PunctuationType::RegularBracketOpen);
pub const END_BLOCK_TOKEN: TokenType = TokenType::Punctuation(PunctuationType::RegularBracketClose);
pub const START_PAREN_TOKEN: TokenType =
  TokenType::Punctuation(PunctuationType::CircularBracketOpen);
pub const END_PAREN_TOKEN: TokenType =
  TokenType::Punctuation(PunctuationType::CircularBracketClose);
pub const START_LIST_TOKEN: TokenType =
  TokenType::Punctuation(PunctuationType::QuadrateBracketOpen);
pub const END_LIST_TOKEN: TokenType = TokenType::Punctuation(PunctuationType::QuadrateBracketClose);
pub const DOUBLE_DOT_TOKEN: TokenType = TokenType::Punctuation(PunctuationType::DoubleDot);
pub const COMMA_TOKEN: TokenType = TokenType::Punctuation(PunctuationType::Comma);
pub const SEMICOLON_TOKEN: TokenType = TokenType::Punctuation(PunctuationType::SemiColon);

pub const OPERATOR_QUESTION: TokenType = TokenType::Operator(OperatorType::QuestionMark);
pub const OPERATOR_EQUAL: TokenType = TokenType::Operator(OperatorType::Equals);
pub const OPERATOR_LESS_THAN: TokenType = TokenType::Operator(OperatorType::LessThan);
pub const OPERATOR_GREATER_THAN: TokenType = TokenType::Operator(OperatorType::GreaterThan);
