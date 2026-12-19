use serde::Serialize;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

use crate::gen1::{STRING_LENGTH_INTL, STRING_LENGTH_JP};

#[derive(Clone, Copy, PartialEq, Eq, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C)]
pub struct Gen1String<const LEN: usize = STRING_LENGTH_INTL>([u8; LEN]);

const TRAINER_TRADE_CODE: u8 = 0x5D;
const TRAINER_ENGLISH: &str = "Trainer";
const PLACEHOLDER_CHAR: char = '\u{FFFD}';
const STRING_TERMINATOR: u8 = 0x50;

impl<const LEN: usize> Gen1String<LEN> {
    pub const fn from_bytes(bytes: &[u8; LEN]) -> Self {
        Self(*bytes)
    }

    pub const fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn to_string_lossy(self) -> String {
        if self.0[0] == TRAINER_TRADE_CODE {
            return TRAINER_ENGLISH.to_owned();
        }

        self.0
            .into_iter()
            .take_while(|v| *v != STRING_TERMINATOR)
            .map(decode_international)
            .map(|o| o.unwrap_or(PLACEHOLDER_CHAR))
            .collect()
    }

    pub fn to_string_lossy_jpn(self) -> String {
        if self.0[0] == TRAINER_TRADE_CODE {
            return TRAINER_ENGLISH.to_owned();
        }

        self.0
            .into_iter()
            .take_while(|v| *v != STRING_TERMINATOR)
            .map(decode_japanese)
            .map(|o| o.unwrap_or(PLACEHOLDER_CHAR))
            .collect()
    }

    pub fn from_string(s: impl ToString) -> Self {
        let mut encoded = [0u8; LEN];
        let mut next_pos = 0usize;

        let encode = |c: char| encode_international(c, PeriodType::WesternGen1);

        for encoded_byte in s.to_string().chars().filter_map(encode) {
            encoded[next_pos] = encoded_byte;
            next_pos += 1;
            if next_pos >= LEN {
                break;
            }
        }

        if next_pos < LEN {
            encoded[next_pos] = STRING_TERMINATOR;
        }

        Self(encoded)
    }

    pub fn from_string_jpn(s: impl ToString) -> Self {
        let mut encoded = [0u8; LEN];
        let mut next_pos = 0usize;

        for encoded_byte in s.to_string().chars().filter_map(encode_japanese) {
            encoded[next_pos] = encoded_byte;
            next_pos += 1;
            if next_pos >= LEN {
                break;
            }
        }

        if next_pos < LEN {
            encoded[next_pos] = STRING_TERMINATOR;
        }

        Self(encoded)
    }

    // because both have the same N, both are enforced to be the same length and no length check is needed
    pub fn identical_until_terminator(&self, other: &Self) -> bool {
        self.0
            .into_iter()
            .take_while(|byte| *byte != STRING_TERMINATOR)
            .enumerate()
            .all(|(index, byte)| other.0[index] == byte)
    }
}

impl<const LEN: usize> Serialize for Gen1String<LEN> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.to_string_lossy().serialize(serializer)
    }
}

impl<const LEN: usize> std::fmt::Debug for Gen1String<LEN> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write;

        let mut byte_string = String::from("0x");
        for byte in self.0 {
            write!(byte_string, "{:02X}", byte)?;
        }

        f.debug_tuple("Gen1StringIntl")
            .field(&self.to_string_lossy())
            .field(&byte_string)
            .finish()
    }
}

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;

#[cfg(feature = "randomize")]
impl<const LEN: usize> Randomize for Gen1String<LEN> {
    fn randomized<R: rand::Rng>(rng: &mut R) -> Self {
        use rand::distr::{Alphanumeric, SampleString};

        let utf8: String = Alphanumeric.sample_string(rng, LEN);
        Self::from_string(&utf8)
    }
}

pub type Gen1StringIntl = Gen1String<STRING_LENGTH_INTL>;
pub type Gen1StringJp = Gen1String<STRING_LENGTH_JP>;

#[cfg(test)]
mod tests {

    const MACHOP_NAME_JPN: &str = "ワンリキー";

    #[test]
    fn machop_japanese_name_preserved_after_encode_decode() {
        let encoded = Gen1StringJp::from_string_jpn(MACHOP_NAME_JPN);
        assert_eq!(encoded.to_string_lossy_jpn(), MACHOP_NAME_JPN);
    }
}
