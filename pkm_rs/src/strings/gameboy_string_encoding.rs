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

        // unused characters
        198 => Some('È'),
        199 => Some('É'),
        200 => Some('Ì'),
        201 => Some('Í'), // Used in Spanish MANÍA in-game trade: inaccessible from keyboard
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
        225 => Some('ᴘ'), /* Pk */
        226 => Some('ᴍ'), /* Mn */
        227 => Some('-'),
        230 => Some('?'),
        231 => Some('!'),
        232 => Some('.'), // Alias decimal point to .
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

/*
 * The Japanese Gen 1/2 character table. Katakana run from 0x80 but omit ヘ
 * and リ (the games share the hiragana glyphs for them); hiragana follow
 * from 0xB1. Dakuten/handakuten kana are precomposed glyphs stored at low
 * code points offset from their plain counterparts:
 *   katakana + dakuten:    plain byte - 0x80 (ガ 0x05 ... ド 0x13, バ行 0x19-0x1C)
 *   hiragana + dakuten:    plain byte - 0x90 (が 0x26 ... ど 0x34, ば行 0x3A-0x3E)
 *   katakana + handakuten: plain byte - 0x59 (パ 0x40 ... ポ 0x43)
 *   hiragana + handakuten: plain byte - 0x86 (ぱ 0x44 ... ぽ 0x48)
 * ベ/ペ share the hiragana べ/ぺ glyphs (as ヘ shares へ).
 */

// Below arrays are named after the difference between each character's array index and its encoded byte (i.e. KATAKANA_19 characters correspond to their array index plus 0x19)

const KATAKANA_80: [char; 49] = [
    'ア', 'イ', 'ウ', 'エ', 'オ', 'カ', 'キ', 'ク', 'ケ', 'コ', 'サ', 'シ', 'ス', 'セ', 'ソ', 'タ',
    'チ', 'ツ', 'テ', 'ト', 'ナ', 'ニ', 'ヌ', 'ネ', 'ノ', 'ハ', 'ヒ', 'フ', 'ホ', 'マ', 'ミ', 'ム',
    'メ', 'モ', 'ヤ', 'ユ', 'ヨ', 'ラ', 'ル', 'レ', 'ロ', 'ワ', 'ヲ', 'ン', 'ッ', 'ャ', 'ュ', 'ョ',
    'ィ',
];
const HIRAGANA_B1: [char; 50] = [
    'あ', 'い', 'う', 'え', 'お', 'か', 'き', 'く', 'け', 'こ', 'さ', 'し', 'す', 'せ', 'そ', 'た',
    'ち', 'つ', 'て', 'と', 'な', 'に', 'ぬ', 'ね', 'の', 'は', 'ひ', 'ふ', 'へ', 'ほ', 'ま', 'み',
    'む', 'め', 'も', 'や', 'ゆ', 'よ', 'ら', 'リ', 'る', 'れ', 'ろ', 'わ', 'を', 'ん', 'っ', 'ゃ',
    'ゅ', 'ょ',
];
const KATAKANA_05: [char; 15] = [
    'ガ', 'ギ', 'グ', 'ゲ', 'ゴ', 'ザ', 'ジ', 'ズ', 'ゼ', 'ゾ', 'ダ', 'ヂ', 'ヅ', 'デ', 'ド',
];
const KATAKANA_19: [char; 4] = ['バ', 'ビ', 'ブ', 'ボ'];
const KATAKANA_40: [char; 4] = ['パ', 'ピ', 'プ', 'ポ'];
const HIRAGANA_26: [char; 15] = [
    'が', 'ぎ', 'ぐ', 'げ', 'ご', 'ざ', 'じ', 'ず', 'ぜ', 'ぞ', 'だ', 'ぢ', 'づ', 'で', 'ど',
];
const HIRAGANA_3A: [char; 5] = ['ば', 'び', 'ぶ', 'べ', 'ぼ'];
const HIRAGANA_44: [char; 5] = ['ぱ', 'ぴ', 'ぷ', 'ぺ', 'ぽ'];

pub const fn decode_japanese(byte: u8) -> Option<char> {
    Some(match byte {
        0x05..=0x13 => KATAKANA_05[(byte - 0x05) as usize],
        0x19..=0x1C => KATAKANA_19[(byte - 0x19) as usize],
        0x26..=0x34 => HIRAGANA_26[(byte - 0x26) as usize],
        0x3A..=0x3E => HIRAGANA_3A[(byte - 0x3A) as usize],
        0x40..=0x43 => KATAKANA_40[(byte - 0x40) as usize],
        0x44..=0x48 => HIRAGANA_44[(byte - 0x44) as usize],

        0x7F => ' ',
        0x80..=0xB0 => KATAKANA_80[(byte - 0x80) as usize],
        0xB1..=0xE2 => HIRAGANA_B1[(byte - 0xB1) as usize],
        0xE3 => 'ー',
        0xE9 => 'ァ',
        0xEA => 'ゥ',
        0xEB => 'ェ',
        0xEF => '♂',
        0xF4 => 'ォ',
        0xF5 => '♀',
        0xF6..=0xFF => (b'0' + (byte - 0xF6)) as char,

        _ => return None,
    })
}

