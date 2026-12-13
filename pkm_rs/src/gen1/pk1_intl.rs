use std::hash::{DefaultHasher, Hasher};

use crate::gen1::PK1_BOXDATA_SIZE_INTL;
use crate::gen1::gen1_pokemon_index::{OptionalSpeciesGen1, SpeciesGen1};
use crate::gen1::gen1_save::Gen1SaveIntl;
use crate::gen1::gen1_zerocopy::{BigEndianU24, MovePpData, MoveSlotZcpy, TypeGen1};
use crate::gen1::pk1_buffer::{PK1_FILE_SIZE, Pk1IntlBoxBuffer};
use crate::gen1::pk1_list::Pk1IntlFile;
use crate::ohpkm::OhpkmV2;
use crate::result::{Error, PokemonIndexType, Result, StdResult};
use crate::strings::Gen1StringIntl;
use crate::traits::HasSpeciesAndForm;
use crate::traits::{IsShiny, PkmBytes};

use pkm_rs_resources::items::Item;
use pkm_rs_resources::lookup;
use pkm_rs_resources::species::{BaseForm, FormMetadata, GetSpeciesMetadata, SpeciesForm};
use pkm_rs_resources::stats::calculate_stats_gen1;
use pkm_rs_resources::{items::ItemGen1, moves::MoveSlots, species::SpeciesMetadata};
#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
use pkm_rs_types::{Dvs, Gender, Language, NationalDex, OriginGame, PkmType, StatsPreSplit};

