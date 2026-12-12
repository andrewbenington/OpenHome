use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;
use arbitrary_int::u2;
use bimap::BiMap;
use pkm_rs_types::NationalDex;
use crate::result::Error;
use crate::rom_hacks::polished_crystal::{convert_to_polished_species_and_form, BoxIndex, BoxSlot, PK2PolishedCrystal};
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_pkm_form::PolishedPkmForm;
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_to_global_dex_bimapping::POLISHED_TO_GLOBAL_DEX_BIMAPPING;
use crate::rom_hacks::polished_crystal::save::Gen2PolishedCrystalSave;
use crate::tests::save_bytes_from_file;

pub(crate) type LazyMap<M, N> = LazyLock<HashMap<M, N>>;

pub(crate) type LazyBiMap<M, N> = LazyLock<BiMap<M, N>>;

pub fn u2(some_u8: u8) -> u2 {
  arbitrary_int::u2::new(some_u8)
}


