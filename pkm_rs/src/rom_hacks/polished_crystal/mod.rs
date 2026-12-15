pub mod pk2_polished_crystal;


pub mod pk2_save;
pub mod pk2_polished_crystal_buffer;
pub mod trainer_data;

pub mod pkm_data;
pub mod utils;
pub mod location;
pub mod polished_pkm_species_and_form;
pub mod polished_form_index;
pub mod polished_held_item_index;

pub use pk2_polished_crystal::*;
use pkm_rs_resources;
use pkm_rs_resources::ribbons::ModernRibbon;


pub(crate) const BOX_SIZE: usize = 49;
pub(crate) const PARTY_SIZE: usize = 260;

pub const BOX_COUNT: u8 = 20;
pub const BOX_ROWS: u8 = 5;
pub const BOX_COLS: u8 = 4;
pub const BOX_SLOTS: u8 = BOX_ROWS * BOX_COLS;

const MAX_RIBBON_ALOLA: usize = ModernRibbon::BattleTreeMaster as usize;

const NEUROFORCE: u16 = 233;


// impl TryFrom<SpeciesForm> for PolishedPkmSpeciesAndForm {
//   type Error = Error;
//   //
//   // fn try_from(value: SpeciesForm) -> Result<Self, Self::Error> {
//   //   Self::try_new(value).ok_or(Error::form_index(value.get_ndex().into(), value.get_form_index()))
//   // }
// }

type BoxIndex = pkm_rs_types::BoundedU8<{ BOX_COUNT - 1 }>;
type BoxSlot = pkm_rs_types::BoundedU8<{ BOX_SLOTS - 1 }>;

#[cfg(test)]
mod tests {
  use super::*;
  use crate::result::{Error, Result};

  #[test]
  fn all_boxes_valid() -> Result<()> {
    for index in 0..BOX_COUNT {
      BoxIndex::check_bound(index).or(Err(Error::BoxIndex(index)))?;
    }

    for slot in 0..BOX_SLOTS {
      BoxSlot::check_bound(slot).or(Err(Error::BoxSlot(slot)))?;
    }

    Ok(())
  }

}
