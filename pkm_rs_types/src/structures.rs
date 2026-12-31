use std::collections::HashSet;
use arbitrary_int::{u3, u4};
use chrono::Datelike;
use num_enum::{FromPrimitive, IntoPrimitive};
use serde::{Deserialize, Serialize, Serializer};

use strum_macros::{Display, EnumString};

use crate::language::Language;
use crate::{JsResult, TryIntoTs, TsResult};
use crate::{OriginGame, strings::SizedUtf16String, util};

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;

#[cfg(feature = "randomize")]
use rand::{RngExt, random_range};

#[cfg(feature = "wasm")]
use tsify::{Ts, Tsify};
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;
use crate::PlayerNonBinaryGender::{Female, Male, NonBinary};

const MASK_BITS_1_2: u8 = 0b00000110;
const MASK_BITS_1_2_INVERTED: u8 = 0b11111001;

const MASK_BITS_2_3: u8 = 0b00001100;
const MASK_BITS_2_3_INVERTED: u8 = 0b11110011;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(
    Debug, EnumString, Display, Default, Serialize, Deserialize, Clone, Copy, Eq, PartialEq,
)]
pub enum Gender {
    #[default]
    Male,
    Female,
    Genderless,
    Invalid,
}

impl Gender {
    pub const fn set_bits_1_2(&self, dest: &mut u8) {
        *dest &= MASK_BITS_1_2_INVERTED;
        *dest |= self.to_byte() << 1
    }

    pub fn from_bits_1_2(source: u8) -> Self {
        let numeric_val = (source & MASK_BITS_1_2) >> 1;
        match numeric_val {
            0 => Self::Male,
            1 => Self::Female,
            2 => Self::Genderless,
            3 => Self::Invalid,
            _ => panic!("invalid gender: {numeric_val}"),
        }
    }

    pub const fn set_bits_2_3(&self, dest: &mut u8) {
        *dest &= MASK_BITS_2_3_INVERTED;
        *dest |= self.to_byte() << 2
    }

    pub fn from_bits_2_3(source: u8) -> Self {
        let numeric_val = (source & MASK_BITS_2_3) >> 2;
        match numeric_val {
            0 => Self::Male,
            1 => Self::Female,
            2 => Self::Genderless,
            3 => Self::Invalid,
            _ => panic!("invalid gender: {numeric_val}"),
        }
    }

    pub const fn to_byte(self) -> u8 {
        match self {
            Gender::Male => 0,
            Gender::Female => 1,
            Gender::Genderless => 2,
            Gender::Invalid => 3,
        }
    }

    pub const fn from_u8(byte: u8) -> Self {
        match byte {
            0 => Self::Male,
            1 => Self::Female,
            2 => Self::Genderless,
            _ => Self::Invalid,
        }
    }
}

impl From<bool> for Gender {
    fn from(value: bool) -> Self {
        match value {
            true => Self::Female,
            false => Self::Male,
        }
    }
}

impl From<Gender> for bool {
    fn from(value: Gender) -> Self {
        value == Gender::Female
    }
}

#[cfg(feature = "randomize")]
impl Randomize for Gender {
    fn randomized<R: rand::Rng>(rng: &mut R) -> Self {
        Gender::from_u8(rng.random_range(0..=2))
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(
    Debug, EnumString, Display, Default, Serialize, Deserialize, Clone, Copy, Eq, PartialEq,
)]
pub enum BinaryGender {
    #[default]
    Male,
    Female,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(
  Debug, EnumString, Display, Default, Serialize, Deserialize, Clone, Copy, Eq, PartialEq,
)]
pub enum PlayerNonBinaryGender {
  Male,
  Female,

  #[default]
  NonBinary
}

impl PlayerNonBinaryGender {

  pub fn parse(gender_byte : u8) -> Self {
    match gender_byte {
      0 => Male,
      1 => Female,
      2 => NonBinary,
      _ => panic!("invalid gender: {gender_byte}"),
    }
  }

}

impl BinaryGender {
    pub const fn to_byte(&self) -> u8 {
        match self {
            BinaryGender::Male => 0,
            BinaryGender::Female => 1,
        }
    }

