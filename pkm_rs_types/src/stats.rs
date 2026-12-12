use crate::form;
use crate::util::bit_is_set;

use pkm_rs_derive::Stats;

use serde::{Deserialize, Serialize};
use std::fmt::Display;
use std::num::TryFromIntError;

#[cfg(feature = "wasm")]
use tsify::Tsify;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;
use pkm_rs_types::polished_crystal_ivs::PolishedCrystalIvs;
#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Stat {
    Hp,
    Attack,
    Defense,
    SpAttack,
    SpDefense,
    Speed,
}

pub trait Stats: Sized {
    fn get_hp(&self) -> u16;
    fn get_atk(&self) -> u16;
    fn get_def(&self) -> u16;
    fn get_spa(&self) -> u16;
    fn get_spd(&self) -> u16;
    fn get_spe(&self) -> u16;
    fn get_stat(&self, stat: Stat) -> u16 {
        match stat {
            Stat::Hp => self.get_hp(),
            Stat::Attack => self.get_atk(),
            Stat::Defense => self.get_def(),
            Stat::SpAttack => self.get_spa(),
            Stat::SpDefense => self.get_spd(),
            Stat::Speed => self.get_spe(),
        }
    }
}

impl<T: Stats> Stats for &T {
    fn get_hp(&self) -> u16 {
        (*self).get_hp()
    }

    fn get_atk(&self) -> u16 {
        (*self).get_atk()
    }

    fn get_def(&self) -> u16 {
        (*self).get_def()
    }

    fn get_spa(&self) -> u16 {
        (*self).get_spa()
    }

    fn get_spd(&self) -> u16 {
        (*self).get_spd()
    }

    fn get_spe(&self) -> u16 {
        (*self).get_spe()
    }
}

impl Stat {
    pub const fn abbr(self) -> &'static str {
        match self {
            Stat::Hp => "HP",
            Stat::Attack => "Atk",
            Stat::Defense => "Def",
            Stat::SpAttack => "SpA",
            Stat::SpDefense => "SpD",
            Stat::Speed => "Spe",
        }
    }
}

impl Display for Stat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match *self {
            Stat::Hp => "HP",
            Stat::Attack => "Attack",
            Stat::Defense => "Defense",
            Stat::SpAttack => "Special Attack",
            Stat::SpDefense => "Special Defense",
            Stat::Speed => "Speed",
        })
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct StatAbbr;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[allow(clippy::missing_const_for_fn)]
impl StatAbbr {
    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "getLower"))]
    pub fn get_lower(stat: Stat) -> String {
        stat.abbr().to_lowercase()
    }

    #[allow(clippy::wrong_self_convention)]
    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "toStat"))]
    pub fn to_stat(abbr: &str) -> Option<Stat> {
        match abbr {
            "HP" => Some(Stat::Hp),
            "Atk" => Some(Stat::Attack),
            "Def" => Some(Stat::Defense),
            "SpA" => Some(Stat::SpAttack),
            "SpD" => Some(Stat::SpDefense),
            "Spe" => Some(Stat::Speed),
            _ => None,
        }
    }
}
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Copy, Stats, PartialEq, Eq)]
pub struct Stats8 {
    pub hp: u8,
    pub atk: u8,
    pub def: u8,
    pub spa: u8,
    pub spd: u8,
    pub spe: u8,
}

impl Stats8 {
    pub fn write_30_bits(&self, p0: &mut [u8], p1: usize) {
        Ivs(*self).write_30_bits(p0, p1);
    }
}

impl Stats8 {
    #[allow(clippy::wrong_self_convention)]
    pub fn from_30_bits(bits: [u8; 4]) -> Stats8 {
        let ivs = Ivs::from_30_bits(bits);
        Stats8::new(ivs.0.hp, ivs.0.atk, ivs.0.def, ivs.0.spa, ivs.0.spd, ivs.0.spe)
    }
}

impl Stats8 {
    pub const fn new(hp: u8, atk: u8, def: u8, spa: u8, spd: u8, spe: u8) -> Self {
        Stats8 {
            hp,
            atk,
            def,
            spa,
            spd,
            spe,
        }
    }

