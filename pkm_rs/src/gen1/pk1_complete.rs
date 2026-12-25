use std::hash::{DefaultHasher, Hasher};

use crate::gen1::gen1_pokemon_index::Gen1BoxSlotSpecies;
use crate::gen1::gen1_save_intl::Gen1SaveIntl;
use crate::gen1::gen1_string::{Gen1StringIntl, Gen1StringJp};
use crate::gen1::gen1_zerocopy::{BigEndianU24, MovePpData, MoveSlotZcpy, TypeGen1};
use crate::gen1::pk1_buffer::Pk1BoxRaw;
use crate::gen1::pk1_stored::{Pk1File, SingleStoredPkmIntl, SingleStoredPkmJp};
use crate::gen1::{PK1_BOXDATA_SIZE, PK1_FILE_SIZE_INTL, PK1_FILE_SIZE_JP};
use crate::ohpkm::OhpkmV2;
use crate::result::{Error, Result, StdResult};
use crate::traits::HasSpeciesAndForm;
use crate::traits::IsShiny;

use pkm_rs_resources::items::Item;
use pkm_rs_resources::lookup;
use pkm_rs_resources::species::{BaseForm, FormMetadata, GetSpeciesMetadata, SpeciesForm};
use pkm_rs_resources::stats::calculate_stats_gen1;
use pkm_rs_resources::{items::ItemGen1, moves::MoveSlots, species::SpeciesMetadata};
use pkm_rs_types::{Dvs, Gender, Language, NationalDex, OriginGame, PkmType, StatsPreSplit};
use serde::Serialize;
use zerocopy::{IntoBytes, transmute, transmute_ref};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

// pub type Pk1RegionFreeString = Gen1StringIntl; // japanese strings are 6 bytes long, so they will fit in an international string

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = Pk1CompleteWasm))]
#[cfg_attr(feature = "randomize", derive(Randomize))]
/// Structure holding either Japanese or international PK1 data, including data derived from the save file
pub struct Pk1Complete {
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
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub dvs: Dvs,

    // data from save file
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub regional_data: Pk1RegionalData,
    pub origin_game: OriginGame,
    pub pikachu_friendship: u8,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
pub enum Pk1RegionalData {
    Japan {
        nickname: Gen1StringJp,
        trainer_name: Gen1StringJp,
    },
    Intl {
        nickname: Gen1StringIntl,
        trainer_name: Gen1StringIntl,
        language: Language,
    },
}

impl Pk1RegionalData {
    const fn nickname_bytes(&self) -> &[u8] {
        match self {
            Pk1RegionalData::Japan { nickname, .. } => nickname.bytes(),
            Pk1RegionalData::Intl { nickname, .. } => nickname.bytes(),
        }
    }

    const fn trainer_name_bytes(&self) -> &[u8] {
        match self {
            Pk1RegionalData::Japan { trainer_name, .. } => trainer_name.bytes(),
            Pk1RegionalData::Intl { trainer_name, .. } => trainer_name.bytes(),
        }
    }

    pub fn set_nickname_lossy(&mut self, v: &str) {
        match self {
            Pk1RegionalData::Japan { nickname, .. } => *nickname = Gen1StringJp::from_string(v),
            Pk1RegionalData::Intl { nickname, .. } => *nickname = Gen1StringIntl::from_string(v),
        }
    }

    pub fn set_trainer_name_lossy(&mut self, v: &str) {
        match self {
            Pk1RegionalData::Japan { trainer_name, .. } => {
                *trainer_name = Gen1StringJp::from_string(v)
            }
            Pk1RegionalData::Intl { trainer_name, .. } => {
                *trainer_name = Gen1StringIntl::from_string(v)
            }
        }
    }
}

impl Pk1Complete {
    pub fn calculate_stats(&self) -> StatsPreSplit {
        calculate_stats_gen1(
            self.national_dex,
            self.dvs,
            &self.evs,
            self.calculate_level() as u16,
        )
        .expect("national dex in Pk1Intl should always have metadata")
    }

