use crate::rom_hacks::polished_crystal::items::national_item_index::NationalItemIndex;
use pkm_rs_resources::items::items_polished_crystal::ALL_ITEMS_POLISHED_CRYSTAL;

#[derive(PartialEq, Eq)]
pub struct PolishedItemIndex(u16);

impl PolishedItemIndex {
  pub(crate) fn get(&self) -> u16 {
    self.0
  }
}

impl PolishedItemIndex {
  pub(crate) fn no_item() -> PolishedItemIndex {
    return PolishedItemIndex(0)
  }
}

pub fn convert_polished_to_national_item_index(polished_item_index: PolishedItemIndex) -> Option<NationalItemIndex> {

  if (polished_item_index == PolishedItemIndex::no_item()) {
    return None
  }

  let item_index_as_u16 = ALL_ITEMS_POLISHED_CRYSTAL[polished_item_index.0 as usize].modern_id.unwrap() as u16;
  Some(NationalItemIndex::from(item_index_as_u16))
}

impl From<u16> for PolishedItemIndex {
  fn from(value: u16) -> Self {
    Self(value)
  }
}

impl From<PolishedItemIndex> for u16 {
  fn from(value: PolishedItemIndex) -> Self {
    value.0
  }
}