    pub const fn from_bytes(bytes: [u8; 6]) -> Self {
        Stats8 {
            hp: bytes[0],
            atk: bytes[1],
            def: bytes[2],
            spe: bytes[3],
            spa: bytes[4],
            spd: bytes[5],
        }
    }

    pub const fn zero() -> Self {
        Self {
            hp: 0,
            atk: 0,
            def: 0,
            spa: 0,
            spd: 0,
            spe: 0,
        }
    }

    pub const fn to_bytes(self) -> [u8; 6] {
        [self.hp, self.atk, self.def, self.spe, self.spa, self.spd]
    }

    pub fn to_ivs_capped(self) -> Ivs {
        Ivs(Self {
            hp: self.hp.min(31),
            atk: self.atk.min(31),
            def: self.def.min(31),
            spa: self.spa.min(31),
            spd: self.spd.min(31),
            spe: self.spe.min(31),
        })
    }

    const fn gv_from_iv(iv: u8) -> u8 {
        match iv {
            0..=19 => 0,
            20..=25 => 1,
            26..=30 => 2,
            31.. => 3,
        }
    }

    pub const fn gvs_from_ivs(&self) -> Stats8 {
        Stats8 {
            hp: Stats8::gv_from_iv(self.hp),
            atk: Stats8::gv_from_iv(self.atk),
            def: Stats8::gv_from_iv(self.def),
            spa: Stats8::gv_from_iv(self.spa),
            spd: Stats8::gv_from_iv(self.spd),
            spe: Stats8::gv_from_iv(self.spe),
        }
    }

    pub const fn get(&self, stat: Stat) -> u8 {
        match stat {
            Stat::Hp => self.hp,
            Stat::Attack => self.atk,
            Stat::Defense => self.def,
            Stat::SpAttack => self.spa,
            Stat::SpDefense => self.spd,
            Stat::Speed => self.spe,
        }
    }

