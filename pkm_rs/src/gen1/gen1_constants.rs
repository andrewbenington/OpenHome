pub(crate) const PK1_BOXDATA_SIZE: usize = 33;
pub(crate) const PK1_FILE_SIZE_INTL: usize = 69;
pub(crate) const PK1_FILE_SIZE_JP: usize = 59;

pub(crate) const PK1_FILE_SIZE_NO_HEADER_INTL: usize = PK1_FILE_SIZE_INTL - PK1_HEADER_SIZE;
pub(crate) const PK1_FILE_SIZE_NO_HEADER_JP: usize = PK1_FILE_SIZE_JP - PK1_HEADER_SIZE;

pub const BOX_COUNT_INTL_U8: u8 = 12;
pub const BOX_COUNT_INTL: usize = BOX_COUNT_INTL_U8 as usize;

pub const BOX_COUNT_JP_U8: u8 = 8;
pub const BOX_COUNT_JP: usize = BOX_COUNT_JP_U8 as usize;

pub const BOX_ROWS_INTL: u8 = 4;
pub const BOX_COLS_INTL: u8 = 5;
pub const BOX_SLOTS_INTL_U8: u8 = BOX_ROWS_INTL * BOX_COLS_INTL;
pub const BOX_SLOTS_INTL: usize = BOX_SLOTS_INTL_U8 as usize;
pub const MAX_BOX_SLOT_INTL: usize = BOX_SLOTS_INTL - 1;

pub const BOX_ROWS_JP: u8 = 5;
pub const BOX_COLS_JP: u8 = 6;
pub const BOX_SLOTS_JP_U8: u8 = BOX_ROWS_JP * BOX_COLS_JP;
pub const BOX_SLOTS_JP: usize = BOX_SLOTS_JP_U8 as usize;
pub const MAX_BOX_SLOT_JP: usize = BOX_SLOTS_JP - 1;

pub const SAVE_SIZE_BYTES: usize = 0x8000;
pub const BOX_DATA_SIZE_INTL: usize =
    (((STRING_LENGTH_INTL * 2) + PK1_BOXDATA_SIZE + 1) * BOX_SLOTS_INTL) + 2; // 0x462
pub const BOX_DATA_SIZE_JP: usize =
    (((STRING_LENGTH_JP * 2) + PK1_BOXDATA_SIZE + 1) * BOX_SLOTS_JP) + 2; // 0x566

pub const STRING_LENGTH_INTL: usize = 11;
pub const STRING_LENGTH_JP: usize = 6;

pub const PK1_HEADER_SIZE: usize = 3;

pub const PARTY_OFFSET_JP: usize = 0x2ed5;

pub trait Gen1Constants {
    const PK1_FILE_SIZE: usize;

    const BOX_COUNT_U8: u8;
    const BOX_COUNT: usize = Self::BOX_COUNT_U8 as usize;

    const BOX_ROWS: u8;
    const BOX_COLS: u8;
    const BOX_SLOTS_U8: u8 = Self::BOX_ROWS * Self::BOX_COLS;
    const BOX_SLOTS: usize = Self::BOX_SLOTS_U8 as usize;

    const BOX_DATA_SIZE: usize =
        (((Self::STRING_LENGTH * 2) + PK1_BOXDATA_SIZE + 1) * Self::BOX_SLOTS) + 2; // 0x462

    const STRING_LENGTH: usize;
}

pub struct Gen1Intl;

impl Gen1Constants for Gen1Intl {
    const PK1_FILE_SIZE: usize = 69;

    const BOX_COUNT_U8: u8 = 12;
    const BOX_ROWS: u8 = 4;
    const BOX_COLS: u8 = 5;

    const STRING_LENGTH: usize = 11;
}

pub struct Gen1Japan;

impl Gen1Constants for Gen1Japan {
    const PK1_FILE_SIZE: usize = 59;

    const BOX_COUNT_U8: u8 = 8;
    const BOX_ROWS: u8 = 5;
    const BOX_COLS: u8 = 6;

    const STRING_LENGTH: usize = 6;
}