    pub fn from_byte(byte : u8) -> Self {
        match byte {
            0=>BinaryGender::Male,
            1=>BinaryGender::Female,
            _ => panic!("This gender value was not in the system: {byte}"),
        }
    }
}

impl From<bool> for BinaryGender {
    fn from(value: bool) -> Self {
        match value {
            true => Self::Female,
            false => Self::Male,
        }
    }
}

impl From<BinaryGender> for bool {
    fn from(value: BinaryGender) -> Self {
        value == BinaryGender::Female
    }
}

impl From<BinaryGender> for Gender {
    fn from(value: BinaryGender) -> Self {
        match value {
            BinaryGender::Male => Gender::Male,
            BinaryGender::Female => Gender::Female,
        }
    }
}

#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlagSet<const N: usize, FLAG: Copy + Into<usize> = usize> {
    _marker: core::marker::PhantomData<FLAG>,
    raw: [u8; N],
}

impl<const N: usize, FLAG: Copy + Into<usize> + From<usize>> FlagSet<N, FLAG> {
    pub const fn from_bytes(bytes: [u8; N]) -> Self {
        FlagSet {
            _marker: core::marker::PhantomData,
            raw: bytes,
        }
    }

    pub fn get_flags(&self) -> Vec<FLAG> {
        self.raw
            .iter()
            .enumerate()
            .flat_map(|(i, &byte)| {
                let mut flags = vec![];
                let mut remaining = byte;
                let base = i * 8;

                while remaining != 0 {
                    let bit_pos = remaining.trailing_zeros() as usize;
                    flags.push(FLAG::from(base + bit_pos));
                    remaining &= remaining - 1;
                }
                flags
            })
            .collect()
    }

    pub const fn to_bytes(self) -> [u8; N] {
        self.raw
    }

    pub fn bytes(&self) -> impl Iterator<Item = &u8> {
        self.raw.iter()
    }

    pub const fn set_flag_raw(&mut self, flag: usize, value: bool) {
        util::set_flag(&mut self.raw, 0, flag, value);
    }

    pub fn set_flag(&mut self, flag: FLAG, value: bool) {
        util::set_flag(&mut self.raw, 0, flag.into(), value);
    }

    pub const fn get_flag_raw(&self, flag: usize) -> bool {
        util::get_flag(&self.raw, 0, flag)
    }

    pub fn get_flag(&self, flag: FLAG) -> bool {
        self.get_flag_raw(flag.into())
    }

    pub const fn clear(&mut self) {
        self.raw = [0; N]
    }

    pub fn add_flag(&mut self, flag: FLAG) {
        self.set_flag(flag, true);
    }

    pub fn add_flags<I: IntoIterator<Item = FLAG>>(&mut self, flags: I) {
        flags.into_iter().for_each(|flag| self.add_flag(flag));
    }

    pub fn set_flags<I: IntoIterator<Item = FLAG>>(&mut self, flags: I) {
        self.clear();
        flags.into_iter().for_each(|flag| self.add_flag(flag));
    }

    pub fn from_flags<I: IntoIterator<Item = FLAG>>(flags: I) -> Self {
        Self::default().with_flags(flags)
    }

    pub fn with_flags<I: IntoIterator<Item = FLAG>>(mut self, flags: I) -> Self {
        self.add_flags(flags);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.raw.iter().all(|byte| *byte == 0)
    }

    /// Resizes [`FlagSet<N, FLAG>`], either truncating or zero-padding as necessary.
    pub fn resized<const M: usize>(&self) -> FlagSet<M, FLAG> {
        let mut resized_raw = [0u8; M];
        let to_copy_len = N.min(M);
        resized_raw[0..to_copy_len].copy_from_slice(&self.raw[0..to_copy_len]);

        FlagSet {
            _marker: self._marker,
            raw: resized_raw,
        }
    }

    pub fn add_all_from(&mut self, other: &Self) {
        self.raw
            .iter_mut()
            .zip(other.bytes())
            .for_each(|(this_byte, other_byte)| *this_byte |= *other_byte);
    }

    pub fn is_superset_of(&mut self, other: &Self) -> bool {
        self.raw
            .iter()
            .zip(other.bytes())
            .all(|(this_byte, other_byte)| this_byte & other_byte == *this_byte)
    }
}

