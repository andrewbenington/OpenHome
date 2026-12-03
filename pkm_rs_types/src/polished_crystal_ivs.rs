use bounded_types::{BoundedU8};
use getrandom::rand_core::Rng;

#[cfg(feature = "randomize")]
use rand::RngExt;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;

use wasm_bindgen::prelude::wasm_bindgen;
use pkm_rs_types::{Stats, Stats8};
/***
 An IV (individual value) within Pokémon Polished Crystal, whihc has a max of 15 instead of 31.
*/
#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(serde::Serialize)]
#[derive(Clone, Copy, Debug, Default)]
pub struct PolishedCrystalIvs {
  pub hp: PolishedCrystalIv,
  pub atk: PolishedCrystalIv,
  pub def: PolishedCrystalIv,
  pub spa: PolishedCrystalIv,
  pub spd: PolishedCrystalIv,
  pub spe: PolishedCrystalIv,
}


impl PolishedCrystalIvs {
  pub fn to_modern_ivs(&self) -> Stats8 {
    Stats8::new(
      (self.hp.0.unwrap() * 2) as u8,
      (self.atk.0.unwrap() * 2) as u8,
      (self.def.0.unwrap() * 2) as u8,
      (self.spa.0.unwrap() * 2) as u8,
      (self.spd.0.unwrap() * 2) as u8,
      (self.spe.0.unwrap() * 2) as u8)
  }

  pub fn from_bytes(bytes: &[u8; 3]) -> PolishedCrystalIvs {
    Self {
      hp: PolishedCrystalIv(BoundedU8::from(bytes[0] >> (4 * (1 - (0 % 2))) & 0xfu8)),
      atk: PolishedCrystalIv(BoundedU8::from(bytes[0] & 0xfu8)),
      def: PolishedCrystalIv(BoundedU8::from(bytes[1] >> 4 & 0xfu8)),
      spa: PolishedCrystalIv(BoundedU8::from(bytes[1] & 0xfu8)),
      spd: PolishedCrystalIv(BoundedU8::from(bytes[2] >> (4 * 1) & 0xfu8)),
      spe: PolishedCrystalIv(BoundedU8::from(bytes[2] & 0xfu8))
    }
  }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Clone, Copy, Debug)]
#[derive(serde::Serialize)]
pub struct PolishedCrystalIv(BoundedU8<0, 15>);

#[cfg(feature = "randomize")]
impl Randomize for PolishedCrystalIv {
  fn randomized<R: Rng>(rng: &mut R) -> Self {
    let random_int = rng.random_range(0..=15);
    let i8 = BoundedU8::from(random_int);
    Self::new(i8)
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
    value.0.unwrap() as i32
  }
}

impl Default for PolishedCrystalIv {
  fn default() -> Self {
    Self(
      BoundedU8::from(0)
    )
  }
}

impl Stats for PolishedCrystalIvs {
  fn get_hp(&self) -> u16 {
    self.hp.0.unwrap() as u16
  }

  fn get_atk(&self) -> u16 {
    self.atk.0.unwrap() as u16
  }

  fn get_def(&self) -> u16 {
    self.def.0.unwrap() as u16
  }

  fn get_spa(&self) -> u16 {
    self.spa.0.unwrap() as u16
  }

  fn get_spd(&self) -> u16 {
    self.spd.0.unwrap() as u16
  }

  fn get_spe(&self) -> u16 {
    self.spe.0.unwrap() as u16
  }
}

impl PolishedCrystalIv {
  pub fn new(iv: BoundedU8<0, 15>) -> PolishedCrystalIv {
    Self(iv)
  }
}