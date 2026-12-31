use getrandom::rand_core::Rng;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
#[cfg(feature = "randomize")]
use rand::RngExt;
use serde::{Serialize, Serializer};
use wasm_bindgen::JsValue;
use wasm_bindgen::convert::IntoWasmAbi;
use wasm_bindgen::describe::WasmDescribe;

use crate::{BoundedU8, Stats16Le};
use pkm_rs_types::{Stats, Stats8};
use wasm_bindgen::prelude::wasm_bindgen;
/***
 An IV (individual value) within Pokémon Polished Crystal, whihc has a max of 15 instead of 31.
*/
#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(serde::Serialize, Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PolishedCrystalIvs {
  hp: PolishedCrystalIv,
  atk: PolishedCrystalIv,
  def: PolishedCrystalIv,
  spa: PolishedCrystalIv,
  spd: PolishedCrystalIv,
  spe: PolishedCrystalIv,
}

impl PolishedCrystalIvs {
  pub fn new(
    hp: PolishedCrystalIv,
    atk: PolishedCrystalIv,
    def: PolishedCrystalIv,
    spa: PolishedCrystalIv,
    spd: PolishedCrystalIv,
    spe: PolishedCrystalIv,
  ) -> Self {
    Self {
      hp,
      atk,
      def,
      spa,
      spd,
      spe,
    }
  }
}

impl From<PolishedCrystalIvs> for Stats16Le {
  fn from(value: PolishedCrystalIvs) -> Self {
    Self {
      hp: value.hp.0.to_usize() as u16,
      atk: value.atk.0.to_usize() as u16,
      def: value.def.0.to_usize() as u16,
      spa: value.spa.0.to_usize() as u16,
      spd: value.spd.0.to_usize() as u16,
      spe: value.spe.0.to_usize() as u16,
    }
  }
}

impl PolishedCrystalIvs {
  pub fn to_modern_ivs(&self) -> Stats8 {
    Stats8::new(
      self.hp.0.get() * 2,
      self.atk.0.get() * 2,
      self.def.0.get() * 2,
      self.spa.0.get() * 2,
      self.spd.0.get() * 2,
      self.spe.0.get() * 2,
    )
  }

  pub fn from_bytes(bytes: &[u8; 3]) -> PolishedCrystalIvs {
    Self {
      hp: PolishedCrystalIv(
        BoundedU8::try_from(bytes[0] >> (4 * (1 - (0 % 2))) & 0xfu8).unwrap(),
      ),
      atk: PolishedCrystalIv(BoundedU8::try_from(bytes[0] & 0xfu8).unwrap()),
      def: PolishedCrystalIv(BoundedU8::try_from(bytes[1] >> 4 & 0xfu8).unwrap()),
      spa: PolishedCrystalIv(BoundedU8::try_from(bytes[1] & 0xfu8).unwrap()),
      spd: PolishedCrystalIv(BoundedU8::try_from(bytes[2] >> (4 * 1) & 0xfu8).unwrap()),
      spe: PolishedCrystalIv(BoundedU8::try_from(bytes[2] & 0xfu8).unwrap()),
    }
  }
}
#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(serde::Serialize, Clone, Copy, Debug, Eq, PartialEq)]
pub struct PolishedCrystalIv(BoundedU8<15>);

impl<const N: u8> Serialize for BoundedU8<N> {
  fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    self.to_usize().serialize(serializer)
  }
}

impl<const N: u8> WasmDescribe for BoundedU8<N> {
  fn describe() {
    js_sys::Number::describe();
  }
}

impl<const N: u8> IntoWasmAbi for BoundedU8<N> {
  type Abi = <js_sys::Number as IntoWasmAbi>::Abi;

  fn into_abi(self) -> Self::Abi {
    JsValue::bigint_from_str(&**&self.to_string()).into_abi()
  }
}

#[cfg(feature = "randomize")]
impl Randomize for PolishedCrystalIv {
  fn randomized<R: Rng>(rng: &mut R) -> Self {
    let random_int = rng.random_range(0..=15);
    let i8 = BoundedU8::try_from(random_int);
    Self::new(i8.unwrap())
  }
}

// impl Into<PolishedCrystalIv> for i32{
//   fn into(self) -> PolishedCrystalIv {
//     assert!((0..=15).contains(&self));
//     PolishedCrystalIv(BoundedU8::from(self))
//   }
//
// }

impl From<PolishedCrystalIv> for i32 {
  fn from(value: PolishedCrystalIv) -> Self {
    value.into()
  }
}

impl From<i32> for PolishedCrystalIv {
  fn from(value: i32) -> Self {
    Self {
      0: BoundedU8::try_from(value as u8).unwrap(),
    }
  }
}

impl Default for PolishedCrystalIv {
  fn default() -> Self {
    Self(BoundedU8::try_from(0).unwrap())
  }
}

impl Stats for PolishedCrystalIvs {
  fn get_hp(&self) -> u16 {
    self.hp.0.get() as u16
  }

  fn get_atk(&self) -> u16 {
    self.atk.0.get() as u16
  }

  fn get_def(&self) -> u16 {
    self.def.0.get() as u16
  }

  fn get_spa(&self) -> u16 {
    self.spa.0.get() as u16
  }

  fn get_spd(&self) -> u16 {
    self.spd.0.get() as u16
  }

  fn get_spe(&self) -> u16 {
    self.spe.0.get() as u16
  }
}

impl PolishedCrystalIv {
  pub fn new(iv: BoundedU8<15>) -> PolishedCrystalIv {
    Self(iv)
  }
}
