mod gen1_pokemon_index;

// these types are specialized to be compatible with zerocopy and should not be used outside the gen 1 code.
mod gen1_zerocopy;

mod gen1_box;
mod gen1_save;
#[cfg(feature = "wasm")]
mod gen1_wasm;
mod pk1_buffer;
mod pk1_intl;
mod pk1_list;
mod pk1_stored;

pub use pk1_buffer::{PK1_FILE_SIZE, PK1_FILE_SIZE_NO_HEADER, PK1_HEADER_SIZE};
pub use pk1_intl::*;
pub use pk1_list::BoxFull;
pub use pk1_stored::Pk1StoredRaw;
use static_assertions::const_assert;

use crate::gen1::pk1_buffer::Pk1IntlBoxRaw;

pub(crate) const PK1_BOXDATA_SIZE_INTL: usize = 33;
pub(crate) const PK1_SIZE_INTL: usize = 69;

const_assert!(PK1_BOXDATA_SIZE_INTL == size_of::<Pk1IntlBoxRaw>());

pub const BOX_COUNT_INTL_U8: u8 = 12;
pub const BOX_COUNT_INTL: usize = BOX_COUNT_INTL_U8 as usize;

pub const BOX_ROWS_INTL: u8 = 4;
pub const BOX_COLS_INTL: u8 = 5;
pub const BOX_SLOTS_INTL_U8: u8 = BOX_ROWS_INTL * BOX_COLS_INTL;
pub const BOX_SLOTS_INTL: usize = BOX_SLOTS_INTL_U8 as usize;

pub const SAVE_SIZE_BYTES: usize = 0x8000;
pub const BOX_DATA_SIZE_INTL: usize = (((11 * 2) + PK1_BOXDATA_SIZE_INTL + 1) * BOX_SLOTS_INTL) + 2; // 0x462

pub const STRING_LENGTH_INTL: usize = 11;

type BoxIndexIntl = pkm_rs_types::BoundedU8<{ BOX_COUNT_INTL_U8 - 1 }>;
type BoxSlotIntl = pkm_rs_types::BoundedU8<{ BOX_SLOTS_INTL_U8 - 1 }>;