impl FlagSet<2> {
    pub const fn from_u16_le(value: u16) -> Self {
        Self {
            _marker: core::marker::PhantomData,
            raw: value.to_le_bytes(),
        }
    }
}

impl<const N: usize, FLAG: Copy + Into<usize>> Serialize for FlagSet<N, FLAG>
where
    FLAG: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_bytes(&self.raw)
    }
}

impl<const N: usize, FLAG: Copy + Into<usize>> Default for FlagSet<N, FLAG> {
    fn default() -> Self {
        Self {
            _marker: core::marker::PhantomData::<FLAG>,
            raw: [0; N],
        }
    }
}

impl<const N: usize, T: Into<usize>> FromIterator<T> for FlagSet<N> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self::from_flags(iter.into_iter().map(|x| x.into()))
    }
}

#[derive(Debug)]
pub struct FlagReader<'a> {
    bytes: &'a [u8],
    length: usize,
}

impl<'a> FlagReader<'a> {
    pub fn at_offset(bytes: &'a [u8], offset: usize, length: usize) -> Self {
        if bytes.len() < offset + length {
            panic!("buffer too small for FlagReader at offset {offset} with length {length}");
        }

        Self {
            bytes: &bytes[offset..offset + length],
            length,
        }
    }

    pub fn get(&self, flag: usize) -> bool {
        let byte_index = flag / 8;
        let bit_index = flag % 8;

        if byte_index >= self.length {
            panic!(
                "index {flag} out of bounds for FlagReader of length {}",
                self.length
            );
        }

        (self.bytes[byte_index] & (1 << bit_index)) != 0
    }
}

#[derive(Debug)]
pub struct FlagWriter<'a> {
    bytes: &'a mut [u8],
    length: usize,
}

impl<'a> FlagWriter<'a> {
    pub fn at_offset(bytes: &'a mut [u8], offset: usize, length: usize) -> Self {
        if bytes.len() < offset + length {
            panic!("buffer too small for FlagWriter at offset {offset} with length {length}");
        }

        Self {
            bytes: &mut bytes[offset..offset + length],
            length,
        }
    }

    pub fn get(&self, index: usize) -> bool {
        let byte_index = index / 8;
        let bit_index = index % 8;

        if byte_index >= self.length {
            panic!(
                "index {index} out of bounds for FlagWriter of length {}",
                self.length
            );
        }

        (self.bytes[byte_index] & (1 << bit_index)) != 0
    }

    pub fn set(&mut self, index: usize, value: bool) {
        let byte_index = index / 8;
        let bit_index = index % 8;

        if byte_index >= self.length {
            panic!(
                "index {index} out of bounds for FlagWriter of length {}",
                self.length
            );
        }

        if value {
            self.bytes[byte_index] |= 1 << bit_index;
        } else {
            self.bytes[byte_index] &= !(1 << bit_index);
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Clone, Copy, Default)]
pub struct PokeDate {
    year_minus_2000: u8,
    pub month: u8,
    pub day: u8,
}

impl PokeDate {
    pub const fn from_bytes(bytes: [u8; 3]) -> Self {
        PokeDate {
            year_minus_2000: bytes[0],
            month: bytes[1],
            day: bytes[2],
        }
    }
    pub const fn from_bytes_optional(bytes: [u8; 3]) -> Option<Self> {
        if bytes[1] == 0 {
            return None;
        }
        Some(PokeDate {
            year_minus_2000: bytes[0],
            month: bytes[1],
            day: bytes[2],
        })
    }

    pub const fn to_bytes(self) -> [u8; 3] {
        [self.year_minus_2000, self.month, self.day]
    }

    pub const fn to_bytes_optional(value: Option<PokeDate>) -> [u8; 3] {
        match value {
            Some(date) => date.to_bytes(),
            None => [0, 0, 0],
        }
    }

