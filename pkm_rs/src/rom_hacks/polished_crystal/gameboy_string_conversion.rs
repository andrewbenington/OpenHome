pub(crate) use crate::rom_hacks::polished_crystal::utils::LazyMap;
use std::collections::HashMap;
use std::sync::LazyLock;
use pkm_rs_types::strings::SizedUtf16String;

static GAMEBOY_BYTE_CHAR_MAPPING: LazyMap<u8, char> = 
  LazyLock::new(|| HashMap::from([
    (0x7fu8, ' '),
    (0x80u8, 'A'),
    (0x81u8, 'B'),
    (0x82u8, 'C'),
    (0x83u8, 'D'),
    (0x84u8, 'E'),
    (0x85u8, 'F'),
    (0x86u8, 'G'),
    (0x87u8, 'H'),
    (0x88u8, 'I'),
    (0x89u8, 'J'),
    (0x8au8, 'K'),
    (0x8bu8, 'L'),
    (0x8cu8, 'M'),
    (0x8du8, 'N'),
    (0x8eu8, 'O'),
    (0x8fu8, 'P'),
    (0x90u8, 'Q'),
    (0x91u8, 'R'),
    (0x92u8, 'S'),
    (0x93u8, 'T'),
    (0x94u8, 'U'),
    (0x95u8, 'V'),
    (0x96u8, 'W'),
    (0x97u8, 'X'),
    (0x98u8, 'Y'),
    (0x99u8, 'Z'),
    (0x9au8, '('),
    (0x9bu8, ')'),
    (0x9cu8, ':'),
    (0x9du8, ';'),
    (0x9eu8, '['),
    (0x9fu8, ']'),
    (0xa0u8, 'a'),
    (0xa1u8, 'b'),
    (0xa2u8, 'c'),
    (0xa3u8, 'd'),
    (0xa4u8, 'e'),
    (0xa5u8, 'f'),
    (0xa6u8, 'g'),
    (0xa7u8, 'h'),
    (0xa8u8, 'i'),
    (0xa9u8, 'j'),
    (0xaau8, 'k'),
    (0xabu8, 'l'),
    (0xacu8, 'm'),
    (0xadu8, 'n'),
    (0xaeu8, 'o'),
    (0xafu8, 'p'),
    (0xb0u8, 'q'),
    (0xb1u8, 'r'),
    (0xb2u8, 's'),
    (0xb3u8, 't'),
    (0xb4u8, 'u'),
    (0xb5u8, 'v'),
    (0xb6u8, 'w'),
    (0xb7u8, 'x'),
    (0xb8u8, 'y'),
    (0xb9u8, 'z'),
    (0xbau8, 'à'),
    (0xbbu8, 'è'),
    (0xbcu8, 'é'),
    (0xbdu8, 'ù'),
    (0xbeu8, 'À'),
    (0xbfu8, 'Á'),
    (0xc0u8, 'Ä'),
    (0xc1u8, 'Ö'),
    (0xc2u8, 'Ü'),
    (0xc3u8, 'ä'),
    (0xc4u8, 'ö'),
    (0xc5u8, 'ü'),
    (0xc6u8, 'È'),
    (0xc7u8, 'É'),
    (0xc8u8, 'Ì'),
    (0xc9u8, 'Í'),
    (0xcau8, 'Ñ'),
    (0xcbu8, 'Ò'),
    (0xccu8, 'Ó'),
    (0xcdu8, 'Ù'),
    (0xceu8, 'Ú'),
    (0xcfu8, 'á'),
    (0xd0u8, 'ì'),
    (0xd1u8, 'í'),
    (0xd2u8, 'ñ'),
    (0xd3u8, 'ò'),
    (0xd4u8, 'ó'),
    (0xd5u8, 'ú'),
    (0xe0u8, '’'),
    (0xe1u8, 'ᴘ'),
    (0xe2u8, 'ᴍ'),
    (0xe3u8, '-'),
    (0xe6u8, '?'),
    (0xe7u8, '!'),
    (0xe8u8, '.'),
    (0xefu8, '♂'),
    (0xf1u8, '×'),
    (0xf2u8, '.'),
    (0xf3u8, '/'),
    (0xf4u8, ','),
    (0xf5u8, '♀'),
    (0xf6u8, '0'),
    (0xf7u8, '1'),
    (0xf8u8, '2'),
    (0xf9u8, '3'),
    (0xfau8, '4'),
    (0xfbu8, '5'),
    (0xfcu8, '6'),
    (0xfdu8, '7'),
    (0xfeu8, '8'),
    (0xffu8, '9'),
  ]))
;

pub fn get_gb_char_from_byte(byte: &u8) -> char {
  let map: HashMap<u8, char> = GAMEBOY_BYTE_CHAR_MAPPING.clone();
  if map.contains_key(byte) {
    map[byte]
  } else {
    '\0'
  }
}

pub fn convert_to_gb_string<const N: usize>(name_arr: &[u8; N]) -> Vec<char> {
  name_arr.iter().map(|x| get_gb_char_from_byte(x)).collect()
}

pub fn parse_gb_string<const N: usize>(name_arr: &[u8; N]) -> SizedUtf16String<26> {

  // Note that we call get_gb_char_from_byte() when processing the stored name, since
  // player names in Game Boy games have a different mapping to Latin characters than
  // other main series games.
  let vec_char: Vec<char> = convert_to_gb_string(name_arr);
  let name_as_string: String = vec_char.iter().cloned().collect::<String>();
  SizedUtf16String::from(name_as_string.as_str())
}