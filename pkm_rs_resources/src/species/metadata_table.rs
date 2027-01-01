pub mod gen1;
pub mod gen2;
pub mod gen3;
pub mod gen4;
pub mod gen5;
pub mod gen6;
pub mod gen7_alola;
pub mod gen7_lgpe;
pub mod gen8_bdsp;
pub mod gen8_bdsplumi;
pub mod gen8_la;
pub mod gen8_swsh;
pub mod gen9_sv;
pub mod gen9_za;

use std::marker::PhantomData;

use pkm_rs_types::TryIntoTs;
#[cfg(feature = "wasm")]
use pkm_rs_types::{JsResult, TsResult};
use pkm_rs_types::{NationalDex, PkmType, Stats8, StatsPreSplit, form, pkl_file::PklFileData};

use tsify::Ts;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "wasm")]
use tsify::Tsify;

use crate::ExpectLog;
use crate::levelup::{LearnsetFileReader, LearnsetReader, LevelupLearnsetReader};
use crate::metadata_source::MetadataSource;
use crate::species::metadata_table::gen8_bdsplumi::METADATA_TABLE_BDSPLUMI;
use crate::species::metadata_table::{
    gen1::{METADATA_TABLE_RB, METADATA_TABLE_YELLOW},
    gen2::{METADATA_TABLE_CRYSTAL, METADATA_TABLE_GS},
    gen3::{METADATA_TABLE_EMERALD, METADATA_TABLE_FRLG, METADATA_TABLE_RS},
    gen4::{METADATA_TABLE_DP, METADATA_TABLE_HGSS, METADATA_TABLE_PT},
    gen5::{METADATA_TABLE_B2W2, METADATA_TABLE_BW},
    gen6::{METADATA_TABLE_ORAS, METADATA_TABLE_XY},
    gen7_alola::{METADATA_TABLE_SM, METADATA_TABLE_USUM},
    gen7_lgpe::METADATA_TABLE_LGPE,
    gen8_bdsp::METADATA_TABLE_BDSP,
    gen8_la::METADATA_TABLE_LA,
    gen8_swsh::METADATA_TABLE_SWSH,
    gen9_sv::METADATA_TABLE_SV,
    gen9_za::METADATA_TABLE_LZA,
};

#[derive(Clone, Copy)]
pub enum FormExistsCheck {
    FormInfo,
    BaseInfo,
}

pub trait PersonalInfo: Sized + std::panic::RefUnwindSafe + std::panic::UnwindSafe {
    const MAX_NATIONAL_DEX: NationalDex;
    const BASE_FORM_PERSONAL_INFO: FormExistsCheck = FormExistsCheck::FormInfo;

    fn from_pkl_bytes(bytes: &'static [u8]) -> Self;

    fn stats(&self) -> BaseStats;

    fn types_fallible(&self) -> (Option<PkmType>, Option<PkmType>);

    // gives the game index for this species' form with index form_index if it is present.
    // base forms are usually in national dex order, so other form game indices
    // need to be found using the base form's personal info entry
    fn game_index_for_form(&self, national_dex: u16, form_index: u16) -> Option<u16>;

    fn source_name(&self) -> &'static str;

    fn form_is_present_in_game(&self, national_dex: u16, form_index: u16) -> bool {
        self.game_index_for_form(national_dex, form_index).is_some()
    }
}

fn format_bad_type_error(
    national_dex: u16,
    form_index: u16,
    source_name: &'static str,
    type_index: u8,
) -> String {
    format!(
        "Invalid type {type_index} for national dex {national_dex} form index {form_index} in personal table {source_name}"
    )
}

#[derive(Debug, Clone)]
struct PersonalTable<INFO: PersonalInfo, const ENTRY_BYTE_LEN: usize>(
    &'static [u8],
    PhantomData<INFO>,
);

impl<INFO: PersonalInfo, const ENTRY_BYTE_LEN: usize> PersonalTable<INFO, ENTRY_BYTE_LEN> {
    pub const fn from_pkl_bytes(bytes: &'static [u8]) -> Self {
        Self(bytes, PhantomData)
    }

    pub fn get_personal_info_by_game_index(&self, game_index: u16) -> Option<INFO> {
        let offset = (game_index as usize) * ENTRY_BYTE_LEN;
        if offset < self.0.len() {
            Some(INFO::from_pkl_bytes(
                &self.0[offset..offset + ENTRY_BYTE_LEN],
            ))
        } else {
            None
        }
    }

