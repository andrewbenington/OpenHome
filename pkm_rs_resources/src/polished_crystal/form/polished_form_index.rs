use serde::Serialize;
use crate::polished_crystal::polished_abilities::PolishedAbility;
use crate::polished_crystal::polished_pkm_form_to_abilities_mapping::POLISHED_PKM_FORM_TO_ABILITIES_MAPPING;

#[derive(Default, Debug, Copy, Clone, Serialize, Eq, PartialEq)]
pub struct PolishedFormIndex(pub u8);



#[derive(Default, Debug, Copy, Clone, Serialize)]
pub struct NationalFormIndex(pub u16);


impl From<u8> for PolishedFormIndex {
  fn from(value: u8) -> Self {
    Self::new(value)
  }
}

impl PolishedFormIndex {
  fn new(value : u8) -> Self {
    Self { 0: value }
  }

}

impl From<u16> for NationalFormIndex {
  fn from(value: u16) -> Self {
    Self::new(value)
  }
}

impl NationalFormIndex {
  fn new(value : u16) -> Self {
    Self { 0: value }
  }

}