use crate::gen8::bdsp::Pb8;
use crate::result::Result;
use crate::traits::{HasSpeciesAndForm, PkmBytes};
use crate::traits::{IsShiny, ModernEvs};

use pkm_rs_resources::species::{FormMetadata, SpeciesMetadata};
use pkm_rs_types::Stats8;
use serde::Serialize;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "Pb8LumiWasm"))]
#[derive(Debug, Default, Serialize, Clone, Copy)]
pub struct Pb8Lumi(pub(super) Pb8);

impl Pb8Lumi {
    pub const fn into_pb8(self) -> Pb8 {
        self.0
    }

    pub const fn from_pb8(v: Pb8) -> Self {
        Self(v)
    }
}

impl IsShiny for Pb8Lumi {
    fn is_shiny(&self) -> bool {
        self.0.is_shiny()
    }

    fn is_square_shiny(&self) -> bool {
        self.0.is_square_shiny()
    }
}

impl PkmBytes for Pb8Lumi {
    const BOX_SIZE: usize = Pb8::BOX_SIZE;
    const PARTY_SIZE: usize = Pb8::BOX_SIZE;

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Ok(Self(Pb8::try_from_bytes_lumi(bytes)?))
    }

    fn write_box_bytes(&self, bytes: &mut [u8]) {
        self.0.write_box_bytes(bytes);
    }

    fn write_party_bytes(&self, bytes: &mut [u8]) {
        self.write_box_bytes(bytes);
    }

    fn to_box_bytes(&self) -> Box<[u8]> {
        self.0.to_box_bytes()
    }

    fn to_party_bytes(&self) -> Box<[u8]> {
        self.0.to_party_bytes()
    }
}

impl HasSpeciesAndForm for Pb8Lumi {
    fn get_species_metadata(&self) -> &'static SpeciesMetadata {
        self.0.species_and_form.get_species_metadata()
    }

    fn get_form_metadata(&self) -> &'static FormMetadata {
        self.0.species_and_form.get_form_metadata()
    }

    fn calculate_level(&self) -> u8 {
        self.get_species_metadata()
            .experience_growth
            .calculate_level(self.0.exp)
    }
}

impl ModernEvs for Pb8Lumi {
    fn get_evs(&self) -> Stats8 {
        self.0.evs
    }
}
