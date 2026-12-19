use std::fmt::Display;

use serde::Serialize;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned, transmute};

use crate::gen1::{STRING_LENGTH_INTL, STRING_LENGTH_JP};
use crate::strings::GbStringEncoding;
#[cfg(feature = "randomize")]
use crate::strings::PeriodType;

const TRAINER_TRADE_CODE: u8 = 0x5D;
const TRAINER_ENGLISH: &str = "Trainer";
const PLACEHOLDER_CHAR: char = '\u{FFFD}';
const STRING_TERMINATOR: u8 = 0x50;

#[derive(Clone, Copy, PartialEq, Eq, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C)]
pub struct Gen1StringRaw<const LEN: usize = STRING_LENGTH_INTL>([u8; LEN]);

impl<const LEN: usize> Gen1StringRaw<LEN> {
    pub const fn from_bytes(bytes: &[u8; LEN]) -> Self {
        Self(*bytes)
    }

    pub const fn bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn to_string_lossy(self, encoding: GbStringEncoding) -> String {
        if self.0[0] == TRAINER_TRADE_CODE {
            return TRAINER_ENGLISH.to_owned();
        }

        self.0
            .into_iter()
            .take_while(|v| *v != STRING_TERMINATOR)
            .map(|v| encoding.decode(v))
            .map(|o| o.unwrap_or(PLACEHOLDER_CHAR))
            .collect()
    }

    pub fn from_string(s: impl ToString, encoding: GbStringEncoding) -> Self {
        let mut encoded = [0u8; LEN];
        let mut next_pos = 0usize;

        for encoded_byte in s.to_string().chars().filter_map(|c| encoding.encode(c)) {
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

impl<const LEN: usize> Serialize for Gen1StringRaw<LEN> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.to_string_lossy(GbStringEncoding::International(PeriodType::WesternGen1))
            .serialize(serializer)
    }
}

impl<const LEN: usize> std::fmt::Debug for Gen1StringRaw<LEN> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write;

        let mut byte_string = String::from("0x");
        for byte in self.0 {
            write!(byte_string, "{:02X}", byte)?;
        }

        f.debug_tuple("Gen1StringIntl")
            .field(&self.to_string_lossy(GbStringEncoding::International(PeriodType::WesternGen1)))
            .field(&byte_string)
            .finish()
    }
}

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;

#[cfg(feature = "randomize")]
impl<const LEN: usize> Randomize for Gen1StringRaw<LEN> {
    fn randomized<R: rand::Rng>(rng: &mut R) -> Self {
        use rand::distr::{Alphanumeric, SampleString};

        let utf8: String = Alphanumeric.sample_string(rng, LEN);
        Self::from_string(
            &utf8,
            GbStringEncoding::International(PeriodType::WesternGen1),
        )
    }
}

type Gen1IntlStringRaw = Gen1StringRaw<STRING_LENGTH_INTL>;
type Gen1JpStringRaw = Gen1StringRaw<STRING_LENGTH_JP>;

#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Clone, Copy)]
pub struct Gen1StringIntl(Gen1IntlStringRaw);

const INTL_ENCODING: GbStringEncoding = GbStringEncoding::International(PeriodType::WesternGen1);

impl Gen1StringIntl {
    pub const fn from_raw(raw: Gen1IntlStringRaw) -> Self {
        Self(raw)
    }

    pub fn new(bytes: [u8; STRING_LENGTH_INTL]) -> Self {
        Self(transmute!(bytes))
    }

    pub const fn raw(self) -> Gen1IntlStringRaw {
        self.0
    }

    pub fn to_string_lossy(self) -> String {
        self.0.to_string_lossy(INTL_ENCODING)
    }

    pub fn from_string(s: impl ToString) -> Self {
        Self(Gen1StringRaw::from_string(s, INTL_ENCODING))
    }

    pub const fn bytes(&self) -> &[u8] {
        self.0.bytes()
    }
}

impl Serialize for Gen1StringIntl {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.to_string_lossy().serialize(serializer)
    }
}

impl std::fmt::Debug for Gen1StringIntl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write;

        let mut byte_string = String::from("0x");
        for byte in self.0.bytes() {
            write!(byte_string, "{:02X}", byte)?;
        }

        f.debug_tuple("Gen1StringIntl")
            .field(&self.to_string_lossy())
            .field(&byte_string)
            .finish()
    }
}

impl Display for Gen1StringIntl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_string_lossy())
    }
}

#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Clone, Copy)]
pub struct Gen1StringJp(Gen1StringRaw<STRING_LENGTH_JP>);

impl Gen1StringJp {
    pub const fn from_raw(raw: Gen1JpStringRaw) -> Self {
        Self(raw)
    }

    pub fn new(bytes: [u8; STRING_LENGTH_JP]) -> Self {
        Self(transmute!(bytes))
    }

    pub const fn raw(self) -> Gen1JpStringRaw {
        self.0
    }

    pub fn to_string_lossy(self) -> String {
        self.0.to_string_lossy(INTL_ENCODING)
    }

    pub fn from_string(s: impl ToString) -> Self {
        Self(Gen1StringRaw::from_string(s, INTL_ENCODING))
    }

    pub const fn bytes(&self) -> &[u8] {
        self.0.bytes()
    }
}

impl Serialize for Gen1StringJp {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.to_string_lossy().serialize(serializer)
    }
}

impl std::fmt::Debug for Gen1StringJp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use std::fmt::Write;

        let mut byte_string = String::from("0x");
        for byte in self.0.bytes() {
            write!(byte_string, "{:02X}", byte)?;
        }

        f.debug_tuple("Gen1StringJp")
            .field(&self.to_string_lossy())
            .field(&byte_string)
            .finish()
    }
}

impl Display for Gen1StringJp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_string_lossy())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MACHOP_NAME_JPN: &str = "ワンリキー";

    #[test]
    fn machop_japanese_name_preserved_after_encode_decode() {
        let encoded = Gen1StringJp::from_string(MACHOP_NAME_JPN);
        assert_eq!(encoded.to_string_lossy(), MACHOP_NAME_JPN);
    }
}