    pub const fn set(&mut self, stat: Stat, value: u8) {
        match stat {
            Stat::Hp => self.hp = value,
            Stat::Attack => self.atk = value,
            Stat::Defense => self.def = value,
            Stat::SpAttack => self.spa = value,
            Stat::SpDefense => self.spd = value,
            Stat::Speed => self.spe = value,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub struct Ivs(Stats8);

impl Ivs {
    pub const fn zero() -> Self {
        Self(Stats8::zero())
    }

    pub fn from_30_bits(bytes: [u8; 4]) -> Self {
        let iv_bytes = u32::from_le_bytes(bytes);
        Self(Stats8 {
            hp: (iv_bytes & 0x1f).try_into().unwrap(),
            atk: ((iv_bytes >> 5) & 0x1f).try_into().unwrap(),
            def: ((iv_bytes >> 10) & 0x1f).try_into().unwrap(),
            spe: ((iv_bytes >> 15) & 0x1f).try_into().unwrap(),
            spa: ((iv_bytes >> 20) & 0x1f).try_into().unwrap(),
            spd: ((iv_bytes >> 25) & 0x1f).try_into().unwrap(),
        })
    }

    pub fn from_u30(ivs_u30: arbitrary_int::u30) -> Self {
        let ivs_u32 = ivs_u30.value();
        Self(Stats8 {
            hp: (ivs_u32 & 0x1f).try_into().unwrap(),
            atk: ((ivs_u32 >> 5) & 0x1f).try_into().unwrap(),
            def: ((ivs_u32 >> 10) & 0x1f).try_into().unwrap(),
            spe: ((ivs_u32 >> 15) & 0x1f).try_into().unwrap(),
            spa: ((ivs_u32 >> 20) & 0x1f).try_into().unwrap(),
            spd: ((ivs_u32 >> 25) & 0x1f).try_into().unwrap(),
        })
    }

    pub fn write_30_bits(&self, bytes: &mut [u8], byte_offset: usize) {
        let current_val =
            u32::from_le_bytes(bytes[byte_offset..byte_offset + 4].try_into().unwrap());
        let mut numeric_val: u32 = self.0.spd as u32;
        numeric_val <<= 5;
        numeric_val |= self.0.spa as u32;
        numeric_val <<= 5;
        numeric_val |= self.0.spe as u32;
        numeric_val <<= 5;
        numeric_val |= self.0.def as u32;
        numeric_val <<= 5;
        numeric_val |= self.0.atk as u32;
        numeric_val <<= 5;
        numeric_val |= self.0.hp as u32;

        numeric_val |= current_val & (0b11 << 30);

        bytes[byte_offset..byte_offset + 4].copy_from_slice(&numeric_val.to_le_bytes());
    }

    pub fn set(&mut self, stat: Stat, value: u8) {
        self.0.set(stat, value.min(31))
    }
}

impl From<Ivs> for Stats8 {
    fn from(value: Ivs) -> Self {
        value.0
    }
}

#[cfg(feature = "randomize")]
impl Randomize for Ivs {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        use rand::RngExt;
        Self(Stats8 {
            hp: rng.random_range(0..=31),
            atk: rng.random_range(0..=31),
            def: rng.random_range(0..=31),
            spa: rng.random_range(0..=31),
            spd: rng.random_range(0..=31),
            spe: rng.random_range(0..=31),
        })
    }
}

impl Stats for Ivs {
    fn get_hp(&self) -> u16 {
        self.0.get_hp()
    }

    fn get_atk(&self) -> u16 {
        self.0.get_atk()
    }

    fn get_def(&self) -> u16 {
        self.0.get_def()
    }

    fn get_spa(&self) -> u16 {
        self.0.get_spa()
    }

    fn get_spd(&self) -> u16 {
        self.0.get_spd()
    }

    fn get_spe(&self) -> u16 {
        self.0.get_spe()
    }
}

#[cfg_attr(feature = "randomize", derive(Randomize))]
#[cfg_attr(feature = "wasm", derive(Tsify))]
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy, Serialize, Deserialize, Stats)]
pub struct Stats16Le {
    pub hp: u16,
    pub atk: u16,
    pub def: u16,
    pub spa: u16,
    pub spd: u16,
    pub spe: u16,
}

impl Stats16Le {
    pub const fn new(hp: u16, atk: u16, def: u16, spa: u16, spd: u16, spe: u16) -> Self {
        Stats16Le {
            hp,
            atk,
            def,
            spa,
            spd,
            spe,
        }
    }

    pub fn from_bytes(bytes: [u8; 12]) -> Self {
        Stats16Le {
            hp: u16::from_le_bytes(bytes[0..2].try_into().unwrap()),
            atk: u16::from_le_bytes(bytes[2..4].try_into().unwrap()),
            def: u16::from_le_bytes(bytes[4..6].try_into().unwrap()),
            spe: u16::from_le_bytes(bytes[6..8].try_into().unwrap()),
            spa: u16::from_le_bytes(bytes[8..10].try_into().unwrap()),
            spd: u16::from_le_bytes(bytes[10..12].try_into().unwrap()),
        }
    }

    pub fn to_bytes(self) -> [u8; 12] {
        u16_le_slice_to_u8([self.hp, self.atk, self.def, self.spe, self.spa, self.spd])
            .try_into()
            .unwrap()
    }

    pub fn to_stats8_truncated(self) -> Stats8 {
        Stats8 {
            hp: u8::try_from(self.hp).unwrap_or(u8::MAX),
            atk: u8::try_from(self.atk).unwrap_or(u8::MAX),
            def: u8::try_from(self.def).unwrap_or(u8::MAX),
            spa: u8::try_from(self.spa).unwrap_or(u8::MAX),
            spd: u8::try_from(self.spd).unwrap_or(u8::MAX),
            spe: u8::try_from(self.spe).unwrap_or(u8::MAX),
        }
    }