    fn from_stored_unknown_save(
        box_data: &Pk1BoxRaw,
        regional_data: Pk1RegionalData,
    ) -> Result<Option<Self>> {
        let species_raw = box_data.species_raw;
        let national_dex = match species_raw.parse()? {
            Some(index) => index.into_ndex(),
            None => return Ok(None),
        };

        Ok(Some(Self {
            national_dex,
            current_hp: box_data.current_hp.get(),
            level_stored: box_data.level_stored,
            status_condition: box_data.status_condition,
            type1: PkmType::from_byte_gen12(box_data.type1.0).unwrap_or_default(),
            type2: PkmType::from_byte_gen12(box_data.type2.0).unwrap_or_default(),
            held_item_index: box_data.held_item.map(ItemGen1::from_nonzero),
            moves: box_data.move_slots(),
            trainer_id: box_data.trainer_id.get(),
            exp: box_data.exp(),
            evs: box_data.evs(),
            dvs: box_data.dvs(),
            regional_data,
            origin_game: OriginGame::Red,
            pikachu_friendship: 0,
        }))
    }

    pub fn from_stored_unknown_save_intl(mon: &SingleStoredPkmIntl) -> Result<Option<Self>> {
        let regional_data = Pk1RegionalData::Intl {
            nickname: Gen1StringIntl::from_raw(mon.nickname()),
            trainer_name: Gen1StringIntl::from_raw(mon.trainer_name()),
            language: Default::default(),
        };

        Self::from_stored_unknown_save(&mon.box_data(), regional_data)
    }

    pub fn from_stored_unknown_save_jp(mon: &SingleStoredPkmJp) -> Result<Option<Self>> {
        let regional_data = Pk1RegionalData::Japan {
            nickname: Gen1StringJp::from_raw(mon.nickname()),
            trainer_name: Gen1StringJp::from_raw(mon.trainer_name()),
        };

        Self::from_stored_unknown_save(&mon.box_data(), regional_data)
    }

    pub fn from_stored_unknown_save_intl_nonempty(mon: &SingleStoredPkmIntl) -> Result<Self> {
        Self::from_stored_unknown_save_intl(mon)
            .and_then(|slot| slot.ok_or(Error::other("Attempting to parse empty slot as Pk1Intl")))
    }

    pub fn from_stored_intl(
        mon: &SingleStoredPkmIntl,
        save: &impl Gen1SaveContext,
    ) -> Result<Option<Self>> {
        match Self::from_stored_unknown_save_intl(mon) {
            Ok(Some(mut pk1)) => {
                pk1.regional_data = Pk1RegionalData::Intl {
                    nickname: Gen1StringIntl::from_raw(mon.nickname()),
                    trainer_name: Gen1StringIntl::from_raw(mon.trainer_name()),
                    language: save.language(),
                };
                pk1.origin_game = save.game().unwrap_or(OriginGame::Red);
                pk1.pikachu_friendship = save.pikachu_friendship();

                Ok(Some(pk1))
            }
            other => other,
        }
    }

    pub fn from_stored_jp(
        mon: &SingleStoredPkmJp,
        save: &impl Gen1SaveContext,
    ) -> Result<Option<Self>> {
        match Self::from_stored_unknown_save_jp(mon) {
            Ok(Some(mut pk1)) => {
                pk1.regional_data = Pk1RegionalData::Japan {
                    nickname: Gen1StringJp::from_raw(mon.nickname()),
                    trainer_name: Gen1StringJp::from_raw(mon.trainer_name()),
                };
                pk1.origin_game = save.game().unwrap_or(OriginGame::Red);
                pk1.pikachu_friendship = save.pikachu_friendship();

                Ok(Some(pk1))
            }
            other => other,
        }
    }