    pub fn get_base_form_personal_info(&self, national_dex: u16) -> Option<INFO> {
        self.get_personal_info_by_game_index(national_dex)
    }

    pub fn get_game_index(&self, national_dex: u16, form_index: u16) -> Option<u16> {
        if national_dex > INFO::MAX_NATIONAL_DEX as u16 {
            return None;
        }

        self.get_base_form_personal_info(national_dex)
            .and_then(|info| info.game_index_for_form(national_dex, form_index))
    }

    pub fn get_personal_info(&self, national_dex: u16, form_index: u16) -> Option<INFO> {
        self.get_game_index(national_dex, form_index)
            .and_then(|game_index| self.get_personal_info_by_game_index(game_index))
    }

    fn get_types(&self, national_dex: u16, form_index: u16) -> Option<(PkmType, Option<PkmType>)> {
        let personal_info = self.get_personal_info(national_dex, form_index)?;
        let types_fallible = personal_info.types_fallible();

        let type1 = types_fallible.0.expect_log(format_bad_type_error(
            national_dex,
            form_index,
            personal_info.source_name(),
            1,
        ));

        let type2 = types_fallible.1.expect_log(format_bad_type_error(
            national_dex,
            form_index,
            personal_info.source_name(),
            2,
        ));

        Some(deduplicate_types(type1, type2))
    }

    pub fn get_base_stats(&self, national_dex: u16, form_index: u16) -> Option<BaseStats> {
        self.get_personal_info(national_dex, form_index)
            .as_ref()
            .map(PersonalInfo::stats)
    }
}

#[derive(Debug, Clone)]
pub struct GameMetadata<INFO: PersonalInfo, const ENTRY_BYTE_LEN: usize> {
    personal: PersonalTable<INFO, ENTRY_BYTE_LEN>,
    learnsets: Option<LearnsetFileReader>,
    filename: &'static str,
}

impl<INFO: PersonalInfo, const ENTRY_BYTE_LEN: usize> GameMetadata<INFO, ENTRY_BYTE_LEN> {
    pub const fn from_binary(
        personal_file: &'static [u8],
        levelup_file: Option<PklFileData<'static>>,
        filename: &'static str,
    ) -> Self {
        if let Some(pkl) = levelup_file {
            Self {
                personal: PersonalTable::<INFO, ENTRY_BYTE_LEN>::from_pkl_bytes(personal_file),
                learnsets: Some(LearnsetFileReader::from_pkl(pkl)),
                filename,
            }
        } else {
            Self {
                personal: PersonalTable::<INFO, ENTRY_BYTE_LEN>::from_pkl_bytes(personal_file),
                learnsets: None,
                filename,
            }
        }
    }

    fn get_types(&self, national_dex: u16, form_index: u16) -> Option<(PkmType, Option<PkmType>)> {
        self.personal.get_types(national_dex, form_index)
    }

    fn get_game_index(&self, national_dex: u16, form_index: u16) -> Option<u16> {
        self.personal.get_game_index(national_dex, form_index)
    }

    fn get_levelup_learnset(&self, national_dex: u16, form_index: u16) -> Option<LearnsetReader> {
        self.learnsets?
            .learnset_at_index(self.get_game_index(national_dex, form_index)?)
    }

    fn get_base_stats(&self, national_dex: u16, form_index: u16) -> Option<BaseStats> {
        self.personal.get_base_stats(national_dex, form_index)
    }

    #[cfg(test)]
    pub fn get_personal_info(&self, national_dex: u16, form_index: u16) -> Option<INFO> {
        self.personal.get_personal_info(national_dex, form_index)
    }

    #[cfg(test)]
    pub fn get_personal_info_by_game_index(&self, game_index: u16) -> Option<INFO> {
        self.personal.get_personal_info_by_game_index(game_index)
    }
}

impl<INFO: PersonalInfo, const ENTRY_BYTE_LEN: usize> MetadataTable
    for GameMetadata<INFO, ENTRY_BYTE_LEN>
{
    fn get_name(&self) -> &'static str {
        self.filename
    }

    fn get_types(&self, national_dex: u16, form_index: u16) -> Option<(PkmType, Option<PkmType>)> {
        self.get_types(national_dex, form_index)
    }

    fn get_game_index(&self, national_dex: u16, form_index: u16) -> Option<u16> {
        self.get_game_index(national_dex, form_index)
    }