use serde::Serialize;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;
use zerocopy::{FromBytes, IntoBytes, transmute_ref};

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

    pub fn try_from_file_and_save<T: Pk1SaveFileData>(
        mon: &Pk1IntlFile,
        save: Option<&T>,
    ) -> Option<Self> {
        Some(Self {
            national_dex: mon.box_data().species_index.get()?.into_ndex(),
            current_hp: mon.box_data().current_hp.get(),
            level_stored: mon.box_data().level_stored,
            status_condition: mon.box_data().status_condition,
            type1: PkmType::from_byte_gen12(mon.box_data().type1.0).unwrap_or_default(),
            type2: PkmType::from_byte_gen12(mon.box_data().type2.0).unwrap_or_default(),
            held_item_index: mon.box_data().held_item.map(ItemGen1::from_nonzero),
            moves: mon.box_data().move_slots(),
            trainer_id: mon.box_data().trainer_id.get(),
            exp: mon.box_data().exp(),
            evs: mon.box_data().evs(),
            dvs: mon.box_data().dvs(),
            nickname: mon.nickname(),
            trainer_name: mon.trainer_name(),
            language: save.map(Pk1SaveFileData::language).unwrap_or_default(),
            origin_game: save
                .and_then(Pk1SaveFileData::game)
                .unwrap_or(OriginGame::Red),
            pikachu_friendship: match save {
                Some(save) if save.is_trainers_starter_pikachu(mon) => save.pikachu_friendship(),
                _ => 0,
            },
        })
    }

    pub fn from_file_bytes_and_save(
        buf: &[u8],
        save: Option<&impl Pk1SaveFileData>,
    ) -> Result<Self> {
        let pk1_file_data = Pk1IntlFile::ref_from_bytes(buf)
            .or(Err(Error::buffer_size(PK1_FILE_SIZE, buf.len())))?;

        Self::try_from_file_and_save(pk1_file_data, save)
            .ok_or(Error::other("Pk1 file has invalid species index"))
    }

    pub fn to_box_bytes(&self) -> Result<Box<[u8; PK1_BOXDATA_SIZE_INTL]>> {
        let box_data = Pk1IntlBoxBuffer::try_from(self)?;
        let bytes_ref: &[u8; PK1_BOXDATA_SIZE_INTL] = transmute_ref!(&box_data);

        Ok(Box::new(*bytes_ref))
    }

    pub fn write_to_file_bytes(&self, bytes: &mut [u8]) -> Result<()> {
        let box_data = Pk1IntlBoxBuffer::try_from(self)?;
        if let Some(pk1_file) =
            Pk1IntlFile::from_box_data(box_data, self.trainer_name, self.nickname)
        {
            pk1_file.write_to(bytes).map_err(|_| {
                Error::buffer_size_with_source(
                    "Pk1Intl::write_to_file_bytes",
                    PK1_FILE_SIZE,
                    bytes.len(),
                )
            })?;
        }

        Ok(())
    }

    pub fn to_file_bytes(&self) -> Result<Box<[u8; PK1_FILE_SIZE]>> {
        let box_data = Pk1IntlBoxBuffer::try_from(self)?;
        let Some(pk1_file) = Pk1IntlFile::from_box_data(box_data, self.trainer_name, self.nickname)
        else {
            return Ok(Box::new([0u8; PK1_FILE_SIZE]));
        };
        let bytes_ref: &[u8; PK1_FILE_SIZE] = transmute_ref!(&pk1_file);

        Ok(Box::new(*bytes_ref))
    }

    pub const fn species_form(&self) -> SpeciesForm {
        SpeciesForm::base_form(self.national_dex)
    }

    pub fn gen2_gender_from_dvs(&self) -> Gender {
        self.get_form_metadata()
            .gender_from_atk_dv(self.dvs.get_atk() as u8)
    }

    pub fn modern_held_item(&self) -> Option<Item> {
        self.held_item_index.and_then(|item_g1| item_g1.to_modern())
    }

    pub fn is_nicknamed(&self) -> bool {
        let species_name = lookup::species_name(self.national_dex, self.language);

        let stored_nickname = self.nickname.to_string_lossy();
        !species_name.eq_ignore_ascii_case(&stored_nickname)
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

pub trait Pk1SaveFileData {
    fn game(&self) -> Option<OriginGame>;
    fn language(&self) -> Language;
    fn pikachu_friendship(&self) -> u8;
    fn is_trainers_starter_pikachu(&self, mon: &Pk1IntlFile) -> bool;
}

impl Pk1SaveFileData for Gen1SaveIntl {
    fn game(&self) -> Option<OriginGame> {
        self.game()
    }

    fn language(&self) -> Language {
        self.language()
    }

    fn pikachu_friendship(&self) -> u8 {
        self.pikachu_friendship()
    }

    fn is_trainers_starter_pikachu(&self, mon: &Pk1IntlFile) -> bool {
        self.is_trainers_starter_pikachu(mon)
    }
}

impl Pk1SaveFileData for OhpkmV2 {
    fn game(&self) -> Option<OriginGame> {
        Some(self.game_of_origin())
    }

    fn language(&self) -> Language {
        self.language()
    }

    fn pikachu_friendship(&self) -> u8 {
        match (self.species_and_form().get_ndex(), self.game_of_origin()) {
            (NationalDex::Pikachu | NationalDex::Raichu, OriginGame::Yellow) => {
                self.trainer_friendship()
            }
            _ => 0,
        }
    }

    fn is_trainers_starter_pikachu(&self, mon: &Pk1IntlFile) -> bool {
        let national_dex = self.species_and_form().get_ndex();
        matches!(national_dex, NationalDex::Pikachu | NationalDex::Raichu)
            && self.game_of_origin() == OriginGame::Yellow
            && self.trainer_id() == mon.box_data().trainer_id.get()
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

impl PkmBytes for Pk1Intl {
    const BOX_SIZE: usize = PK1_BOXDATA_SIZE_INTL;
    const PARTY_SIZE: usize = PK1_BOXDATA_SIZE_INTL;

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Self::from_file_bytes_and_save(bytes, None::<&Gen1SaveIntl>)
    }

    fn write_box_bytes(&self, bytes: &mut [u8]) {
        if bytes.len() != PK1_FILE_SIZE {
            return;
        }

        self.write_to_file_bytes(bytes)
            .expect("bytes has length PK1_FILE_BYTES")
    }

    fn write_party_bytes(&self, bytes: &mut [u8]) {
        self.write_box_bytes(bytes);
    }

    fn to_box_bytes(&self) -> Box<[u8]> {
        let mut bytes = Box::new([0u8; Self::BOX_SIZE]);
        self.write_box_bytes(bytes.as_mut_slice());

        bytes
    }

    fn to_party_bytes(&self) -> Box<[u8]> {
        let mut bytes = Box::new([0u8; Self::PARTY_SIZE]);
        self.write_party_bytes(bytes.as_mut_slice());

        bytes
    }
}

impl TryFrom<&Pk1Intl> for Pk1IntlBoxBuffer {
    type Error = crate::result::Error;

    fn try_from(value: &Pk1Intl) -> StdResult<Self, Self::Error> {
        Ok(Self {
            species_index: OptionalSpeciesGen1::new(SpeciesGen1::from_ndex(value.national_dex)?),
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
        Self::from_box_data(box_data, value.trainer_name, value.nickname).ok_or(
            Error::NationalDex {
                value: box_data
                    .species_index
                    .get()
                    .map_or(0u16, |idx| idx.to_u8() as u16),
                converting_from: PokemonIndexType::Gen1,
            },
        )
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