    pub fn from_stored_intl_nonempty(
        mon: &SingleStoredPkmIntl,
        save: &impl Gen1SaveContext,
    ) -> Result<Self> {
        Self::from_stored_intl(mon, save)
            .and_then(|slot| slot.ok_or(Error::other("Attempting to parse empty slot as Pk1Intl")))
    }

    pub fn from_stored_bytes_unknown_save(buf: &[u8]) -> Result<Option<Self>> {
        match buf.len() {
            PK1_FILE_SIZE_JP => {
                Self::from_stored_unknown_save_jp(&Pk1File::ref_from_bytes(buf)?.drop_party_data())
            }
            PK1_FILE_SIZE_INTL => Self::from_stored_unknown_save_intl(
                &Pk1File::ref_from_bytes(buf)?.drop_party_data(),
            ),
            invalid_length => Err(Error::buffer_size_with_source(
                "Pk1Complete::from_stored_bytes_unknown_save",
                PK1_FILE_SIZE_INTL,
                invalid_length,
            )),
        }
    }

    pub fn from_stored_bytes_unknown_save_nonempty(buf: &[u8]) -> Result<Self> {
        Self::from_stored_bytes_unknown_save(buf)
            .and_then(|slot| slot.ok_or(Error::other("Attempting to parse empty slot as Pk1Intl")))
    }

    pub fn from_stored_bytes_and_save(
        buf: &[u8],
        save: &impl Gen1SaveContext,
    ) -> Result<Option<Self>> {
        match save.language() {
            Language::Japanese => {
                Self::from_stored_jp(&Pk1File::ref_from_bytes(buf)?.drop_party_data(), save)
            }
            _ => Self::from_stored_intl(&Pk1File::ref_from_bytes(buf)?.drop_party_data(), save),
        }
    }

    pub fn from_stored_bytes_and_save_nonempty(
        buf: &[u8],
        save: &impl Gen1SaveContext,
    ) -> Result<Self> {
        Self::from_stored_bytes_and_save(buf, save)
            .and_then(|slot| slot.ok_or(Error::other("Attempting to parse empty slot as Pk1Intl")))
    }

    pub fn to_stored_intl(&self) -> Result<SingleStoredPkmIntl> {
        let box_data = Pk1BoxRaw::try_from(self)?;

        let (nickname, trainer_name) = match self.regional_data {
            Pk1RegionalData::Japan {
                nickname,
                trainer_name,
            } => (
                Gen1StringIntl::from_string(nickname),
                Gen1StringIntl::from_string(trainer_name),
            ),
            Pk1RegionalData::Intl {
                nickname,
                trainer_name,
                ..
            } => (nickname, trainer_name),
        };

        Ok(SingleStoredPkmIntl::from_box_data(
            box_data,
            trainer_name.raw(),
            nickname.raw(),
        ))
    }

    pub fn to_stored_jp(&self) -> Result<SingleStoredPkmJp> {
        let box_data = Pk1BoxRaw::try_from(self)?;

        let (nickname, trainer_name) = match self.regional_data {
            Pk1RegionalData::Japan {
                nickname,
                trainer_name,
            } => (nickname, trainer_name),
            Pk1RegionalData::Intl {
                nickname,
                trainer_name,
                ..
            } => (
                Gen1StringJp::from_string(nickname),
                Gen1StringJp::from_string(trainer_name),
            ),
        };

        Ok(SingleStoredPkmJp::from_box_data(
            box_data,
            trainer_name.raw(),
            nickname.raw(),
        ))
    }

    pub fn to_box_bytes(&self) -> Result<Box<[u8; PK1_BOXDATA_SIZE]>> {
        let box_data = Pk1BoxRaw::try_from(self)?;
        let bytes_ref: &[u8; PK1_BOXDATA_SIZE] = transmute_ref!(&box_data);

        Ok(Box::new(*bytes_ref))
    }

