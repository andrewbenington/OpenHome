use crate::pkhex_text;

use pkm_rs_types::{Language, NationalDex};

#[cfg(feature = "wasm")]
use pkm_rs_types::OriginGame;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;
use crate::pkhex_text::location_name;

pub fn species_name(national_dex: NationalDex, language: Language) -> &'static str {
    pkhex_text::species_name(language, national_dex)
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct Lookup;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl Lookup {
    #[wasm_bindgen(js_name = speciesName)]
    pub fn species_name(national_dex: u16, language: Language) -> String {
        let Ok(national_dex) = NationalDex::new(national_dex) else {
            return format!("UNKNOWN SPECIES ({national_dex})");
        };
        pkhex_text::species_name(language, national_dex).to_owned()
    }

    #[wasm_bindgen(js_name = locationName)]
    pub fn location_name(game: OriginGame, language: Language, index: usize) -> Option<String> {

        pkhex_text::location_name(game, language, index).map(str::to_owned)
    }
}
