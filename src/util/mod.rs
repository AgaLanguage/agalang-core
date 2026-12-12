mod colors;
pub mod list;
mod multi_ref_hash;
mod tokenize;
mod buffer;
pub use buffer::{Buffable, Buffer};

pub use colors::*;
pub use list::*;
pub use multi_ref_hash::*;
pub use tokenize::*;
pub trait ToJSON {
  fn to_json(&self) -> String;
}
impl ToJSON for String {
  fn to_json(&self) -> String {
    format!(
      "\"{}\"",
      self
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
    )
    .replace('\r', "\\r")
    .replace('\t', "\\t")
    .replace('\0', "\\0")
  }
}
impl<T> ToJSON for Option<T>
where
  T: ToJSON,
{
  fn to_json(&self) -> String {
    match self {
      None => "null".to_string(),
      Some(t) => t.to_json(),
    }
  }
}
impl<T> ToJSON for Vec<T>
where
  T: ToJSON,
{
  fn to_json(&self) -> String {
    let mut data = String::new();
    data.push('[');
    let mut is_first = true;
    for item in self {
      if !is_first {
        data.push(',');
      }
      data.push_str(&item.to_json());
      is_first = false;
    }
    data.push(']');
    data
  }
}
impl<K, T> ToJSON for std::collections::HashMap<K, T>
where
  T: ToJSON,
  K: ToString,
{
  fn to_json(&self) -> String {
    let mut json = String::new();
    json.push('{');
    let mut is_first = true;
    for (key, value) in self.iter() {
      if is_first {
        is_first = false;
      } else {
        json.push(',');
      }
      json.push_str(&key.to_string().to_json());
      json.push(':');
      json.push_str(&value.to_json());
    }
    json.push('}');
    json
  }
}

impl ToJSON for () {
  fn to_json(&self) -> String {
    "null".to_string()
  }
}

pub fn is_valid_char(valid_chars: &str, eval_char: char) -> bool {
  for c in valid_chars.chars() {
    if c == eval_char {
      return true;
    }
  }
  false
}
pub fn get_content(text: &str, start: Position, end: Position) -> Option<String> {
  if start >= end {
    return None;
  }
  let mut string = String::new();
  let lines = text.lines();
  for (line_number, line) in lines.enumerate() {
    if start.line > line_number {
      continue;
    }
    if end.line < line_number {
      break;
    }
    for (char_number, char) in line.char_indices() {
      if start.column > char_number {
        continue;
      }
      if end.column < char_number {
        break;
      }
      string.push(char);
    }
  }
  Some(string)
}
pub trait OnError<T, E, V> {
  fn on_error(self, error: impl FnOnce(V) -> E) -> Result<T, E>;
}
impl<T, E> OnError<T, E, Option<T>> for Option<T> {
  fn on_error(self, error: impl FnOnce(Option<T>) -> E) -> Result<T, E> {
    match self {
      Some(v) => Ok(v),
      None => Err(error(None)),
    }
  }
}
impl<T, E, V> OnError<T, E, V> for Result<T, V> {
  fn on_error(self, error: impl FnOnce(V) -> E) -> Result<T, E> {
    match self {
      Ok(v) => Ok(v),
      Err(e) => Err(error(e)),
    }
  }
}

pub trait OnSome<T, V> {
  fn on_some_option(self, ok: impl FnOnce(T) -> Option<V>) -> Option<V>;
}

impl<T, V> OnSome<T, V> for Option<T> {
  fn on_some_option(self, ok: impl FnOnce(T) -> Option<V>) -> Option<V> {
    match self {
      Some(t) => ok(t),
      None => None,
    }
  }
}

pub trait Valuable<O = Self> {
  fn clone_ok<E>(&self) -> Result<O, E>;
  fn _clone_err<T>(&self) -> Result<T, O>;
  fn _clone_option(&self) -> Option<O>;
}
impl<O, I> Valuable<O> for I
where
  I: Clone,
  O: From<I>,
{
  fn clone_ok<E>(&self) -> Result<O, E> {
    let v: O = From::from(self.clone());
    Ok(v)
  }
  fn _clone_err<E>(&self) -> Result<E, O> {
    let v: O = From::from(self.clone());
    Err(v)
  }
  fn _clone_option(&self) -> Option<O> {
    let v: O = From::from(self.clone());
    Some(v)
  }
}

/// Nos asegura que el clon del valor puede mutar el valor orignal
/// El objetivo es tener certeza de la mutabilidad de un clon
pub trait MutClone: Clone {}
impl<T> MutClone for Option<T> where T: MutClone {}
impl<T, E> MutClone for Result<T, E>
where
  T: MutClone,
  E: MutClone,
{
}

// String sera tratado como primtivo apesar de no serlo
impl MutClone for String {}
