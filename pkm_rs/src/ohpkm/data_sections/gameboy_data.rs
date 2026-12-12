use arrayref::array_ref;
use pkm_rs_types::{Dvs, NationalDex, StatsPreSplit};

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;

use serde::Serialize;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

use crate::ohpkm::data_sections::MainDataV2;
use crate::ohpkm::ohpkm_v2::OhpkmSectionTag;
use crate::result::{Error, Result};
use crate::sectioned_data::DataSection;
use crate::traits::IsShiny;

#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Default, Serialize, Clone, Copy)]
pub struct GameboyData {
    pub dvs: Dvs,
    pub met_time_of_day: u8,
    pub evs_g12: StatsPreSplit,
}

impl GameboyData {
    pub fn from_v1(old: crate::ohpkm::v1::OhpkmV1) -> Option<Self> {
        if !old.game_of_origin.is_gameboy() && old.met_time_of_day == 0 && old.evs_g12.is_empty() {
            None
        } else {
            Some(Self {
                dvs: old.dvs,
                met_time_of_day: old.met_time_of_day,
                evs_g12: old.evs_g12,
            })
        }
    }

    pub fn from_main_data(main_data: &MainDataV2) -> Self {
        let unown_letter = if main_data.species_form.get_ndex() == NationalDex::Unown {
            Some(main_data.species_form.get_form_index())
        } else {
            None
        };

        Self {
            dvs: Dvs::from_ivs(&main_data.ivs, main_data.is_shiny(), unown_letter),
            ..Default::default()
        }
    }
}

impl DataSection for GameboyData {
    type TagType = OhpkmSectionTag;
    const TAG: Self::TagType = OhpkmSectionTag::GameboyData;

    type ErrorType = Error;

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Self::ensure_buffer_size(bytes);

        // try_into() will always succeed thanks to the buffer size check
        Ok(Self {
            dvs: Dvs::from_bytes(array_ref!(bytes, 0, 2)), // stored as StatsPreSplit before the Dvs struct was added, so byte (de)serializerion still uses StatsPreSplit
            met_time_of_day: bytes[2],
            evs_g12: StatsPreSplit::from_bytes_u16_le(bytes[3..13].try_into().unwrap()),
        })
    }

    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = [0u8; 13];

        bytes[0..2].copy_from_slice(&self.dvs.to_bytes()); // stored as StatsPreSplit before the Dvs struct was added, so byte (de)serializerion still uses StatsPreSplit
        bytes[2] = self.met_time_of_day;
        bytes[3..13].copy_from_slice(&self.evs_g12.to_bytes());

        bytes.to_vec()
    }

    fn is_empty(&self) -> bool {
        self.met_time_of_day == 0 && self.evs_g12.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use pkm_rs_types::form::UNOWN_V;

    use super::*;
    use crate::ohpkm::OhpkmV2;
    use crate::tests::TestResult;

    #[test]
    fn unown_retains_form_and_shiny_if_possible() -> TestResult<()> {
        let shiny_unown_v: OhpkmV2 =
            crate::tests::pkm_from_file(&PathBuf::from("ohpkm").join("unown-v-shiny.ohpkm"))?.0;

        assert!(shiny_unown_v.is_shiny());

        let gb_data = GameboyData::from_main_data(shiny_unown_v.get_main_data());

        assert_eq!(gb_data.dvs.unown_letter(), UNOWN_V);
        assert!(gb_data.dvs.shiny());

        Ok(())
    }
}
