use std::collections::HashMap;
use std::sync::LazyLock;
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_pkm_species::PolishedPkmSpecies;
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_pkm_species::PolishedPkmSpecies::{*};
use crate::rom_hacks::polished_crystal::utils::LazyMap;

pub static GLOBAL_TO_POLISHED_FORM_INDEX_MAPPING:
LazyMap<PolishedPkmSpecies, HashMap<u16, u8>> = LazyLock::new(|| HashMap::from(
  [
    (FarfetchD, HashMap::from([ (1, 3), (0, 1)])),
    (Slowpoke, HashMap::from([ (1, 3), (0, 1)])),
    (Slowking, HashMap::from([ (1, 3), (0, 1)])),
    (Slowbro, HashMap::from([ (1, 3), (0, 1)])),
    (Rapidash, HashMap::from([ (1, 3), (0, 1)])),
    (Ponyta, HashMap::from([ (1, 3), (0, 1)])),
    (Articuno, HashMap::from([ (1, 3), (0, 1)])),
    (Moltres, HashMap::from([ (1, 3), (0, 1)])),
    (Zapdos, HashMap::from([ (1, 3), (0, 1)])),
    (Weezing, HashMap::from([ (1, 3), (0, 1)])),
    (MrMime, HashMap::from([ (1, 3), (0, 1)])),
    (Corsola, HashMap::from([ (1, 3), (0, 1)])),
    (Voltorb, HashMap::from([ (0, 1)])),
    (Magikarp, HashMap::from([ (0, 1)]))
  ]

));