    pub fn today() -> Self {
        let today = chrono::Local::now();
        Self {
            year_minus_2000: (today.year() - 2000).max(0) as u8,
            month: today.month() as u8,
            day: today.day() as u8,
        }
    }
}

#[cfg(feature = "randomize")]
impl Randomize for PokeDate {
    fn randomized<R: rand::Rng>(rng: &mut R) -> Self {
        let month: u8 = rng.random_range(1..=12);
        let year_minus_2000: u8 = rng.random_range(0..=255);
        let day = rng.random_range(
            1..=time::util::days_in_month(
                month
                    .try_into()
                    .expect("random month range must be hardcoded from 1-12"),
                (year_minus_2000 as i32) + 2000,
            ),
        );

        PokeDate {
            year_minus_2000,
            month,
            day,
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[allow(clippy::missing_const_for_fn)]
impl PokeDate {
    #[cfg(feature = "wasm")]
    #[wasm_bindgen(constructor)]
    pub fn new(year: u32, month: u8, day: u8) -> Self {
        Self {
            year_minus_2000: (year - 2000) as u8,
            month,
            day,
        }
    }

    #[cfg(feature = "wasm")]
    pub fn year(&self) -> u32 {
        (self.year_minus_2000 as u32) + 2000
    }

    #[cfg(feature = "wasm")]
    pub fn set_year(&mut self, value: u32) {
        self.year_minus_2000 = (value - 2000) as u8
    }
}

impl Serialize for PokeDate {
    fn serialize<S>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if self.month != 0 {
            serializer.serialize_str(&format!(
                "{}/{}/{}",
                self.month,
                self.day,
                self.year_minus_2000 as u16 + 2000
            ))
        } else {
            serializer.serialize_none()
        }
    }
}

pub const SWITCH_TRAINER_MEMORY_SIZE: usize = 6;
pub const SWITCH_HANDLER_MEMORY_SIZE: usize = 5;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Serialize, Clone)]
pub struct TrainerData {
    pub id: u16,
    pub secret_id: u16,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub name: SizedUtf16String<26>,
    pub friendship: u8,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub memory: TrainerMemory,
    pub affection: u8,
    pub gender: BinaryGender,
    pub language: Language,
    pub origin_game: Option<OriginGame>,
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
#[allow(clippy::missing_const_for_fn)]
#[allow(clippy::too_many_arguments)]
impl TrainerData {
    #[wasm_bindgen(getter)]
    pub fn name(&self) -> String {
        self.name.to_string()
    }

    #[wasm_bindgen(getter)]
    pub fn memory(&self) -> TsResult<TrainerMemory> {
        self.memory.try_into_ts()
    }

    #[wasm_bindgen(constructor)]
    pub fn new(
        id: u16,
        secret_id: u16,
        name: String,
        friendship: u8,
        memory: Option<Ts<TrainerMemory>>,
        affection: u8,
        gender: BinaryGender,
        language: Language,
        origin_game: Option<OriginGame>,
    ) -> JsResult<Self> {
        Ok(Self {
            id,
            secret_id,
            name: name.into(),
            friendship,
            memory: memory.map(|m| m.to_rust()).transpose()?.unwrap_or_default(),
            affection,
            gender,
            language,
            origin_game,
        })
    }
}

#[cfg_attr(feature = "wasm", derive(Tsify, Deserialize))]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq, Eq)]
pub struct TrainerMemory {
    pub intensity: u8,
    pub memory: u8,
    pub feeling: u8,

    #[cfg_attr(feature = "wasm", serde(rename = "textVariables"))]
    pub text_variable: u16,
}

impl TrainerMemory {
    pub fn from_bytes_in_order(bytes: &[u8; 5]) -> Self {
        Self {
            intensity: bytes[0],
            memory: bytes[1],
            feeling: bytes[2],
            text_variable: u16::from_le_bytes(bytes[3..5].try_into().unwrap()),
        }
    }

    pub fn to_bytes_in_order(&self) -> [u8; 5] {
        let mut bytes = [0u8; 5];

        bytes[0] = self.intensity;
        bytes[1] = self.memory;
        bytes[2] = self.feeling;
        bytes[3..5].copy_from_slice(&self.text_variable.to_le_bytes());

        bytes
    }

    pub fn from_bytes_switch_trainer(bytes: &[u8; SWITCH_TRAINER_MEMORY_SIZE]) -> Self {
        Self {
            intensity: bytes[0],
            memory: bytes[1],
            text_variable: u16::from_le_bytes(bytes[3..=4].try_into().unwrap()),
            feeling: bytes[5],
        }
    }