    pub fn write_to_file_bytes_intl(&self, bytes: &mut [u8]) -> Result<()> {
        let box_data = Pk1BoxRaw::try_from(self)?;
        let (nickname, trainer_name) = match self.regional_data {
            Pk1RegionalData::Japan {
                nickname,
                trainer_name,
            } => (
                Gen1StringIntl::from_string(nickname),
                Gen1StringIntl::from_string(trainer_name),
            ),
            Pk1RegionalData::Intl {
                nickname,
                trainer_name,
                ..
            } => (nickname, trainer_name),
        };

        Pk1File::from_box_data(box_data, trainer_name.raw(), nickname.raw())
            .write_to(bytes)
            .map_err(|_| {
                Error::buffer_size_with_source(
                    "Pk1Intl::write_to_file_bytes",
                    PK1_FILE_SIZE_INTL,
                    bytes.len(),
                )
            })?;

        Ok(())
    }

    pub fn to_file_bytes(&self) -> Result<Vec<u8>> {
        match self.regional_data {
            Pk1RegionalData::Japan {
                nickname,
                trainer_name,
            } => self
                .to_file_bytes_jp(nickname, trainer_name)
                .map(|arr| arr.to_vec()),
            Pk1RegionalData::Intl {
                nickname,
                trainer_name,
                ..
            } => self
                .to_file_bytes_intl(nickname, trainer_name)
                .map(|arr| arr.to_vec()),
        }
    }

    pub fn to_file_bytes_intl(
        &self,
        nickname: Gen1StringIntl,
        trainer_name: Gen1StringIntl,
    ) -> Result<Box<[u8; PK1_FILE_SIZE_INTL]>> {
        let box_data = Pk1BoxRaw::try_from(self)?;

        let bytes: [u8; PK1_FILE_SIZE_INTL] = transmute!(Pk1File::from_box_data(
            box_data,
            trainer_name.raw(),
            nickname.raw()
        ));

        Ok(Box::new(bytes))
    }

    pub fn to_file_bytes_jp(
        &self,
        nickname: Gen1StringJp,
        trainer_name: Gen1StringJp,
    ) -> Result<Box<[u8; PK1_FILE_SIZE_JP]>> {
        let box_data = Pk1BoxRaw::try_from(self)?;

        let bytes: [u8; PK1_FILE_SIZE_JP] = transmute!(Pk1File::from_box_data(
            box_data,
            trainer_name.raw(),
            nickname.raw()
        ));

        Ok(Box::new(bytes))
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

    pub const fn language(&self) -> Language {
        match self.regional_data {
            Pk1RegionalData::Japan { .. } => Language::Japanese,
            Pk1RegionalData::Intl { language, .. } => language,
        }
    }

    pub fn nickname_lossy(&self) -> String {
        match self.regional_data {
            Pk1RegionalData::Japan { nickname, .. } => nickname.to_string_lossy(),
            Pk1RegionalData::Intl { nickname, .. } => nickname.to_string_lossy(),
        }
    }

    pub fn trainer_name_lossy(&self) -> String {
        match self.regional_data {
            Pk1RegionalData::Japan { trainer_name, .. } => trainer_name.to_string_lossy(),
            Pk1RegionalData::Intl { trainer_name, .. } => trainer_name.to_string_lossy(),
        }
    }

    pub fn is_nicknamed(&self) -> bool {
        let species_name = lookup::species_name(self.national_dex, self.language());

        !species_name.eq_ignore_ascii_case(&self.nickname_lossy())
    }

    pub fn seed_u32(&self) -> u32 {
        let mut hasher = DefaultHasher::new();
        hasher.write_u16(self.trainer_id);
        hasher.write_u16(self.dvs.into_stored_u16());
        hasher.write_u16(self.national_dex as u16);
        hasher.write(self.regional_data.trainer_name_bytes());
        hasher.write(self.regional_data.nickname_bytes());

        hasher.finish() as u32
    }
}

pub trait Gen1SaveContext {
    fn game(&self) -> Option<OriginGame>;
    fn language(&self) -> Language;
    fn pikachu_friendship(&self) -> u8;
    fn trainer_id(&self) -> u16;
}

impl Gen1SaveContext for Gen1SaveIntl {
    fn game(&self) -> Option<OriginGame> {
        self.game()
    }

