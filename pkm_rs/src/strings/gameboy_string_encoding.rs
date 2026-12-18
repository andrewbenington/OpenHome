use serde::Serialize;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

use crate::gen1::{STRING_LENGTH_INTL, STRING_LENGTH_JP};

pub const fn decode_international(key: u8) -> Option<char> {
    match key {
        127 => Some(' '),
        128 => Some('A'),
        129 => Some('B'),
        130 => Some('C'),
        131 => Some('D'),
        132 => Some('E'),
        133 => Some('F'),
        134 => Some('G'),
        135 => Some('H'),
        136 => Some('I'),
        137 => Some('J'),
        138 => Some('K'),
        139 => Some('L'),
        140 => Some('M'),
        141 => Some('N'),
        142 => Some('O'),
        143 => Some('P'),
        144 => Some('Q'),
        145 => Some('R'),
        146 => Some('S'),
        147 => Some('T'),
        148 => Some('U'),
        149 => Some('V'),
        150 => Some('W'),
        151 => Some('X'),
        152 => Some('Y'),
        153 => Some('Z'),
        154 => Some('('),
        155 => Some(')'),
        156 => Some(':'),
        157 => Some(';'),
        158 => Some('['),
        159 => Some(']'),
        160 => Some('a'),
        161 => Some('b'),
        162 => Some('c'),
        163 => Some('d'),
        164 => Some('e'),
        165 => Some('f'),
        166 => Some('g'),
        167 => Some('h'),
        168 => Some('i'),
        169 => Some('j'),
        170 => Some('k'),
        171 => Some('l'),
        172 => Some('m'),
        173 => Some('n'),
        174 => Some('o'),
        175 => Some('p'),
        176 => Some('q'),
        177 => Some('r'),
        178 => Some('s'),
        179 => Some('t'),
        180 => Some('u'),
        181 => Some('v'),
        182 => Some('w'),
        183 => Some('x'),
        184 => Some('y'),
        185 => Some('z'),
        186 => Some('à'),
        187 => Some('è'),
        188 => Some('é'),
        189 => Some('ù'),
        190 => Some('À'),
        191 => Some('Á'),
        192 => Some('Ä'),
        193 => Some('Ö'),
        194 => Some('Ü'),
        195 => Some('ä'),
        196 => Some('ö'),
        197 => Some('ü'),
        198 => Some('È'),
        199 => Some('É'),
        200 => Some('Ì'),
        201 => Some('Í'),
        202 => Some('Ñ'),
        203 => Some('Ò'),
        204 => Some('Ó'),
        205 => Some('Ù'),
        206 => Some('Ú'),
        207 => Some('á'),
        208 => Some('ì'),
        209 => Some('í'),
        210 => Some('ñ'),
        211 => Some('ò'),
        212 => Some('ó'),
        213 => Some('ú'),
        224 => Some('’'),
        225 => Some('ᴘ'),
        226 => Some('ᴍ'),
        227 => Some('-'),
        230 => Some('?'),
        231 => Some('!'),
        232 => Some('.'),
        239 => Some('♂'),
        241 => Some('×'),
        242 => Some('.'),
        243 => Some('/'),
        244 => Some(','),
        245 => Some('♀'),
        246 => Some('0'),
        247 => Some('1'),
        248 => Some('2'),
        249 => Some('3'),
        250 => Some('4'),
        251 => Some('5'),
        252 => Some('6'),
        253 => Some('7'),
        254 => Some('8'),
        255 => Some('9'),
        _ => None,
    }
}

pub enum PeriodType {
    WesternGen1, // used in user input in western gen 1 games, but not in MR.MIME
    Standard,    // used for non-western game user input, MR.MIME, and all gen 2 user input
}

