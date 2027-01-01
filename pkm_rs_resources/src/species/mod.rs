mod metadata;
pub mod metadata_table;
mod types;

pub use metadata::*;
use pkm_rs_types::NationalDex;
pub use types::*;
pub mod mega_evolutions;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = MetadataSummaryLookup))]
pub fn metadata_lookup(national_dex: u16, form_index: u16) -> Option<FormMetadata> {
    match national_dex {
        0 => None,
        1.. => ALL_SPECIES
            .get(national_dex as usize - 1)
            .and_then(|s| s.forms.get(form_index as usize))
            .cloned(),
    }
}

pub const fn get_form_identifier(national_dex: u16, form_index: u16) -> Option<&'static str> {
    let arr_index = national_dex as usize - 1;
    if arr_index < ALL_SPECIES.len()
        && let Some(form) = ALL_SPECIES[arr_index].get_form(form_index as usize)
    {
        Some(form.form_name)
    } else {
        None
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = SpeciesLookup))]
pub fn species_lookup(national_dex: u16) -> Option<SpeciesMetadata> {
    match national_dex {
        0 => None,
        1.. => ALL_SPECIES.get(national_dex as usize - 1).cloned(),
    }
}

pub trait GetSpeciesMetadata {
    fn get_species_metadata(&self) -> &'static SpeciesMetadata;
}

impl GetSpeciesMetadata for pkm_rs_types::NationalDex {
    fn get_species_metadata(&self) -> &'static SpeciesMetadata {
        &ALL_SPECIES[(*self as usize) - 1]
    }
}

pub const fn get_species_metadata(national_dex: u16) -> &'static SpeciesMetadata {
    &ALL_SPECIES[(national_dex - 1) as usize]
}

pub const fn get_ndex_species_metadata(national_dex: NationalDex) -> &'static SpeciesMetadata {
    get_species_metadata(national_dex as u16)
}
