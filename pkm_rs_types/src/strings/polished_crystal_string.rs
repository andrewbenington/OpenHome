use serde::Serialize;
use std::fmt::{Display, Write};
use std::io::Read;
use std::ops::Deref;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
#[cfg(feature = "randomize")]
use rand::{
  RngExt,
  distr::{Alphanumeric, SampleString},
};

#[cfg(feature = "wasm")]
use wasm_bindgen::JsValue;
#[cfg(feature = "wasm")]
use wasm_bindgen::convert::*;
#[cfg(feature = "wasm")]
use wasm_bindgen::describe::*;
use pkm_rs_types::strings::gameboy_byte_to_char_bi_mapping::GAMEBOY_BYTE_CHAR_BI_MAPPING;
use crate::strings::SizedUtf16String;


#[derive(
  Clone,
  Copy,
  PartialEq,
  Eq,
  zerocopy::FromBytes,
  zerocopy::Unaligned,
  zerocopy::IntoBytes,
  zerocopy::KnownLayout,
  zerocopy::Immutable,
)]
#[repr(C)]
pub struct PolishedCrystalString<const N: usize> {
  raw_le: [u8; N],
}


impl<const N: usize> PolishedCrystalString<N> {
  pub const fn from_bytes(bytes: [u8; N]) -> Self {
    PolishedCrystalString { raw_le: bytes }
  }

  pub fn to_sized_utf16_string(&self) -> SizedUtf16String<N> {
    SizedUtf16String::new(self.raw_le)
  }

  pub const fn bytes(&self) -> [u8; N] {
    self.raw_le
  }

  pub fn is_empty(&self) -> bool {
    self[0] == 0 && self[1] == 0
  }

  pub fn resize<const M: usize>(&mut self) -> PolishedCrystalString<M> {
    let mut raw_le = [0u8; M];
    let end = N.min(M);
    raw_le[0..end].copy_from_slice(&self.raw_le[0..end]);

    PolishedCrystalString { raw_le }
  }

  pub fn new(this_raw_le : [u8; N]) -> Self {
    Self { raw_le : this_raw_le }
  }

}

pub fn convert_char_to_gameboy_byte(this_char: char) -> u8 {

  if !GAMEBOY_BYTE_CHAR_BI_MAPPING.contains_right(&this_char) {

    if this_char == '\0' {
      return 0x7fu8
    }
  }

  *GAMEBOY_BYTE_CHAR_BI_MAPPING.get_by_right(&this_char).unwrap()
}

impl<const N: usize> From<&str> for PolishedCrystalString<N> {
  fn from(value: &str) -> Self {
    let mut raw_le = [0; N];
    let encoded_le: Vec<u8> = value.chars().map(|c| convert_char_to_gameboy_byte(c)).collect();

    // We use N-2 to account for the null terminator
    let len = encoded_le.len();
    raw_le[..len].copy_from_slice(&encoded_le[..len]);
    raw_le[len..].fill(0);

    PolishedCrystalString { raw_le }
  }


}



impl<const N: usize> From<String> for PolishedCrystalString<N> {
  fn from(value: String) -> Self {
    PolishedCrystalString::from(value.as_str())
  }
}

impl<const N: usize> From<&PolishedCrystalString<N>> for String {
  fn from(value: &PolishedCrystalString<N>) -> Self {
    let str: String = value.raw_le
      .bytes()
      .map(|byte| convert_gameboy_byte_to_char(byte.unwrap()))
      .collect();

    String::from(str.trim())
  }
}

fn convert_gameboy_byte_to_char(byte: u8) -> char {
  *GAMEBOY_BYTE_CHAR_BI_MAPPING.get_by_left(&byte).unwrap_or(&'\0')
}

impl<const N: usize> Display for PolishedCrystalString<N> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    String::from(self).fmt(f)
  }
}

impl<const N: usize> Default for PolishedCrystalString<N> {
  fn default() -> Self {
    Self { raw_le: [0; N] }
  }
}

impl<const N: usize> Serialize for PolishedCrystalString<N> {
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: serde::Serializer,
  {
    self.to_string().serialize(serializer)
  }
}

impl<const N: usize> Deref for PolishedCrystalString<N> {
  type Target = [u8];

  fn deref(&self) -> &[u8] {
    &self.raw_le
  }
}

impl<const N: usize> std::fmt::Debug for PolishedCrystalString<N> {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    let mut byte_string = String::from("0x");
    for byte in self.raw_le {
      write!(byte_string, "{:02X}", byte)?;
    }

    f.debug_tuple(&format!("PolishedCrystalString<{N}>"))
      .field(&self.to_string())
      .field(&byte_string)
      .finish()
  }
}

#[cfg(feature = "randomize")]
impl<const N: usize> Randomize for PolishedCrystalString<N> {
  fn randomized<R: rand::Rng>(rng: &mut R) -> Self {
    let length: usize = rng.random_range(0..N);
    let utf8: String = Alphanumeric.sample_string(rng, length);
    Self::from(utf8)
  }
}

#[cfg(feature = "wasm")]
impl<const N: usize> WasmDescribe for PolishedCrystalString<N> {
  fn describe() {
    js_sys::JsString::describe()
  }
}

#[cfg(feature = "wasm")]
impl<const N: usize> IntoWasmAbi for PolishedCrystalString<N> {
  type Abi = <js_sys::JsString as IntoWasmAbi>::Abi;

  fn into_abi(self) -> Self::Abi {
    JsValue::from_str(&self.to_string()).into_abi()
  }
}

#[cfg(feature = "wasm")]
impl<const N: usize> FromWasmAbi for PolishedCrystalString<N> {
  type Abi = <js_sys::JsString as IntoWasmAbi>::Abi;

  unsafe fn from_abi(js: Self::Abi) -> Self {
    let val = unsafe { JsValue::from_abi(js) };
    Self::from(val.as_string().unwrap_or_default())
  }
}
impl <const N: usize> From<SizedUtf16String<N>> for PolishedCrystalString<N> {
  fn from(value: SizedUtf16String<N>) -> PolishedCrystalString<N> {
    PolishedCrystalString { raw_le : value.get_raw_le() }
  }
}