pub const fn encode_international(value: char, period_type: PeriodType) -> Option<u8> {
    match value {
        ' ' => Some(127),
        'A' => Some(128),
        'B' => Some(129),
        'C' => Some(130),
        'D' => Some(131),
        'E' => Some(132),
        'F' => Some(133),
        'G' => Some(134),
        'H' => Some(135),
        'I' => Some(136),
        'J' => Some(137),
        'K' => Some(138),
        'L' => Some(139),
        'M' => Some(140),
        'N' => Some(141),
        'O' => Some(142),
        'P' => Some(143),
        'Q' => Some(144),
        'R' => Some(145),
        'S' => Some(146),
        'T' => Some(147),
        'U' => Some(148),
        'V' => Some(149),
        'W' => Some(150),
        'X' => Some(151),
        'Y' => Some(152),
        'Z' => Some(153),
        '(' => Some(154),
        ')' => Some(155),
        ':' => Some(156),
        ';' => Some(157),
        '[' => Some(158),
        ']' => Some(159),
        'a' => Some(160),
        'b' => Some(161),
        'c' => Some(162),
        'd' => Some(163),
        'e' => Some(164),
        'f' => Some(165),
        'g' => Some(166),
        'h' => Some(167),
        'i' => Some(168),
        'j' => Some(169),
        'k' => Some(170),
        'l' => Some(171),
        'm' => Some(172),
        'n' => Some(173),
        'o' => Some(174),
        'p' => Some(175),
        'q' => Some(176),
        'r' => Some(177),
        's' => Some(178),
        't' => Some(179),
        'u' => Some(180),
        'v' => Some(181),
        'w' => Some(182),
        'x' => Some(183),
        'y' => Some(184),
        'z' => Some(185),
        'à' => Some(186),
        'è' => Some(187),
        'é' => Some(188),
        'ù' => Some(189),
        'À' => Some(190),
        'Á' => Some(191),
        'Ä' => Some(192),
        'Ö' => Some(193),
        'Ü' => Some(194),
        'ä' => Some(195),
        'ö' => Some(196),
        'ü' => Some(197),
        'È' => Some(198),
        'É' => Some(199),
        'Ì' => Some(200),
        'Í' => Some(201),
        'Ñ' => Some(202),
        'Ò' => Some(203),
        'Ó' => Some(204),
        'Ù' => Some(205),
        'Ú' => Some(206),
        'á' => Some(207),
        'ì' => Some(208),
        'í' => Some(209),
        'ñ' => Some(210),
        'ò' => Some(211),
        'ó' => Some(212),
        'ú' => Some(213),
        '’' => Some(224),
        'ᴘ' => Some(225),
        'ᴍ' => Some(226),
        '-' => Some(227),
        '?' => Some(230),
        '!' => Some(231),
        '.' => Some(match period_type {
            PeriodType::WesternGen1 => 232,
            PeriodType::Standard => 242,
        }),
        '♂' => Some(239),
        '×' => Some(241),
        '/' => Some(243),
        ',' => Some(244),
        '♀' => Some(245),
        '0' => Some(246),
        '1' => Some(247),
        '2' => Some(248),
        '3' => Some(249),
        '4' => Some(250),
        '5' => Some(251),
        '6' => Some(252),
        '7' => Some(253),
        '8' => Some(254),
        '9' => Some(255),
        _ => None,
    }
}

const STRING_TERMINATOR: u8 = 0x50;
const TRAINER_TRADE_CODE: u8 = 0x5D;
const TRAINER_ENGLISH: &str = "Trainer";
const PLACEHOLDER_CHAR: char = '\u{FFFD}';

#[derive(Clone, Copy, PartialEq, Eq, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C)]
pub struct Gen1String<const LEN: usize = STRING_LENGTH_INTL>([u8; LEN]);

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

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_name = decodeGbStringInternational)]
#[allow(clippy::missing_const_for_fn)]
pub fn decode_gb_string_international(byte: u8) -> Option<char> {
    decode_international(byte)
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_name = encodeGen1StringInternational)]
#[allow(clippy::missing_const_for_fn)]
pub fn encode_gen1_string_international(character: char) -> Option<u8> {
    encode_international(character, PeriodType::WesternGen1)
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_name = encodeGen2StringInternational)]
#[allow(clippy::missing_const_for_fn)]
pub fn encode_gen2_string_international(character: char) -> Option<u8> {
    encode_international(character, PeriodType::Standard)
}
