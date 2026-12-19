use pkm_rs_resources::items::items_polished_crystal::ALL_ITEMS_POLISHED_CRYSTAL;
use pkm_rs_resources::items::types_extra::ItemPolishedCrystal;
use crate::rom_hacks::polished_crystal::items::polished_item_index::PolishedItemIndex;

pub struct NationalItemIndex(Option<u16>);

impl NationalItemIndex {
  pub(crate) fn get(&self) -> Option<u16> {
    self.0
  }
}

pub fn convert_national_to_polished_item_index(national_item_index: Option<NationalItemIndex>) -> PolishedItemIndex {

  if (national_item_index.is_none()) {
    return PolishedItemIndex::no_item()
  }

  let nat_item_index_raw = national_item_index.unwrap().0.unwrap();
  let modern_index = ItemPolishedCrystal::from_modern_index(nat_item_index_raw);
  if (modern_index.is_none()) {
    return PolishedItemIndex::no_item()
  }

  PolishedItemIndex::from(modern_index.unwrap().index())
}

impl From<u16> for NationalItemIndex {
  fn from(value: u16) -> Self {
    Self(Some(value))
  }
}