    pub fn to_bytes_switch_trainer(&self) -> [u8; SWITCH_TRAINER_MEMORY_SIZE] {
        let mut bytes = [0u8; 6];

        bytes[0] = self.intensity;
        bytes[1] = self.memory;
        bytes[3..=4].copy_from_slice(&self.text_variable.to_le_bytes());
        bytes[5] = self.feeling;

        bytes
    }

    pub fn from_bytes_switch_handler(bytes: &[u8; SWITCH_HANDLER_MEMORY_SIZE]) -> Self {
        Self {
            intensity: bytes[0],
            memory: bytes[1],
            feeling: bytes[2],
            text_variable: u16::from_le_bytes(bytes[3..=4].try_into().unwrap()),
        }
    }

    pub fn to_bytes_switch_handler(&self) -> [u8; SWITCH_HANDLER_MEMORY_SIZE] {
        let mut bytes = [0u8; SWITCH_HANDLER_MEMORY_SIZE];

        bytes[0] = self.intensity;
        bytes[1] = self.memory;
        bytes[2] = self.feeling;
        bytes[3..=4].copy_from_slice(&self.text_variable.to_le_bytes());

        bytes
    }
}

#[cfg_attr(feature = "wasm", derive(Tsify, Deserialize))]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct Geolocation {
    pub region: u8,
    pub country: u8,
}

impl Geolocation {
    pub const fn from_bytes(bytes: [u8; 2]) -> Self {
        Self {
            region: bytes[0],
            country: bytes[1],
        }
    }

    pub const fn to_bytes(self) -> [u8; 2] {
        [self.region, self.country]
    }
}

#[cfg_attr(feature = "wasm", derive(Tsify, Deserialize))]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct Geolocations(
    pub Geolocation,
    pub Geolocation,
    pub Geolocation,
    pub Geolocation,
    pub Geolocation,
);

impl Geolocations {
    pub fn from_bytes(bytes: [u8; 10]) -> Self {
        Self(
            Geolocation::from_bytes(bytes[0..2].try_into().unwrap()),
            Geolocation::from_bytes(bytes[2..4].try_into().unwrap()),
            Geolocation::from_bytes(bytes[4..6].try_into().unwrap()),
            Geolocation::from_bytes(bytes[6..8].try_into().unwrap()),
            Geolocation::from_bytes(bytes[8..10].try_into().unwrap()),
        )
    }

    pub fn to_bytes(self) -> [u8; 10] {
        let mut bytes = [0u8; 10];
        bytes[0..2].copy_from_slice(&self.0.to_bytes());
        bytes[2..4].copy_from_slice(&self.1.to_bytes());
        bytes[4..6].copy_from_slice(&self.2.to_bytes());
        bytes[6..8].copy_from_slice(&self.3.to_bytes());
        bytes[8..10].copy_from_slice(&self.4.to_bytes());
        bytes
    }
}

pub trait BitSet {
    fn set_bit_at(&mut self, bit_index: u8, value: bool);
}