    fn language(&self) -> Language {
        self.language()
    }

    fn pikachu_friendship(&self) -> u8 {
        self.pikachu_friendship()
    }

    fn trainer_id(&self) -> u16 {
        self.trainer_id()
    }
}

impl Gen1SaveContext for OhpkmV2 {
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

    fn trainer_id(&self) -> u16 {
        self.trainer_id()
    }
}

impl HasSpeciesAndForm for Pk1Complete {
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

impl IsShiny for Pk1Complete {
    fn is_shiny(&self) -> bool {
        self.dvs.shiny()
    }

    fn is_square_shiny(&self) -> bool {
        false
    }
}

// impl PkmBytes for Pk1Complete {
//     const BOX_SIZE: usize = PK1_BOXDATA_SIZE;
//     const PARTY_SIZE: usize = PK1_BOXDATA_SIZE;

//     fn from_bytes(bytes: &[u8]) -> Result<Self> {
//         Self::from_stored_bytes_unknown_save_nonempty(bytes)
//     }

//     fn write_box_bytes(&self, bytes: &mut [u8]) {
//         if bytes.len() != PK1_FILE_SIZE_INTL {
//             return;
//         }

//         match self.regional_data {
//             Pk1RegionalData::Japan {
//                 nickname,
//                 trainer_name,
//             } => todo!(),
//             Pk1RegionalData::Intl {
//                 nickname,
//                 trainer_name,
//                 language,
//             } => self
//                 .write_to_file_bytes_intl(bytes)
//                 .expect("bytes has length PK1_FILE_BYTES"),
//         }
//     }

//     fn write_party_bytes(&self, bytes: &mut [u8]) {
//         self.write_box_bytes(bytes);
//     }

//     fn to_box_bytes(&self) -> Box<[u8]> {
//         let mut bytes = Box::new([0u8; Self::BOX_SIZE]);
//         self.write_box_bytes(bytes.as_mut_slice());

//         bytes
//     }

//     fn to_party_bytes(&self) -> Box<[u8]> {
//         let mut bytes = Box::new([0u8; Self::PARTY_SIZE]);
//         self.write_party_bytes(bytes.as_mut_slice());

//         bytes
//     }
// }

impl TryFrom<&Pk1Complete> for Pk1BoxRaw {
    type Error = crate::result::Error;

    fn try_from(value: &Pk1Complete) -> StdResult<Self, Self::Error> {
        Ok(Self {
            species_raw: Gen1BoxSlotSpecies::from_ndex(value.national_dex)?,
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

#[cfg(test)]
impl crate::tests::PkhexJson for Pk1Complete {
    fn to_pkhex_json_value(&self) -> std::result::Result<serde_json::Value, serde_json::Error> {
        let mut value = serde_json::to_value(self)?;
        value["nickname_trash"] = serde_json::json!(
            self.regional_data
                .nickname_bytes()
                .iter()
                .map(|b| format!("{:02X}", b))
                .collect::<String>()
        );

        value["level"] = serde_json::json!(self.calculate_level());

        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use pkm_rs_types::{NationalDex, PkmType};

    use crate::gen1::Pk1Complete;
    use crate::ohpkm::{OhpkmConvert, OhpkmV2};
    use crate::tests::TestResult;

    #[test]
    fn gen1_types_used_in_conversion() -> TestResult<()> {
        let mon = OhpkmV2::new(NationalDex::Clefable as u16, 0)?;
        let pk1 = Pk1Complete::from_ohpkm(&mon, Default::default())?;

        assert_eq!(pk1.type1, PkmType::Normal);

        Ok(())
    }
}
