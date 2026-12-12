use std::collections::HashMap;
use std::sync::LazyLock;
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_pkm_species::PolishedPkmSpecies;
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_pkm_species::PolishedPkmSpecies::{FarfetchD, Magikarp, Slowpoke, Voltorb};
use crate::rom_hacks::polished_crystal::utils::LazyMap;

pub static GLOBAL_TO_POLISHED_FORM_INDEX_MAPPING:
LazyMap<PolishedPkmSpecies, HashMap<u16, u8>> = LazyLock::new(|| HashMap::from(
  [
    (FarfetchD, HashMap::from([ (1, 2)])),
    (Slowpoke, HashMap::from([ (1, 2)])),
    (Voltorb, HashMap::from([ (0, 1)])),
    (Magikarp, HashMap::from([ (0, 0)]))
  ]

));