    fn get_levelup_learnset(&self, national_dex: u16, form_index: u16) -> Option<LearnsetReader> {
        self.get_levelup_learnset(national_dex, form_index)
    }

    fn get_base_stats(&self, national_dex: u16, form_index: u16) -> Option<BaseStats> {
        self.get_base_stats(national_dex, form_index)
    }

    fn form_is_present(&self, national_dex: u16, form_index: u16) -> bool {
        let personal_info_for_form_check = match INFO::BASE_FORM_PERSONAL_INFO {
            FormExistsCheck::FormInfo => self.personal.get_personal_info(national_dex, form_index),
            FormExistsCheck::BaseInfo => self.personal.get_base_form_personal_info(national_dex),
        };

        personal_info_for_form_check.is_some_and(|info| {
            info.form_is_present_in_game(national_dex, form_index)
                && self.get_game_index(national_dex, form_index).is_some()
        })
    }
}

trait MetadataTable: std::panic::RefUnwindSafe + std::panic::UnwindSafe {
    fn get_name(&self) -> &'static str;

    fn get_types(&self, national_dex: u16, form_index: u16) -> Option<(PkmType, Option<PkmType>)>;

    fn get_game_index(&self, national_dex: u16, form_index: u16) -> Option<u16>;

    fn get_levelup_learnset(&self, national_dex: u16, form_index: u16) -> Option<LearnsetReader>;

    fn get_base_stats(&self, national_dex: u16, form_index: u16) -> Option<BaseStats>;

    fn form_is_present(&self, national_dex: u16, form_index: u16) -> bool {
        self.get_game_index(national_dex, form_index).is_some()
    }
}

impl<T, U> MetadataTable for T
where
    T: std::ops::Deref<Target = U> + std::panic::RefUnwindSafe + std::panic::UnwindSafe,
    U: MetadataTable + ?Sized + 'static,
{
    fn get_name(&self) -> &'static str {
        (**self).get_name()
    }

    fn get_types(&self, national_dex: u16, form_index: u16) -> Option<(PkmType, Option<PkmType>)> {
        (**self).get_types(national_dex, form_index)
    }

    fn get_game_index(&self, national_dex: u16, form_index: u16) -> Option<u16> {
        (**self).get_game_index(national_dex, form_index)
    }

    fn get_levelup_learnset(&self, national_dex: u16, form_index: u16) -> Option<LearnsetReader> {
        (**self).get_levelup_learnset(national_dex, form_index)
    }

    fn get_base_stats(&self, national_dex: u16, form_index: u16) -> Option<BaseStats> {
        (**self).get_base_stats(national_dex, form_index)
    }

    fn form_is_present(&self, national_dex: u16, form_index: u16) -> bool {
        (**self).form_is_present(national_dex, form_index)
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct MetadataTableReader {
    inner: Box<dyn MetadataTable>,
    national_dex: u16,
    form_index: u16,
}

const READER_SHOULD_BE_VALID: &str =
    "MetadataTableReader should only be constructed if the form is present in the table";

impl MetadataTableReader {
    fn new(inner: Box<dyn MetadataTable>, national_dex: u16, form_index: u16) -> Option<Self> {
        if inner.form_is_present(national_dex, form_index) {
            Some(Self {
                inner,
                national_dex,
                form_index,
            })
        } else {
            None
        }
    }

    pub fn get_types(&self) -> (PkmType, Option<PkmType>) {
        self.inner
            .get_types(self.national_dex, self.form_index)
            .expect_log(format!(
                "{}: {}",
                READER_SHOULD_BE_VALID,
                self.inner.get_name(),
            ))
    }

    pub fn get_game_index(&self) -> u16 {
        self.inner
            .get_game_index(self.national_dex, self.form_index)
            .expect_log(format!(
                "{}: {}",
                READER_SHOULD_BE_VALID,
                self.inner.get_name(),
            ))
    }

    pub fn get_levelup_learnset(&self) -> LearnsetReader {
        self.inner
            .get_levelup_learnset(self.national_dex, self.form_index)
            .expect_log(format!(
                "{}: {}",
                READER_SHOULD_BE_VALID,
                self.inner.get_name(),
            ))
    }

    pub fn get_base_stats(&self) -> BaseStats {
        self.inner
            .get_base_stats(self.national_dex, self.form_index)
            .expect_log(format!(
                "{}: {}",
                READER_SHOULD_BE_VALID,
                self.inner.get_name(),
            ))
    }

    pub fn types(&self) -> (PkmType, Option<PkmType>) {
        self.inner
            .get_types(self.national_dex, self.form_index)
            .expect_log(format!(
                "{}: {}",
                READER_SHOULD_BE_VALID,
                self.inner.get_name(),
            ))
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl MetadataTableReader {
    #[cfg_attr(feature = "wasm", wasm_bindgen)]
    pub fn type1(&self) -> TsResult<PkmType> {
        self.types().0.try_into_ts()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen)]
    pub fn type2(&self) -> JsResult<Option<Ts<PkmType>>> {
        self.types().1.map(|t| t.try_into_ts()).transpose()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "baseStats"))]
    pub fn get_base_stats_wasm(&self) -> TsResult<BaseStats> {
        self.get_base_stats().try_into_ts()
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "metadataReaderFor"))]
pub fn metadata_reader_for(
    source: MetadataSource,
    national_dex: u16,
    form_index: u16,
) -> Option<MetadataTableReader> {
    MetadataTableReader::new(
        Box::new(metadata_table_by_source(source)),
        national_dex,
        form_index,
    )
}

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "currentMetadataReader"))]
pub fn current_metadata_reader(national_dex: u16, form_index: u16) -> MetadataTableReader {
    MetadataTableReader::new(
        Box::new(most_recent_metadata_table_for(national_dex, form_index)),
        national_dex,
        form_index,
    )
    .expect("most recent metadata table is not missing data for mon")
}

