use std::hash::{DefaultHasher, Hasher};

use crate::gen1::PK1_SIZE_BOX_INTL;
use crate::gen1::gen1_pokemon_index::SpeciesGen1;
use crate::gen1::gen1_zerocopy::{BigEndianU24, MovePpData, MoveSlotZcpy, TypeGen1};
use crate::gen1::pk1_buffer::{PK1_FILE_SIZE, Pk1IntlBoxBuffer};
use crate::result::{Error, Result, StdResult};
use crate::strings::Gen1StringIntl;
use crate::traits::IsShiny;
use crate::{gen1::pk1_buffer::Pk1IntlFile, traits::HasSpeciesAndForm};

use pkm_rs_resources::species::{BaseForm, FormMetadata, GetSpeciesMetadata, SpeciesForm};
use pkm_rs_resources::stats::calculate_stats_gen1;
use pkm_rs_resources::{items::ItemGen1, moves::MoveSlots, species::SpeciesMetadata};
#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
use pkm_rs_types::{Dvs, Language, NationalDex, OriginGame, PkmType, StatsPreSplit};

use serde::Serialize;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;
use zerocopy::{FromBytes, transmute_ref};

#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = Pk1IntlWasm))]
#[cfg_attr(feature = "randomize", derive(Randomize))]
pub struct Pk1Intl {
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub national_dex: NationalDex,
    pub current_hp: u16,
    pub level_stored: u8,
    pub status_condition: u8,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub type1: PkmType,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub type2: PkmType,
    pub held_item_index: Option<ItemGen1>,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub moves: MoveSlots,
    pub trainer_id: u16,
    pub exp: u32,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub evs: StatsPreSplit,
    pub dvs: Dvs,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub nickname: Gen1StringIntl,

    // data stored separately
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub trainer_name: Gen1StringIntl,

    // data from save file
    pub language: Language,
    pub origin_game: OriginGame,
    pub pikachu_friendship: u8,
}

impl Pk1Intl {
    pub fn calculate_stats(&self) -> StatsPreSplit {
        calculate_stats_gen1(
            self.national_dex,
            self.dvs,
            &self.evs,
            self.calculate_level() as u16,
        )
        .expect("national dex in Pk1Intl should always have metadata")
    }

    pub fn from_file_bytes(buf: &[u8]) -> Result<Self> {
        let pk1_file_data = Pk1IntlFile::ref_from_bytes(buf)
            .or(Err(Error::buffer_size(PK1_FILE_SIZE, buf.len())))?;

        pk1_file_data.try_into()
    }

    pub fn to_box_bytes(&self) -> Result<Box<[u8; PK1_SIZE_BOX_INTL]>> {
        let box_data = Pk1IntlBoxBuffer::try_from(self)?;
        let bytes_ref: &[u8; PK1_SIZE_BOX_INTL] = transmute_ref!(&box_data);

        Ok(Box::new(*bytes_ref))
    }

    pub fn species_form(&self) -> SpeciesForm {
        SpeciesForm::base_form(self.national_dex)
    }

    pub fn seed_u32(&self) -> u32 {
        let mut hasher = DefaultHasher::new();
        hasher.write_u16(self.trainer_id);
        hasher.write_u16(self.dvs.into_stored_u16());
        hasher.write_u16(self.national_dex as u16);
        hasher.write(self.trainer_name.bytes());
        hasher.write(self.nickname.bytes());

        hasher.finish() as u32
    }
}

impl HasSpeciesAndForm for Pk1Intl {
    fn get_species_metadata(&self) -> &'static SpeciesMetadata {
        self.national_dex.get_species_metadata()
    }

    fn get_form_metadata(&self) -> &'static FormMetadata {
        self.national_dex.base_form().get_form_metadata()
    }

    fn calculate_level(&self) -> u8 {
        self.get_species_metadata()
            .experience_growth
            .calculate_level(self.exp)
    }
}

impl IsShiny for Pk1Intl {
    fn is_shiny(&self) -> bool {
        self.dvs.shiny()
    }

    fn is_square_shiny(&self) -> bool {
        false
    }
}

impl TryFrom<&Pk1IntlFile> for Pk1Intl {
    type Error = crate::result::Error;

    fn try_from(value: &Pk1IntlFile) -> StdResult<Self, Self::Error> {
        Ok(Self {
            national_dex: value.box_data.species_index.into_ndex()?,
            current_hp: value.box_data.current_hp.get(),
            level_stored: value.box_data.level_stored,
            status_condition: value.box_data.status_condition,
            type1: PkmType::from_byte_gen12(value.box_data.type1.0).unwrap_or_default(),
            type2: PkmType::from_byte_gen12(value.box_data.type2.0).unwrap_or_default(),
            held_item_index: value.box_data.held_item.map(ItemGen1::from_nonzero),
            moves: value.box_data.move_slots(),
            trainer_id: value.box_data.trainer_id.get(),
            exp: value.box_data.exp(),
            evs: value.box_data.evs(),
            dvs: value.box_data.dvs(),
            nickname: value.nickname,
            trainer_name: value.trainer_name,
            language: Language::English,
            origin_game: OriginGame::Red, // this is stored in the save file, so a plain pk1 file doesnt have it. this trait should maybe be removed in favor of a function that forces the caller to provide this
            pikachu_friendship: 0,
        })
    }
}

impl TryFrom<&Pk1Intl> for Pk1IntlBoxBuffer {
    type Error = crate::result::Error;

    fn try_from(value: &Pk1Intl) -> StdResult<Self, Self::Error> {
        Ok(Self {
            species_index: SpeciesGen1::from_ndex(value.national_dex)?,
            current_hp: value.current_hp.into(),
            level_stored: value.level_stored,
            status_condition: value.status_condition,
            type1: TypeGen1::from_modern(value.type1)?,
            type2: TypeGen1::from_modern(value.type2)?,
            held_item: value.held_item_index.map(|item| item.idx_nonzero()),
            moves: MoveSlotZcpy::from_move_slots(value.moves)?,
            trainer_id: value.trainer_id.into(),
            exp: BigEndianU24::from_u32_truncated(value.exp),
            evs: value.evs.into(),
            dv_16: value.dvs.into_stored_u16().into(),
            move_pp_data: MovePpData::from_move_slots(value.moves),
        })
    }
}

impl TryFrom<&Pk1Intl> for Pk1IntlFile {
    type Error = crate::result::Error;

    fn try_from(value: &Pk1Intl) -> StdResult<Self, Self::Error> {
        let box_data = Pk1IntlBoxBuffer::try_from(value)?;
        Ok(Self::assemble(box_data, value.trainer_name, value.nickname))
    }
}

#[cfg(test)]
impl crate::tests::PkhexJson for Pk1Intl {
    fn to_pkhex_json_value(&self) -> std::result::Result<serde_json::Value, serde_json::Error> {
        let mut value = serde_json::to_value(self)?;
        value["nickname_trash"] = serde_json::json!(
            self.nickname
                .bytes()
                .iter()
                .map(|b| format!("{:02X}", b))
                .collect::<String>()
        );

        value["level"] = serde_json::json!(self.calculate_level());

        Ok(value)
    }
}
