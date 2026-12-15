use std::collections::HashMap;
use std::sync::LazyLock;
use crate::rom_hacks::polished_crystal::utils::LazyMap;
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_pkm_species::PolishedPkmSpecies;
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_pkm_species::PolishedPkmSpecies::{FarfetchD, Magikarp, Slowpoke, Voltorb};

/**
* A mapping between the indices of forms as they are stored in Polished Crystal, mapped to how
* those indices are stored in National mode.
*
* todo!(): Introduce code and assets for supporting the different forms of Pokemon in-game
* exclusive to this game.
*/
pub static POLISHED_TO_GLOBAL_FORM_INDEX_MAPPING:
LazyMap<PolishedPkmSpecies, HashMap<u8, u8>> = LazyLock::new(|| HashMap::from(
  [
    (FarfetchD, HashMap::from([ (3, 1), (1, 0)])),
    (Slowpoke, HashMap::from([ (3, 1), (1, 0)])),
    (Voltorb, HashMap::from([ (1, 0)])),

    // We map all aesthetic Magikarp forms (1 - 19) to the global base form (0),
    // for now. For visual changes, we
    // will have to add those down the line.
    (Magikarp, HashMap::from([ (1, 0), (2, 0), (3, 0), (4, 0), (5, 0), (6, 0),
      (7, 0), (8, 0), (9, 0), (10, 0), (11, 0), (12, 0),
      (13, 0), (14, 0), (15, 0), (16, 0), (17, 0), (18, 0), (19, 0)]))
  ]

));