#[cfg_attr(feature = "wasm", derive(Tsify, Serialize, Deserialize))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseStats {
    PreSplit(StatsPreSplit),
    Modern(Stats8),
}

impl BaseStats {
    pub fn expect_modern(self, expect_msg: &str) -> Stats8 {
        match self {
            BaseStats::PreSplit(_) => panic!("{expect_msg}"),
            BaseStats::Modern(stats8) => stats8,
        }
    }
}

fn most_recent_metadata_table_for(
    national_dex: u16,
    form_index: u16,
) -> &'static dyn MetadataTable {
    if METADATA_TABLE_SV.form_is_present(national_dex, form_index) {
        &METADATA_TABLE_SV
    } else if METADATA_TABLE_LZA.form_is_present(national_dex, form_index) {
        &METADATA_TABLE_LZA
    } else if METADATA_TABLE_BDSP.form_is_present(national_dex, form_index) {
        &METADATA_TABLE_BDSP
    } else if METADATA_TABLE_SWSH.form_is_present(national_dex, form_index) {
        &METADATA_TABLE_SWSH
    } else if METADATA_TABLE_LGPE.form_is_present(national_dex, form_index) {
        &METADATA_TABLE_LGPE
    } else if METADATA_TABLE_LA.form_is_present(national_dex, form_index) {
        &METADATA_TABLE_LA // tbis is a last resort because abilities are inaccurate and unused in this game, but Arceus Legend is not present in any other game metadata
    } else if national_dex == NationalDex::Pichu as u16 && form_index == form::PICHU_SPIKY_EARED {
        &METADATA_TABLE_HGSS
    } else {
        &METADATA_TABLE_USUM
    }
}

pub fn base_stats_lookup(
    national_dex: NationalDex,
    form_index: u16,
    source: MetadataSource,
) -> Option<BaseStats> {
    let national_dex = national_dex as u16;
    metadata_table_by_source(source).get_base_stats(national_dex, form_index)
}

pub fn current_base_stats(national_dex: NationalDex, form_index: u16) -> Option<Stats8> {
    let national_dex = national_dex as u16;
    most_recent_metadata_table_for(national_dex, form_index)
        .get_base_stats(national_dex, form_index)
        .map(|base_stats| match base_stats {
            BaseStats::PreSplit(_) => {
                panic!("Current metadata table should not have pre-split stats")
            }
            BaseStats::Modern(stats) => stats,
        })
}

fn deduplicate_types(type1: PkmType, type2: PkmType) -> (PkmType, Option<PkmType>) {
    if type1 == type2 {
        (type1, None)
    } else {
        (type1, Some(type2))
    }
}

pub fn source_has_form_metadata(
    source: MetadataSource,
    national_dex: u16,
    form_index: u16,
) -> bool {
    metadata_table_by_source(source).form_is_present(national_dex, form_index)
}

