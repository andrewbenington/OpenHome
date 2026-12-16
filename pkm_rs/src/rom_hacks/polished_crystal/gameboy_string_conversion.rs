pub(crate) use crate::rom_hacks::polished_crystal::utils::LazyMap;
use pkm_rs_types::strings::SizedUtf16String;
use std::collections::HashMap;
use std::sync::LazyLock;

static GAMEBOY_BYTE_CHAR_MAPPING: LazyMap<u8, char> = LazyLock::new(|| {
  HashMap::from([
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
    (0x9cu8, '.'),
    (0x9du8, ','),
    (0x9eu8, '?'),
    (0x9fu8, '!'),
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
    (0xbau8, '“'),
    (0xbbu8, '”'),
    (0xbcu8, '-'),
    (0xbdu8, ':'),
    (0xbeu8, '♂'),
    (0xbfu8, '♀'),
    (0xc0u8, '\''),
    (0xc9u8, 'É'),
    (0xcau8, 'á'),
    (0xc8u8, 'é'),
    (0xcbu8, 'ê'),
    (0xccu8, 'í'),
    (0xcdu8, 'ó'),
    (0xceu8, '¿'),
    (0xcfu8, '¡'),
    (0xd5u8, '№'),
    (0xd8u8, '&'),
    (0xd9u8, '♪'),
    (0xdau8, '♥'),
    (0xdbu8, '×'),
    (0xdcu8, '/'),
    (0xddu8, '%'),
    (0xdeu8, '+'),
    (0xe0u8, '0'),
    (0xe1u8, '1'),
    (0xe2u8, '2'),
    (0xe3u8, '3'),
    (0xe4u8, '4'),
    (0xe5u8, '5'),
    (0xe6u8, '6'),
    (0xe7u8, '7'),
    (0xe8u8, '8'),
    (0xe9u8, '9'),
    (0xeau8, '¥'),
    (0xebu8, '…'),
    (0xecu8, '★'),
    (0xedu8, '▼'),
    (0xeeu8, '▲'),
    (0xefu8, '◀'),
    (0xf0u8, '▶'),
    (0xf1u8, '×'),
  ])
});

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
