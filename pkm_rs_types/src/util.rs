pub const fn get_flag(bytes: &[u8], byte_offset: usize, bit_index: usize) -> bool {
    let byte_index = byte_offset + (bit_index / 8);
    let bit_index: u8 = (bit_index % 8) as u8;
    bit_is_set(bytes[byte_index], bit_index)
}

pub const fn set_flag(bytes: &mut [u8], byte_offset: usize, bit_index: usize, value: bool) {
    let byte_index = byte_offset + (bit_index / 8);
    let bit_index: u8 = (bit_index % 8) as u8;
    bytes[byte_index] = set_bit(bytes[byte_index], bit_index, value);
}

/// Sets or clears a bit depending on `on`.
pub const fn set_bit(data: u8, bit: u8, value: bool) -> u8 {
    assert!(bit < (u8::BITS as u8), "bit index out of range");
    let mask = 1 << bit;
    if value { data | mask } else { data & !mask }
}

pub const fn bit_is_set(byte: u8, bit_index: u8) -> bool {
    ((byte >> bit_index) & 1) == 1
}

pub fn write_uint3_to_bits(value: u8, byte: &mut u8, bit_offset: u8) {
    if bit_offset > 3 {
        panic!("bit_offset but be <= 5 for a 3 bit integer")
    }
    let bit_mask: u8 = 0b111 << bit_offset;
    let bit_mask_inverted = !bit_mask;

    *byte &= bit_mask_inverted;
    *byte |= (value << bit_offset) & bit_mask;
}

pub fn read_uint3_from_bits(byte: u8, bit_offset: u8) -> u8 {
    if bit_offset > 3 {
        panic!("bit_offset but be <= 5 for a 3 bit integer")
    }
    let bit_mask: u8 = 0b111 << bit_offset;
    (byte & bit_mask) >> bit_offset
}

pub fn write_uint5_to_bits(value: u8, byte: &mut u8, bit_offset: u8) {
    if bit_offset > 3 {
        panic!("bit_offset but be <= 3 for a 5 bit integer")
    }
    let bit_mask: u8 = 0b11111 << bit_offset;
    let bit_mask_inverted = !bit_mask;

    *byte &= bit_mask_inverted;
    *byte |= (value << bit_offset) & bit_mask;
}

pub fn read_uint5_from_bits(byte: u8, bit_offset: u8) -> u8 {
    if bit_offset > 3 {
        panic!("bit_offset but be <= 3 for a 5 bit integer")
    }
    let bit_mask: u8 = 0b11111 << bit_offset;
    (byte & bit_mask) >> bit_offset
}

pub const fn pid_upper_lower(pid: u32) -> (u16, u16) {
    (((pid >> 16) & 0xffff) as u16, (pid & 0xffff) as u16)
}

pub const fn extract_shininess_from_byte_polished_crystal(shiny_byte : u8) -> bool {
    (shiny_byte >> 7) == 1
}

pub const fn shiny_xor_value(pid: u32, trainer_id: u16, secret_id: u16) -> u16 {
    let (pid_upper, pid_lower) = pid_upper_lower(pid);
    pid_upper ^ pid_lower ^ trainer_id ^ secret_id
}

// find and replace
// u16::from_le_bytes\(bytes\[(\d+)\.\.\d+\]\.try_into\(\).unwrap\(\)\)
// read_u16_le!(bytes, $1)
#[macro_export]
macro_rules! read_u16_le {
    ($bytes:expr, $start:expr) => {
        u16::from_le_bytes([$bytes[$start], $bytes[$start + 1]])
    };
}

#[macro_export]
macro_rules! read_u16_be {
    ($bytes:expr, $start:expr) => {
        u16::from_be_bytes([$bytes[$start], $bytes[$start + 1]])
    };
}

#[macro_export]
macro_rules! read_u32_le {
    ($bytes:expr, $start:expr) => {
        u32::from_le_bytes([
            $bytes[$start],
            $bytes[$start + 1],
            $bytes[$start + 2],
            $bytes[$start + 3],
        ])
    };
}

#[macro_export]
macro_rules! read_u24_be {
    ($bytes:expr, $start:expr) => {
        u32::from_be_bytes([
            0,
            $bytes[$start],
            $bytes[$start + 1],
            $bytes[$start + 2],
        ])
    };
}

#[macro_export]
macro_rules! read_u64_le {
    ($bytes:expr, $start:expr) => {
        u64::from_le_bytes([
            $bytes[$start],
            $bytes[$start + 1],
            $bytes[$start + 2],
            $bytes[$start + 3],
            $bytes[$start + 4],
            $bytes[$start + 5],
            $bytes[$start + 6],
            $bytes[$start + 7],
        ])
    };
}

#[macro_export]
macro_rules! read_f32_le {
    ($bytes:expr, $start:expr) => {
        u32::from_le_bytes([
            $bytes[$start],
            $bytes[$start + 1],
            $bytes[$start + 2],
            $bytes[$start + 3],
        ])
    };
}

mod tests {

    #[test]
    fn uint3_write() {
        let mut byte = 0b00000000;
        crate::util::write_uint3_to_bits(1, &mut byte, 3);
        assert_eq!(byte, 0b00001000);
    }

    #[test]
    fn uint3_write_overrides_existing() {
        let mut byte = 0b11111111;
        crate::util::write_uint3_to_bits(0, &mut byte, 1);
        assert_eq!(byte, 0b11110001);
    }

    #[test]
    fn uint5_write() {
        let mut byte = 0b00000000;
        crate::util::write_uint5_to_bits(1, &mut byte, 3);
        assert_eq!(byte, 0b00001000);
    }

    #[test]
    fn uint5_write_overrides_existing() {
        let mut byte = 0b11111111;
        crate::util::write_uint5_to_bits(0, &mut byte, 1);
        assert_eq!(byte, 0b11000001);
    }
}