fn metadata_table_by_source(source: MetadataSource) -> &'static dyn MetadataTable {
    match source {
        MetadataSource::RedBlue => &METADATA_TABLE_RB,
        MetadataSource::Yellow => &METADATA_TABLE_YELLOW,
        MetadataSource::GoldSilver => &METADATA_TABLE_GS,
        MetadataSource::Crystal => &METADATA_TABLE_CRYSTAL,
        MetadataSource::RubySapphire => &METADATA_TABLE_RS,
        MetadataSource::Emerald => &METADATA_TABLE_EMERALD,
        MetadataSource::FireRedLeafGreen => &METADATA_TABLE_FRLG,
        MetadataSource::DiamondPearl => &METADATA_TABLE_DP,
        MetadataSource::Platinum => &METADATA_TABLE_PT,
        MetadataSource::HeartGoldSoulSilver => &METADATA_TABLE_HGSS,
        MetadataSource::BlackWhite => &METADATA_TABLE_BW,
        MetadataSource::Black2White2 => &METADATA_TABLE_B2W2,
        MetadataSource::XY => &METADATA_TABLE_XY,
        MetadataSource::OmegaRubyAlphaSapphire => &METADATA_TABLE_ORAS,
        MetadataSource::SunMoon => &METADATA_TABLE_SM,
        MetadataSource::UltraSunUltraMoon => &METADATA_TABLE_USUM,
        MetadataSource::LetsGoPikachuEevee => &METADATA_TABLE_LGPE,
        MetadataSource::SwordShield => &METADATA_TABLE_SWSH,
        MetadataSource::BrilliantDiamondShiningPearl => &METADATA_TABLE_BDSP,
        MetadataSource::LegendsArceus => &METADATA_TABLE_LA,
        MetadataSource::ScarletViolet => &METADATA_TABLE_SV,
        MetadataSource::LegendsZa => &METADATA_TABLE_LZA,
        MetadataSource::LuminescentPlatinum => &METADATA_TABLE_BDSPLUMI,
    }
}

pub fn types_lookup(
    national_dex: NationalDex,
    form_index: u16,
    source: Option<MetadataSource>,
) -> Option<(PkmType, Option<PkmType>)> {
    let national_dex = national_dex as u16;
    match source {
        Some(source) => metadata_table_by_source(source).get_types(national_dex, form_index),
        None => most_recent_metadata_table_for(national_dex, form_index)
            .get_types(national_dex, form_index),
    }
}

pub fn levelup_learnset_lookup(
    national_dex: u16,
    form_index: u16,
    source: Option<MetadataSource>,
) -> Option<LearnsetReader> {
    match source {
        Some(source) => {
            metadata_table_by_source(source).get_levelup_learnset(national_dex, form_index)
        }
        None => most_recent_metadata_table_for(national_dex, form_index)
            .get_levelup_learnset(national_dex, form_index),
    }
}

pub fn move_mastery_la_lookup(national_dex: u16, form_index: u16) -> Option<LevelupLearnsetReader> {
    gen8_la::get_levelup_mastery(national_dex, form_index)
}

