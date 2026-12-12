trait ValidBuffer {
  fn as_slice(&self) -> &[u8];
}
impl ValidBuffer for Vec<u8> {
  fn as_slice(&self) -> &[u8] {
    self.as_slice()
  }
}
impl ValidBuffer for [u8] {
  fn as_slice(&self) -> &[u8] {
    self
  }
}

#[derive(Debug, Clone, Eq, Hash, Default)]
pub struct Buffer {
  data: Vec<u8>,
}
impl Buffer {
  pub fn len(&self) -> usize {
    self.data.len()
  }

  pub fn iter(&self) -> std::slice::Iter<'_, u8> {
    self.data.iter()
  }
}
impl From<Vec<u8>> for Buffer {
  fn from(value: Vec<u8>) -> Self {
    Self { data: value }
  }
}
impl From<&[u8]> for Buffer {
  fn from(value: &[u8]) -> Self {
    Self {
      data: value.to_vec(),
    }
  }
}
impl PartialEq for Buffer {
  fn eq(&self, other: &Self) -> bool {
    if self.len() != other.len() {
      return false;
    }
    for (a, b) in self.iter().zip(other.iter()) {
      if a != b {
        return false;
      }
    }
    true
  }
}

pub trait Buffable {
  fn to_buffer(&self) -> Buffer;
}

impl Buffable for u8 {
  fn to_buffer(&self) -> Buffer {
    self.to_le_bytes().to_vec().into()
  }
}

impl Buffable for i32 {
  fn to_buffer(&self) -> Buffer {
    self.to_le_bytes().to_vec().into()
  }
}

impl<T> Buffable for T
where
  T: ValidBuffer,
{
  fn to_buffer(&self) -> Buffer {
    Buffer::from(self.as_slice())
  }
}