    pub fn to_ivs_capped(self) -> Ivs {
        Ivs(Stats8 {
            hp: self.hp.min(31) as u8,
            atk: self.atk.min(31) as u8,
            def: self.def.min(31) as u8,
            spa: self.spa.min(31) as u8,
            spd: self.spd.min(31) as u8,
            spe: self.spe.min(31) as u8,
        })
    }
}

impl From<Stats8> for Stats16Le {
    fn from(value: Stats8) -> Self {
        Self {
            hp: value.hp as u16,
            atk: value.atk as u16,
            def: value.def as u16,
            spa: value.spa as u16,
            spd: value.spd as u16,
            spe: value.spe as u16,
        }
    }
}

impl From<Ivs> for Stats16Le {
    fn from(value: Ivs) -> Self {
        Self {
            hp: value.0.hp as u16,
            atk: value.0.atk as u16,
            def: value.0.def as u16,
            spa: value.0.spa as u16,
            spd: value.0.spd as u16,
            spe: value.0.spe as u16,
        }
    }
}

impl TryFrom<Stats16Le> for Stats8 {
    type Error = TryFromIntError;

    fn try_from(value: Stats16Le) -> Result<Self, Self::Error> {
        Ok(Self {
            hp: value.hp.try_into()?,
            atk: value.atk.try_into()?,
            def: value.def.try_into()?,
            spa: value.spa.try_into()?,
            spd: value.spd.try_into()?,
            spe: value.spe.try_into()?,
        })
    }
}

impl IntoIterator for Stats8 {
    type Item = (Stat, u8);
    type IntoIter = std::array::IntoIter<(Stat, u8), 6>;

    fn into_iter(self) -> Self::IntoIter {
        [
            (Stat::Hp, self.hp),
            (Stat::Attack, self.atk),
            (Stat::Defense, self.def),
            (Stat::SpAttack, self.spa),
            (Stat::SpDefense, self.spd),
            (Stat::Speed, self.spe),
        ]
        .into_iter()
    }
}

fn u16_le_slice_to_u8<const N: usize>(slice: [u16; N]) -> Vec<u8> {
    slice.into_iter().flat_map(u16::to_le_bytes).collect()
}

#[cfg_attr(feature = "wasm", derive(Tsify, Deserialize))]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Default, Serialize, Clone, Copy, PartialEq, Eq)]
pub struct HyperTraining {
    pub hp: bool,
    pub atk: bool,
    pub def: bool,
    pub spa: bool,
    pub spd: bool,
    pub spe: bool,
}

impl HyperTraining {
    pub const fn from_byte(byte: u8) -> Self {
        HyperTraining {
            hp: bit_is_set(byte, 0),
            atk: bit_is_set(byte, 1),
            def: bit_is_set(byte, 2),
            spa: bit_is_set(byte, 3),
            spd: bit_is_set(byte, 4),
            spe: bit_is_set(byte, 5),
        }
    }

    pub const fn to_byte(self) -> u8 {
        (self.hp as u8)
            | ((self.atk as u8) << 1)
            | ((self.def as u8) << 2)
            | ((self.spa as u8) << 3)
            | ((self.spd as u8) << 4)
            | ((self.spe as u8) << 5)
    }

    pub const fn by_stat(self, stat: Stat) -> bool {
        match stat {
            Stat::Hp => self.hp,
            Stat::Attack => self.atk,
            Stat::Defense => self.def,
            Stat::SpAttack => self.spa,
            Stat::SpDefense => self.spd,
            Stat::Speed => self.spe,
        }
    }

    pub const fn all() -> Self {
        Self {
            hp: true,
            atk: true,
            def: true,
            spa: true,
            spd: true,
            spe: true,
        }
    }
}

impl IntoIterator for HyperTraining {
    type Item = (Stat, bool);
    type IntoIter = std::array::IntoIter<(Stat, bool), 6>;

    fn into_iter(self) -> Self::IntoIter {
        [
            (Stat::Hp, self.hp),
            (Stat::Attack, self.atk),
            (Stat::Defense, self.def),
            (Stat::SpAttack, self.spa),
            (Stat::SpDefense, self.spd),
            (Stat::Speed, self.spe),
        ]
        .into_iter()
    }
}