pub fn plus_moves_lza_lookup(national_dex: u16, form_index: u16) -> Option<LevelupLearnsetReader> {
    gen9_za::get_levelup_plus_move_mastery(national_dex, form_index)
}

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "getMoveMasteredLevelLa"))]
pub fn get_move_mastered_level_la(national_dex: u16, form_index: u16, move_id: u16) -> Option<u8> {
    Some(
        move_mastery_la_lookup(national_dex, form_index)?
            .move_data_by_id(move_id)?
            .level,
    )
}

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "getPlusMoveLevelLza"))]
pub fn get_plus_move_level_lza(national_dex: u16, form_index: u16, move_id: u16) -> Option<u8> {
    Some(
        plus_moves_lza_lookup(national_dex, form_index)?
            .move_data_by_id(move_id)?
            .level,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use pkm_rs_types::{NationalDex, PkmType, Stats8};

    use crate::species::metadata_table::MetadataSource;

    const METADATA_SOURCES_IMPLEMENTED: [MetadataSource; 23] = [
        MetadataSource::RedBlue,
        MetadataSource::Yellow,
        MetadataSource::GoldSilver,
        MetadataSource::Crystal,
        MetadataSource::RubySapphire,
        MetadataSource::Emerald,
        MetadataSource::FireRedLeafGreen,
        MetadataSource::DiamondPearl,
        MetadataSource::Platinum,
        MetadataSource::HeartGoldSoulSilver,
        MetadataSource::BlackWhite,
        MetadataSource::Black2White2,
        MetadataSource::XY,
        MetadataSource::OmegaRubyAlphaSapphire,
        MetadataSource::SunMoon,
        MetadataSource::UltraSunUltraMoon,
        MetadataSource::LetsGoPikachuEevee,
        MetadataSource::SwordShield,
        MetadataSource::BrilliantDiamondShiningPearl,
        MetadataSource::LegendsArceus,
        MetadataSource::ScarletViolet,
        MetadataSource::LegendsZa,
        MetadataSource::LuminescentPlatinum,
    ];

    fn has_entry(source: MetadataSource, national_dex: u16, form_index: u16) -> bool {
        metadata_table_by_source(source).form_is_present(national_dex, form_index)
    }

    #[test]
    fn test_get_stats() {
        assert_eq!(
            current_base_stats(NationalDex::Pikachu, 0),
            Some(Stats8::new(35, 55, 40, 50, 50, 90))
        );
    }

    #[test]
    fn test_get_types() {
        assert_eq!(
            types_lookup(NationalDex::Pikachu, 0, None),
            Some((PkmType::Electric, None))
        );
    }

    #[test]
    fn all_forms_have_types() -> Result<(), String> {
        crate::tests::try_all_form_metadata(|form| {
            types_lookup(form.national_dex, form.form_index, None)
                .ok_or(format!("Missing types for {}", form.form_name))?;
            Ok(())
        })
    }

    #[test]
    fn no_form_duplicates_type() -> Result<(), String> {
        crate::tests::try_all_form_metadata(|form| {
            let form_name = &form.form_name;
            let (type1, type2) = types_lookup(form.national_dex, form.form_index, None)
                .ok_or(format!("Missing types for {form_name}"))?;
            if let Some(type2) = type2
                && type1 == type2
            {
                Err(format!(
                    "Form {form_name} has duplicate types: {type1:?} and {type2:?}"
                ))
            } else {
                Ok(())
            }
        })
    }

    #[test]
    fn no_zero_stats() -> Result<(), String> {
        crate::tests::try_all_form_metadata(|form| {
            let form_name = &form.form_name;
            let stats = current_base_stats(form.national_dex, form.form_index)
                .ok_or(format!("Missing stats for {form_name}"))?;
            if stats.hp == 0
                || stats.atk == 0
                || stats.def == 0
                || stats.spa == 0
                || stats.spd == 0
                || stats.spe == 0
            {
                Err(format!(
                    "Form {form_name} has one or more zero base stats: {stats:?}"
                ))
            } else {
                Ok(())
            }
        })
    }

    #[test]
    fn pikachu_present_in_all_sources() -> Result<(), impl std::fmt::Debug> {
        METADATA_SOURCES_IMPLEMENTED
            .into_iter()
            .try_for_each(|source| {
                if !has_entry(source, NationalDex::Pikachu as u16, 0) {
                    Err(format!("Pikachu not found in metadata source {source:?}"))
                } else {
                    Ok(())
                }
            })
    }

    #[test]
    fn no_form_panics_for_any_source() -> Result<(), String> {
        crate::tests::try_all_forms(|form| {
            METADATA_SOURCES_IMPLEMENTED.into_iter().for_each(|source| {
                base_stats_lookup(form.get_ndex(), form.get_form_index(), source);
                types_lookup(form.get_ndex(), form.get_form_index(), Some(source));
            });
            let most_recent_types = types_lookup(form.get_ndex(), form.get_form_index(), None);
            assert!(most_recent_types.is_some());

            Ok(())
        })
    }

    #[test]
    fn arceus_legend_has_types() -> Result<(), String> {
        let types = types_lookup(NationalDex::Arceus, 18, None);

        assert_eq!(types, Some((PkmType::Normal, None)));

        Ok(())
    }

    #[test]
    fn vivillon_pattern_present_usum() {
        assert!(source_has_form_metadata(
            MetadataSource::UltraSunUltraMoon,
            NationalDex::Vivillon as u16,
            7,
        ));
    }

    #[test]
    fn vivillon_pattern_present_oras() {
        assert!(source_has_form_metadata(
            MetadataSource::OmegaRubyAlphaSapphire,
            NationalDex::Vivillon as u16,
            7,
        ));
    }
}