impl BitSet for u8 {
    fn set_bit_at(&mut self, bit_index: u8, value: bool) {
        if value {
            *self |= 1 << bit_index;
        } else {
            *self &= !(1 << bit_index);
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[derive(Default, Debug, Clone, Copy, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShinyLeaves(u8);

#[derive(Debug, Clone, Copy, Serialize, Display)]
pub enum ShinyLeavesUpdate {
    #[strum(to_string = "Leaf {0}")]
    Leaf(u8),
    Crown,
}

impl ShinyLeaves {
    pub const fn from_byte(byte: u8) -> Self {
        match byte >> 5 {
            1 => Self(0b100000),
            _ => Self(byte & 0b11111),
        }
    }

    pub const fn to_byte(&self) -> u8 {
        self.0
    }

    pub const fn is_empty(&self) -> bool {
        self.0 == 0
    }

    pub const fn new_crown() -> Self {
        Self(0b100000)
    }

    pub fn leaf_indexes(&self) -> impl Iterator<Item = u8> {
        (0u8..=4).filter(|i| self.0 & (1 << i) != 0)
    }

    // if the value was changed, true is returned
    pub fn updates_from(&self, other: &Self) -> Vec<ShinyLeavesUpdate> {
        match (self.has_crown(), other.has_crown()) {
            (true, _) => vec![],
            (false, true) => vec![ShinyLeavesUpdate::Crown],
            (false, false) => {
                let self_leaves: HashSet<_> = self.leaf_indexes().collect();
                let other_leaves: HashSet<_> = self.leaf_indexes().collect();
                other_leaves
                    .difference(&self_leaves)
                    .copied()
                    .map(ShinyLeavesUpdate::Leaf)
                    .collect()
            }
        }
    }

    // if the value was changed, true is returned
    pub fn update_from(&mut self, other: &Self) {
        if !(self.has_crown() || other.has_crown()) {
            self.0 |= other.0;
        } else {
            *self = Self::new_crown();
        }
    }
}

#[cfg(feature = "wasm")]
impl std::fmt::Display for ShinyLeaves {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.has_crown() {
            f.write_str("Crown")
        } else if self.0 == 0 {
            f.write_str("No Leaves")
        } else {
            let needs_comma = &mut false;

            let mut write_separator = |f: &mut std::fmt::Formatter<'_>| {
                if *needs_comma {
                    f.write_str(", ")
                } else {
                    *needs_comma = true;
                    Ok(())
                }
            };

            if self.has_first() {
                write_separator(f)?;
                f.write_str("First")?;
            }
            if self.has_second() {
                write_separator(f)?;
                f.write_str("Second")?;
            }
            if self.has_third() {
                write_separator(f)?;
                f.write_str("Third")?;
            }
            if self.has_fourth() {
                write_separator(f)?;
                f.write_str("Fourth")?;
            }
            if self.has_fifth() {
                write_separator(f)?;
                f.write_str("Fifth")?;
            }
            Ok(())
        }
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
#[allow(clippy::missing_const_for_fn)]
impl ShinyLeaves {
    #[wasm_bindgen(constructor)]
    pub fn new_empty() -> Self {
        Self::default()
    }

    #[wasm_bindgen(js_name = fromByte)]
    pub fn from_byte_js(byte: u8) -> Self {
        Self::from_byte(byte)
    }

    #[wasm_bindgen(js_name = toByte)]
    pub fn to_byte_js(&self) -> u8 {
        self.to_byte()
    }

    #[wasm_bindgen(js_name = hasFirst)]
    pub fn has_first(&self) -> bool {
        (self.0 & 0b00001) != 0
    }

    #[wasm_bindgen(js_name = hasSecond)]
    pub fn has_second(&self) -> bool {
        (self.0 & 0b00010) != 0
    }

    #[wasm_bindgen(js_name = hasThird)]
    pub fn has_third(&self) -> bool {
        (self.0 & 0b00100) != 0
    }

    #[wasm_bindgen(js_name = hasFourth)]
    pub fn has_fourth(&self) -> bool {
        (self.0 & 0b01000) != 0
    }

    #[wasm_bindgen(js_name = hasFifth)]
    pub fn has_fifth(&self) -> bool {
        (self.0 & 0b10000) != 0
    }

    #[wasm_bindgen(js_name = hasCrown)]
    pub fn has_crown(&self) -> bool {
        (self.0 & 0b100000) != 0
    }

    pub fn count(&self) -> u8 {
        if self.has_crown() {
            return 0;
        }

        self.0.count_ones() as u8
    }

    #[wasm_bindgen(js_name = clone)]
    pub fn clone_js(&self) -> Self {
        Self::from_byte(self.0)
    }
}

#[cfg(feature = "randomize")]
impl Randomize for ShinyLeaves {
    fn randomized<R: rand::Rng>(rng: &mut R) -> Self {
        match rng.random_range(0..=1) {
            0 => Self::new_crown(),
            _ => Self::from_byte(rng.random_range(0..=0b11111)),
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Display, Serialize)]
pub enum SimpleAbilityNumber {
    #[default]
    First,
    Second,
}

impl SimpleAbilityNumber {
    pub const fn from_u8_first_bit(byte: u8) -> Self {
        if (byte & 0b1) != 0 {
            Self::Second
        } else {
            Self::First
        }
    }

    pub const fn to_bool(self) -> bool {
        match self {
            Self::First => false,
            Self::Second => true,
        }
    }
}

impl From<bool> for SimpleAbilityNumber {
    fn from(value: bool) -> Self {
        match value {
            true => Self::Second,
            false => Self::First,
        }
    }
}

impl From<SimpleAbilityNumber> for AbilityNumber {
    fn from(value: SimpleAbilityNumber) -> Self {
        match value {
            SimpleAbilityNumber::First => AbilityNumber::First,
            SimpleAbilityNumber::Second => AbilityNumber::Second,
        }
    }
}

impl From<AbilityNumber> for SimpleAbilityNumber {
    fn from(value: AbilityNumber) -> Self {
        match value {
            AbilityNumber::First => SimpleAbilityNumber::First,
            AbilityNumber::Second => SimpleAbilityNumber::Second,
            AbilityNumber::Hidden => SimpleAbilityNumber::First, // hidden => first
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Display, Serialize, FromPrimitive, IntoPrimitive)]
#[repr(u8)]
pub enum AbilityNumber {
    #[default]
    First = 1,
    Second = 2,
    Hidden = 4,
}

impl AbilityNumber {
    pub const fn from_u8_first_three_bits(
        byte: u8,
    ) -> core::result::Result<Self, InvalidAbilityNumber> {
        match byte & 0b111 {
            1 => Ok(Self::First),
            2 => Ok(Self::Second),
            4 => Ok(Self::Hidden),
            invalid => Err(InvalidAbilityNumber(u3::new(invalid))),
        }
    }

    pub const fn to_byte(self) -> u8 {
        match self {
            Self::First => 1,
            Self::Second => 2,
            Self::Hidden => 4,
        }
    }
}

impl TryFrom<u3> for AbilityNumber {
    type Error = InvalidAbilityNumber;

    fn try_from(value: u3) -> core::result::Result<Self, InvalidAbilityNumber> {
        match value.value() {
            1 => Ok(Self::First),
            2 => Ok(Self::Second),
            4 => Ok(Self::Hidden),
            _ => Err(InvalidAbilityNumber(value)),
        }
    }
}

#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("invalid ability number: {0}")]
pub struct InvalidAbilityNumber(pub u3);

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq, Eq)]
pub struct Pokerus(u8);

#[cfg_attr(feature = "wasm", derive(Tsify, Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, EnumString)]
pub enum PokerusStatus {
    Uninfected,
    Infected,
    Cured,
}

impl Pokerus {
    pub const fn from_byte(v: u8) -> Self {
        Self(v)
    }

    pub const fn to_byte(&self) -> u8 {
        let strain = self.strain();
        if strain.value() == 0 || strain.value() == 8 {
            return 0;
        }

        let max_days = Self::max_days_for_strain(strain);
        let days_remaining = self.days_remaining().value();

        let days_remaining = if days_remaining < max_days {
            days_remaining
        } else {
            max_days
        };

        (strain.value() << 4) | (days_remaining & 0xf)
    }

    pub const fn from_components(strain: u8, days_remaining: u8) -> Self {
        let strain = u4::extract_u8(strain, 0).value();
        let days_remaining = u4::extract_u8(days_remaining, 0).value();

        Self((strain << 4) & days_remaining)
    }

    pub const fn strain(&self) -> arbitrary_int::u4 {
        arbitrary_int::u4::extract_u8(self.0, 4)
    }

    pub const fn days_remaining(&self) -> arbitrary_int::u4 {
        arbitrary_int::u4::extract_u8(self.0, 0)
    }

    pub const fn max_days_for_strain(strain: arbitrary_int::u4) -> u8 {
        strain.value() % 4 + 1
    }

    pub const fn status(&self) -> PokerusStatus {
        match (self.strain().value(), self.days_remaining().value()) {
            (0.., 1..) => PokerusStatus::Infected,
            (1.., 0) => PokerusStatus::Cured,
            (0, 0) => PokerusStatus::Uninfected,
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[allow(clippy::missing_const_for_fn)]
impl Pokerus {
    #[wasm_bindgen(js_name = fromByte)]
    pub fn from_byte_wasm(v: u8) -> Self {
        Self(v)
    }

    #[wasm_bindgen(js_name = fromByteOrDefault)]
    pub fn from_byte_or_default_wasm(v: Option<u8>) -> Self {
        v.map(Self).unwrap_or_default()
    }

    #[wasm_bindgen(js_name = toByte)]
    pub fn to_byte_wasm(&self) -> u8 {
        self.to_byte()
    }

    #[wasm_bindgen(js_name = strain)]
    pub fn strain_wasm(&self) -> u8 {
        self.strain().value()
    }

    #[wasm_bindgen(js_name = daysRemaining)]
    pub fn days_remaining_wasm(&self) -> u8 {
        self.days_remaining().value()
    }

    #[wasm_bindgen(js_name = status)]
    pub fn status_wasm(&self) -> TsResult<PokerusStatus> {
        self.status().try_into_ts()
    }

    #[wasm_bindgen(js_name = clone)]
    pub fn clone_wasm(&self) -> Self {
        *self
    }
}

#[cfg(feature = "randomize")]
impl Randomize for Pokerus {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        let mut strain: u8 = u4::randomized(rng).value();
        if strain == 8 {
            strain = 0;
        }

        let days_remaining: u8 = if strain > 0 {
            let max_days = Pokerus::max_days_for_strain(u4::randomized(rng));
            random_range(0..=max_days)
        } else {
            0
        };

        Self::from_components(strain, days_remaining)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gender_get() {
        assert_eq!(Gender::from_bits_1_2(0b00000000), Gender::Male);
        assert_eq!(Gender::from_bits_1_2(0b00000010), Gender::Female);
        assert_eq!(Gender::from_bits_1_2(0b00000100), Gender::Genderless);
        assert_eq!(Gender::from_bits_1_2(0b00000110), Gender::Invalid);
    }

    #[test]
    fn gender_set() {
        let mut byte = 0u8;
        Gender::Male.set_bits_1_2(&mut byte);
        assert_eq!(byte, 0b000);

        let mut byte = 0u8;
        Gender::Female.set_bits_1_2(&mut byte);
        assert_eq!(byte, 0b010);

        let mut byte = 0u8;
        Gender::Genderless.set_bits_1_2(&mut byte);
        assert_eq!(byte, 0b100);

        let mut byte = 0u8;
        Gender::Invalid.set_bits_1_2(&mut byte);
        assert_eq!(byte, 0b110);
    }

    #[test]
    fn gender_set_overrides() {
        let mut byte_with_invalid_gender = 0b00000110;
        Gender::Female.set_bits_1_2(&mut byte_with_invalid_gender);
        assert_eq!(byte_with_invalid_gender, 0b00000010);
    }

    #[cfg(feature = "wasm")]
    #[test]
    fn shiny_leaves_to_from_byte() {
        let byte = 0b01010;
        let leaves = ShinyLeaves::from_byte(byte);

        assert!(!leaves.has_first());
        assert!(leaves.has_second());
        assert!(!leaves.has_third());
        assert!(leaves.has_fourth());
        assert!(!leaves.has_fifth());
        assert!(!leaves.has_crown());

        let back_to_byte = leaves.to_byte();
        assert_eq!(byte, back_to_byte);

        let crown_byte = 0b100000;
        let crown = ShinyLeaves::from_byte(crown_byte);

        if !crown.has_crown() {
            panic!("expected crown, got leaves");
        }
    }

    #[test]
    fn shiny_leaves_display() {
        assert_eq!(ShinyLeaves::from_byte(0b0001).to_string(), "First");
        assert_eq!(ShinyLeaves::from_byte(0b1010).to_string(), "Second, Fourth");
        assert_eq!(ShinyLeaves::new_crown().to_string(), "Crown");
    }

    #[test]
    fn pokerus_strain() {
        let byte = 0xc4;
        let pokerus = Pokerus::from_byte(byte);

        assert_eq!(pokerus.strain(), arbitrary_int::u4::new(0xc));
        assert_eq!(pokerus.days_remaining(), arbitrary_int::u4::new(4));
    }
}