#[cfg_attr(feature = "wasm", derive(Tsify))]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Default, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
pub struct StatsPreSplit {
    pub hp: u16,
    pub atk: u16,
    pub def: u16,
    pub spc: u16,
    pub spe: u16,
}

impl StatsPreSplit {
    pub const fn from_bytes_u8(bytes: [u8; 5]) -> Self {
        Self {
            hp: bytes[0] as u16,
            atk: bytes[1] as u16,
            def: bytes[2] as u16,
            spe: bytes[3] as u16,
            spc: bytes[4] as u16,
        }
    }

    pub fn from_bytes_u16_le(bytes: [u8; 10]) -> Self {
        Self {
            hp: u16::from_le_bytes(bytes[0..2].try_into().unwrap()),
            atk: u16::from_le_bytes(bytes[2..4].try_into().unwrap()),
            def: u16::from_le_bytes(bytes[4..6].try_into().unwrap()),
            spe: u16::from_le_bytes(bytes[6..8].try_into().unwrap()),
            spc: u16::from_le_bytes(bytes[8..10].try_into().unwrap()),
        }
    }

    pub fn to_bytes(self) -> [u8; 10] {
        u16_le_slice_to_u8([self.hp, self.atk, self.def, self.spe, self.spc])
            .try_into()
            .unwrap()
    }

    pub const fn from_dv_bytes(bytes: &[u8; 2]) -> Self {
        let dv_bytes = u16::from_be_bytes([bytes[0], bytes[1]]);
        StatsPreSplit {
            spc: dv_bytes & 0x0f,
            spe: (dv_bytes >> 4) & 0x0f,
            def: (dv_bytes >> 8) & 0x0f,
            atk: (dv_bytes >> 12) & 0x0f,
            hp: (((dv_bytes >> 12) & 1) << 3)
                | (((dv_bytes >> 8) & 1) << 2)
                | (((dv_bytes >> 4) & 1) << 1)
                | (dv_bytes & 1),
        }
    }

