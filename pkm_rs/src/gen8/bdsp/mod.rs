pub use bdsp_save::{BdspSave, SAVE_SIZE_BYTES_V1_1, SAVE_SIZE_BYTES_V1_3};
pub use luminescent_platinum::pb8_lumi::*;
pub use pb8::*;
use pkm_rs_resources::ribbons::ModernRibbon;

mod bdsp_save;
mod bdsp_save_blocks;
pub mod luminescent_platinum;
mod pb8;
#[cfg(feature = "wasm")]
mod wasm;

const MAX_BOX_COUNT: u8 = 40;
const BOX_ROWS: u8 = 5;
const BOX_COLS: u8 = 6;
pub const BOX_SLOTS: u8 = BOX_ROWS * BOX_COLS;
const BOX_NAME_LENGTH: usize = 34;
pub const MAX_RIBBON_BDSP: usize = ModernRibbon::TwinklingStar as usize;

type BoxIndex = pkm_rs_types::BoundedU8<{ MAX_BOX_COUNT - 1 }>;
type BoxSlot = pkm_rs_types::BoundedU8<{ BOX_SLOTS - 1 }>;

#[cfg(test)]
mod tests {
    use super::{BOX_SLOTS, BoxIndex, BoxSlot, MAX_BOX_COUNT};
    use crate::result::{Error, Result};

    #[test]
    fn all_boxes_valid() -> Result<()> {
        for index in 0..MAX_BOX_COUNT {
            BoxIndex::check_bound(index).or(Err(Error::BoxIndex(index)))?;
        }

        for slot in 0..BOX_SLOTS {
            BoxSlot::check_bound(slot).or(Err(Error::BoxSlot(slot)))?;
        }

        Ok(())
    }
}