pub const fn encode_japanese(v: char) -> Option<u8> {
    Some(match v {
        ' ' => 0x7F,
        'ー' => 0xE3,
        'ァ' => 0xE9,
        'ゥ' => 0xEA,
        'ェ' => 0xEB,
        '♂' => 0xEF,
        'ォ' => 0xF4,
        '♀' => 0xF5,
        '0'..='9' => 0xF6 + (v as u8 - b'0'),

        'ア' => 0x80,
        'イ' => 0x81,
        'ウ' => 0x82,
        'エ' => 0x83,
        'オ' => 0x84,
        'カ' => 0x85,
        'キ' => 0x86,
        'ク' => 0x87,
        'ケ' => 0x88,
        'コ' => 0x89,
        'サ' => 0x8A,
        'シ' => 0x8B,
        'ス' => 0x8C,
        'セ' => 0x8D,
        'ソ' => 0x8E,
        'タ' => 0x8F,
        'チ' => 0x90,
        'ツ' => 0x91,
        'テ' => 0x92,
        'ト' => 0x93,
        'ナ' => 0x94,
        'ニ' => 0x95,
        'ヌ' => 0x96,
        'ネ' => 0x97,
        'ノ' => 0x98,
        'ハ' => 0x99,
        'ヒ' => 0x9A,
        'フ' => 0x9B,
        'ホ' => 0x9C,
        'マ' => 0x9D,
        'ミ' => 0x9E,
        'ム' => 0x9F,
        'メ' => 0xA0,
        'モ' => 0xA1,
        'ヤ' => 0xA2,
        'ユ' => 0xA3,
        'ヨ' => 0xA4,
        'ラ' => 0xA5,
        'ル' => 0xA6,
        'レ' => 0xA7,
        'ロ' => 0xA8,
        'ワ' => 0xA9,
        'ヲ' => 0xAA,
        'ン' => 0xAB,
        'ッ' => 0xAC,
        'ャ' => 0xAD,
        'ュ' => 0xAE,
        'ョ' => 0xAF,
        'ィ' => 0xB0,

        'あ' => 0xB1,
        'い' => 0xB2,
        'う' => 0xB3,
        'え' => 0xB4,
        'お' => 0xB5,
        'か' => 0xB6,
        'き' => 0xB7,
        'く' => 0xB8,
        'け' => 0xB9,
        'こ' => 0xBA,
        'さ' => 0xBB,
        'し' => 0xBC,
        'す' => 0xBD,
        'せ' => 0xBE,
        'そ' => 0xBF,
        'た' => 0xC0,
        'ち' => 0xC1,
        'つ' => 0xC2,
        'て' => 0xC3,
        'と' => 0xC4,
        'な' => 0xC5,
        'に' => 0xC6,
        'ぬ' => 0xC7,
        'ね' => 0xC8,
        'の' => 0xC9,
        'は' => 0xCA,
        'ひ' => 0xCB,
        'ふ' => 0xCC,
        'へ' | 'ヘ' => 0xCD,
        'ほ' => 0xCE,
        'ま' => 0xCF,
        'み' => 0xD0,
        'む' => 0xD1,
        'め' => 0xD2,
        'も' => 0xD3,
        'や' => 0xD4,
        'ゆ' => 0xD5,
        'よ' => 0xD6,
        'ら' => 0xD7,
        'リ' | 'り' => 0xD8,
        'る' => 0xD9,
        'れ' => 0xDA,
        'ろ' => 0xDB,
        'わ' => 0xDC,
        'を' => 0xDD,
        'ん' => 0xDE,
        'っ' => 0xDF,
        'ゃ' => 0xE0,
        'ゅ' => 0xE1,
        'ょ' => 0xE2,

        'ガ' => 0x05,
        'ギ' => 0x06,
        'グ' => 0x07,
        'ゲ' => 0x08,
        'ゴ' => 0x09,
        'ザ' => 0x0A,
        'ジ' => 0x0B,
        'ズ' => 0x0C,
        'ゼ' => 0x0D,
        'ゾ' => 0x0E,
        'ダ' => 0x0F,
        'ヂ' => 0x10,
        'ヅ' => 0x11,
        'デ' => 0x12,
        'ド' => 0x13,
        'バ' => 0x19,
        'ビ' => 0x1A,
        'ブ' => 0x1B,
        'ボ' => 0x1C, // ベ is below

        'が' => 0x26,
        'ぎ' => 0x27,
        'ぐ' => 0x28,
        'げ' => 0x29,
        'ご' => 0x2A,
        'ざ' => 0x2B,
        'じ' => 0x2C,
        'ず' => 0x2D,
        'ぜ' => 0x2E,
        'ぞ' => 0x2F,
        'だ' => 0x30,
        'ぢ' => 0x31,
        'づ' => 0x32,
        'で' => 0x33,
        'ど' => 0x34,
        'ば' => 0x3A,
        'び' => 0x3B,
        'ぶ' => 0x3C,
        'べ' | 'ベ' => 0x3D,
        'ぼ' => 0x3E,

        'パ' => 0x40,
        'ピ' => 0x41,
        'プ' => 0x42,
        'ポ' => 0x43, // ペ is below
        'ぱ' => 0x44,
        'ぴ' => 0x45,
        'ぷ' => 0x46,
        'ぺ' | 'ペ' => 0x47,
        'ぽ' => 0x48,

        _ => return None,
    })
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

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_name = decodeGbStringJapanese)]
#[allow(clippy::missing_const_for_fn)]
pub fn decode_gb_string_japanese(byte: u8) -> Option<char> {
    decode_japanese(byte)
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_name = encodeGbStringJapanese)]
#[allow(clippy::missing_const_for_fn)]
pub fn encode_gb_string_japanese(character: char) -> Option<u8> {
    encode_japanese(character)
}

#[cfg(test)]
mod tests {
    use crate::strings::Gen1StringJp;

    const MACHOP_NAME_JPN: &str = "ワンリキー";

    #[test]
    fn machop_japanese_name_preserved_after_encode_decode() {
        let encoded = Gen1StringJp::from_string_jpn(MACHOP_NAME_JPN);
        assert_eq!(encoded.to_string_lossy_jpn(), MACHOP_NAME_JPN);
    }
}