    pub const fn is_empty(&self) -> bool {
        self.hp == 0 && self.atk == 0 && self.def == 0 && self.spc == 0 && self.spe == 0
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub struct Dvs(u16);

impl Dvs {
    pub const fn zero() -> Self {
        Self(0)
    }

    pub const fn get_hp(&self) -> u16 {
        ((self.get_atk() & 1) << 3)
            | ((self.get_def() & 1) << 2)
            | ((self.get_spe() & 1) << 1)
            | (self.get_spc() & 1)
    }

    pub const fn get_atk(&self) -> u16 {
        (self.0 >> 12) & 0x0f
    }

    pub const fn get_def(&self) -> u16 {
        (self.0 >> 8) & 0x0f
    }

    pub const fn get_spe(&self) -> u16 {
        (self.0 >> 4) & 0x0f
    }

    pub const fn get_spc(&self) -> u16 {
        self.0 & 0x0f
    }

    pub const fn set_all(&mut self, atk: u16, def: u16, spe: u16, spc: u16) {
        self.0 = (atk & 0x0f) << 12 | (def & 0x0f) << 8 | (spe & 0x0f) << 4 | (spc & 0x0f)
    }

    pub const fn from_all(atk: u16, def: u16, spe: u16, spc: u16) -> Self {
        let mut dvs = Self(0);
        dvs.set_all(atk, def, spe, spc);
        dvs
    }

    pub const fn from_bytes(bytes: &[u8; 2]) -> Self {
        Self(u16::from_be_bytes(*bytes))
    }

    pub const fn to_bytes(&self) -> [u8; 2] {
        self.0.to_be_bytes()
    }

    pub fn from_ivs(ivs: &Ivs, is_shiny: bool, unown_letter: Option<u16>) -> Self {
        let dvs = if is_shiny {
            let mut atk_dv = (ivs.get_atk() - 1).div_ceil(2);

            if (atk_dv & 0b11) == 0b01 {
                atk_dv += 1
            } else if atk_dv.is_multiple_of(4) {
                atk_dv += 2
            }
            let hp_dv = (atk_dv & 1) << 3;

            Dvs::from(StatsPreSplit {
                hp: hp_dv,
                atk: atk_dv,
                def: 10,
                spc: 10,
                spe: 10,
            })
        } else {
            Dvs::from(StatsPreSplit {
                hp: iv_to_dv(ivs.get_hp()),
                atk: iv_to_dv(ivs.get_atk()),
                def: iv_to_dv(ivs.get_def()),
                spc: iv_to_dv(ivs.get_spa().midpoint(ivs.get_spd())),
                spe: iv_to_dv(ivs.get_spe()),
            })
        };

        if let Some(letter) = unown_letter
            && (!is_shiny || matches!(letter, form::UNOWN_I | form::UNOWN_V))
        {
            dvs.make_unown_letter_if_possible(letter, is_shiny)
        } else {
            dvs.make_not_shiny();
            dvs
        }
    }

    pub const fn shiny(&self) -> bool {
        self.get_def() == 10
            && self.get_spe() == 10
            && self.get_spc() == 10
            && (self.get_atk() & 0b10 == 0b10) // shiny values are 2, 3, 6, 7, 10, 11, 14 and 15, AKA all values with the second bit set <= 15
    }

    const fn make_shiny(self) -> Self {
        let mut atk = self.get_atk().saturating_sub(1).div_ceil(2);
        if atk & 0b11 == 0b01 {
            atk += 1;
        } else if atk.is_multiple_of(4) {
            atk += 2
        }

        Self::from_all(atk, 10, 10, 10)
    }

    const fn make_not_shiny(self) -> Self {
        if self.shiny() {
            // change the special DV to be 11 instead of the current value of 10,
            // ensuring these DVs will not be shiny
            Self::from_all(self.get_atk(), self.get_def(), self.get_spe(), 11)
        } else {
            self
        }
    }

    pub const fn unown_letter(&self) -> u16 {
        let iv_combination_val = (u2_offset_one_bit(self.get_atk()) << 6)
            + (u2_offset_one_bit(self.get_def()) << 4)
            + (u2_offset_one_bit(self.get_spe()) << 2)
            + u2_offset_one_bit(self.get_spc());
        iv_combination_val / 10
    }

    const fn make_unown_letter_if_possible(&self, letter_index: u16, is_shiny: bool) -> Self {
        let letter_bits = letter_index * 10;
        let atk = (self.get_atk() & 0b1001) | (((letter_bits >> 6) & 0b11) << 1);
        let def = (self.get_def() & 0b1001) | (((letter_bits >> 4) & 0b11) << 1);
        let spe = (self.get_spe() & 0b1001) | (((letter_bits >> 2) & 0b11) << 1);
        let spc = (self.get_spc() & 0b1001) | ((letter_bits & 0b11) << 1);

        let dvs = Self::from_all(atk, def, spe, spc);
        if is_shiny {
            dvs.make_shiny()
        } else if dvs.shiny() {
            dvs.make_not_shiny()
        } else {
            dvs
        }
    }
}

const fn u2_offset_one_bit(value: u16) -> u16 {
    arbitrary_int::u2::extract_u16(value, 1).value() as u16
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
#[allow(clippy::missing_const_for_fn)]
impl Dvs {
    #[wasm_bindgen(getter = hp)]
    pub fn get_hp_wasm(&self) -> u16 {
        self.get_hp()
    }

    #[wasm_bindgen(getter = atk)]
    pub fn get_atk_wasm(&self) -> u16 {
        self.get_atk()
    }

    #[wasm_bindgen(getter = def)]
    pub fn get_def_wasm(&self) -> u16 {
        self.get_def()
    }

    #[wasm_bindgen(getter = spe)]
    pub fn get_spe_wasm(&self) -> u16 {
        self.get_spe()
    }

    #[wasm_bindgen(getter = spc)]
    pub fn get_spc_wasm(&self) -> u16 {
        self.get_spc()
    }
}

impl From<StatsPreSplit> for Dvs {
    fn from(value: StatsPreSplit) -> Self {
        Self::from_all(value.atk, value.def, value.spe, value.spc)
    }
}

impl From<Dvs> for StatsPreSplit {
    fn from(value: Dvs) -> Self {
        Self {
            hp: value.get_hp(),
            atk: value.get_atk(),
            def: value.get_def(),
            spc: value.get_spc(),
            spe: value.get_spe(),
        }
    }
}

impl Display for Dvs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Dvs(hp: {}, atk: {}, def: {}, spc: {}, spe: {})",
            self.get_hp(),
            self.get_atk(),
            self.get_def(),
            self.get_spc(),
            self.get_spe()
        )
    }
}

#[cfg(feature = "randomize")]
impl Randomize for Dvs {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        use rand::RngExt;

        Self::from_all(
            rng.random_range(0..=DV_MAX),
            rng.random_range(0..=DV_MAX),
            rng.random_range(0..=DV_MAX),
            rng.random_range(0..=DV_MAX),
        )
    }
}

#[cfg(test)]
const IV_MAX: u16 = 31;
#[cfg(any(test, feature = "randomize"))]
const DV_MAX: u16 = 15;

const fn iv_to_dv(iv: u16) -> u16 {
    iv.saturating_sub(1).div_ceil(2)
}

/// Converts a 0-15 DV value to a 0-31 IV value the same way Pokémon GO mons are treated,
/// by multiplying by two and adding 1. This way a max DV corresponds to a max IV, with the
/// side effect of the minimum possible IV from a DV being 1.
#[cfg(test)]
const fn dv_to_iv(dv: u16) -> u16 {
    match dv {
        0..=DV_MAX => (dv * 2) + 1,
        _ => 0,
    }
}

#[cfg_attr(feature = "wasm", derive(Tsify, Deserialize))]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Default, Serialize, Clone, Copy)]
pub struct ContestStats {
    pub cool: u8,
    pub beauty: u8,
    pub cute: u8,
    pub smart: u8,
    pub tough: u8,
    pub sheen: u8,
}

impl ContestStats {
    pub const fn from_bytes(bytes: [u8; 6]) -> Self {
        ContestStats {
            cool: bytes[0],
            beauty: bytes[1],
            cute: bytes[2],
            smart: bytes[3],
            tough: bytes[4],
            sheen: bytes[5],
        }
    }

    pub const fn to_bytes(self) -> [u8; 6] {
        [
            self.cool,
            self.beauty,
            self.cute,
            self.smart,
            self.tough,
            self.sheen,
        ]
    }
}

#[cfg_attr(feature = "randomize", derive(Randomize))]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ContestStat {
    Cool,
    Beauty,
    Cute,
    Smart,
    Tough,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ensures all DVs are identical converting to and from an IV.
    #[test]
    fn dv_to_iv_and_back_identical() {
        for dv in 0..=DV_MAX {
            let iv = dv_to_iv(dv);
            assert_eq!(dv, iv_to_dv(iv));
        }
    }

    /// Ensures all odd-value IVs are identical converting to and from a DV.
    /// DVs converted to IVs will always result in an odd number, so even IVs don't
    /// need to conform to this rule.
    #[test]
    fn odd_iv_to_dv_and_back_identical() {
        for iv in (1..=IV_MAX).step_by(2) {
            let dv = iv_to_dv(iv);
            let iv_result = dv_to_iv(dv);
            assert_eq!(
                iv, iv_result,
                "IV of {iv} => DV of {dv} => IV of {iv_result} (IV should not change)"
            );
        }
    }

    /// Ensures all valid IVs convert to a DV without panicking.
    #[test]
    fn all_ivs_successfully_convert_to_dvs() {
        for iv in (0..=IV_MAX).step_by(2) {
            iv_to_dv(iv);
        }
    }

    #[test]
    fn zero_ivs_convert_to_zero_dvs() {
        assert_eq!(Dvs::from_ivs(&Ivs::zero(), false, None), Dvs::zero());
    }
}
