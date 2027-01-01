use crate::ExpectLog;
#[cfg(feature = "wasm")]
use crate::levelup::LevelupLearnsetMove;
use crate::levelup::{LearnsetReader, LevelupLearnsetReader};
use crate::species::get_species_metadata;
use crate::species::metadata_table::{
    BaseStats, MetadataTableReader, base_stats_lookup, current_metadata_reader,
    metadata_reader_for, move_mastery_la_lookup, plus_moves_lza_lookup,
};
use crate::species::metadata_table::{levelup_learnset_lookup, types_lookup};
use crate::{Error, Result, abilities::AbilityIndexWasm, metadata_source::MetadataSource};
use crate::{abilities::AbilityIndexBounded, levelup::LearnsetMoveJs};
use pkm_rs_types::{
    AbilityNumber, GameSetting, Generation, NationalDex, PkmType, TeraType, TryIntoTs,
};
use serde::Serialize;
use strum::EnumIter;
use strum_macros::{Display, EnumString};

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
#[cfg(feature = "randomize")]
use rand::RngExt;

#[cfg(feature = "wasm")]
use crate::species::metadata_table::current_base_stats;
#[cfg(feature = "wasm")]
use pkm_rs_types::{Gender, Stats16Le, TsResult};
#[cfg(feature = "wasm")]
use pkm_rs_types::{JsResult, Stat};
#[cfg(feature = "wasm")]
use tsify::Ts;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Default, PartialEq, Eq, Clone, Copy, EnumString, Display, Serialize)]
pub enum GenderRatio {
    #[default]
    Genderless,
    #[strum(serialize = "All Male")]
    AllMale,
    #[strum(serialize = "All Female")]
    AllFemale,
    Equal,
    #[strum(serialize = "7 Female : 1 Male")]
    M1ToF7,
    #[strum(serialize = "3 Female : 1 Male")]
    M1ToF3,
    #[strum(serialize = "3 Male : 1 Female")]
    M3ToF1,
    #[strum(serialize = "7 Male : 1 Female")]
    M7ToF1,
}

impl GenderRatio {
    #[cfg(feature = "wasm")]
    const fn male_pid_last_byte_threshold(&self) -> u8 {
        match self {
            GenderRatio::M1ToF7 => 225,
            GenderRatio::M1ToF3 => 191,
            GenderRatio::Equal => 127,
            GenderRatio::M3ToF1 => 63,
            GenderRatio::M7ToF1 => 31,
            _ => 255, // special cases
        }
    }

    #[cfg(feature = "wasm")]
    const fn male_atk_dv_threshold(&self) -> u8 {
        match self {
            GenderRatio::AllMale => 0,
            GenderRatio::M7ToF1 => 2,
            GenderRatio::M3ToF1 => 4,
            GenderRatio::Equal => 8,
            GenderRatio::M1ToF3 => 12,
            GenderRatio::M1ToF7 => 14, // no species in gen 2 has this ratio
            _ => 255,                  // special cases
        }
    }

    #[cfg(feature = "wasm")]
    pub const fn gender_for_pid(&self, pid: u32) -> Gender {
        match self {
            Self::Genderless => Gender::Genderless,
            Self::AllMale => Gender::Male,
            Self::AllFemale => Gender::Female,
            ratio => {
                let last_byte = (pid & 0xff) as u8;
                if last_byte >= ratio.male_pid_last_byte_threshold() {
                    Gender::Male
                } else {
                    Gender::Female
                }
            }
        }
    }

    #[cfg(feature = "wasm")]
    pub const fn gender_for_atk_dv(&self, atk_dv: u8) -> Gender {
        match self {
            Self::Genderless => Gender::Genderless,
            Self::AllMale => Gender::Male,
            Self::AllFemale => Gender::Female,
            ratio => {
                if atk_dv >= ratio.male_atk_dv_threshold() {
                    Gender::Male
                } else {
                    Gender::Female
                }
            }
        }
    }

    #[cfg(feature = "wasm")]
    pub fn gender_is_allowed(&self, gender: Gender) -> bool {
        match *self {
            Self::Genderless => gender == Gender::Genderless,
            Self::AllMale => gender == Gender::Male,
            Self::AllFemale => gender == Gender::Female,
            _ => true,
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Default, EnumString, Display, PartialEq, Eq, Clone, Copy, EnumIter)]
pub enum ExperienceGrowth {
    #[default]
    #[strum(serialize = "Medium Fast")]
    MediumFast,
    Erratic,
    Fluctuating,
    #[strum(serialize = "Medium Slow")]
    MediumSlow,
    Fast,
    Slow,
}

impl ExperienceGrowth {
    pub fn calculate_level(&self, exp: u32) -> u8 {
        self.get_thresholds()
            .iter()
            .position(|threshold| *threshold > exp)
            .unwrap_or(100) as u8
    }

    pub const fn get_min_exp_for_level(&self, level: u8) -> u32 {
        if level > 100 || level <= 1 {
            return 0;
        }
        self.get_thresholds()[level as usize - 1]
    }

    const fn get_thresholds(&self) -> [u32; 100] {
        match self {
            ExperienceGrowth::MediumFast => [
                0, 8, 27, 64, 125, 216, 343, 512, 729, 1000, 1331, 1728, 2197, 2744, 3375, 4096,
                4913, 5832, 6859, 8000, 9261, 10648, 12167, 13824, 15625, 17576, 19683, 21952,
                24389, 27000, 29791, 32768, 35937, 39304, 42875, 46656, 50653, 54872, 59319, 64000,
                68921, 74088, 79507, 85184, 91125, 97336, 103823, 110592, 117649, 125000, 132651,
                140608, 148877, 157464, 166375, 175616, 185193, 195112, 205379, 216000, 226981,
                238328, 250047, 262144, 274625, 287496, 300763, 314432, 328509, 343000, 357911,
                373248, 389017, 405224, 421875, 438976, 456533, 474552, 493039, 512000, 531441,
                551368, 571787, 592704, 614125, 636056, 658503, 681472, 704969, 729000, 753571,
                778688, 804357, 830584, 857375, 884736, 912673, 941192, 970299, 1000000,
            ],
            ExperienceGrowth::Erratic => [
                0, 15, 52, 122, 237, 406, 637, 942, 1326, 1800, 2369, 3041, 3822, 4719, 5737, 6881,
                8155, 9564, 11111, 12800, 14632, 16610, 18737, 21012, 23437, 26012, 28737, 31610,
                34632, 37800, 41111, 44564, 48155, 51881, 55737, 59719, 63822, 68041, 72369, 76800,
                81326, 85942, 90637, 95406, 100237, 105122, 110052, 115015, 120001, 125000, 131324,
                137795, 144410, 151165, 158056, 165079, 172229, 179503, 186894, 194400, 202013,
                209728, 217540, 225443, 233431, 241496, 249633, 257834, 267406, 276458, 286328,
                296358, 305767, 316074, 326531, 336255, 346965, 357812, 367807, 378880, 390077,
                400293, 411686, 423190, 433572, 445239, 457001, 467489, 479378, 491346, 501878,
                513934, 526049, 536557, 548720, 560922, 571333, 583539, 591882, 600000,
            ],
            ExperienceGrowth::Fluctuating => [
                0, 4, 13, 32, 65, 112, 178, 276, 393, 540, 745, 967, 1230, 1591, 1957, 2457, 3046,
                3732, 4526, 5440, 6482, 7666, 9003, 10506, 12187, 14060, 16140, 18439, 20974,
                23760, 26811, 30146, 33780, 37731, 42017, 46656, 50653, 55969, 60505, 66560, 71677,
                78533, 84277, 91998, 98415, 107069, 114205, 123863, 131766, 142500, 151222, 163105,
                172697, 185807, 196322, 210739, 222231, 238036, 250562, 267840, 281456, 300293,
                315059, 335544, 351520, 373744, 390991, 415050, 433631, 459620, 479600, 507617,
                529063, 559209, 582187, 614566, 639146, 673863, 700115, 737280, 765275, 804997,
                834809, 877201, 908905, 954084, 987754, 1035837, 1071552, 1122660, 1160499,
                1214753, 1254796, 1312322, 1354652, 1415577, 1460276, 1524731, 1571884, 1640000,
            ],
            ExperienceGrowth::MediumSlow => [
                0, 9, 57, 96, 135, 179, 236, 314, 419, 560, 742, 973, 1261, 1612, 2035, 2535, 3120,
                3798, 4575, 5460, 6458, 7577, 8825, 10208, 11735, 13411, 15244, 17242, 19411,
                21760, 24294, 27021, 29949, 33084, 36435, 40007, 43808, 47846, 52127, 56660, 61450,
                66505, 71833, 77440, 83335, 89523, 96012, 102810, 109923, 117360, 125126, 133229,
                141677, 150476, 159635, 169159, 179056, 189334, 199999, 211060, 222522, 234393,
                246681, 259392, 272535, 286115, 300140, 314618, 329555, 344960, 360838, 377197,
                394045, 411388, 429235, 447591, 466464, 485862, 505791, 526260, 547274, 568841,
                590969, 613664, 636935, 660787, 685228, 710266, 735907, 762160, 789030, 816525,
                844653, 873420, 902835, 932903, 963632, 995030, 1027103, 1059860,
            ],
            ExperienceGrowth::Fast => [
                0, 6, 21, 51, 100, 172, 274, 409, 583, 800, 1064, 1382, 1757, 2195, 2700, 3276,
                3930, 4665, 5487, 6400, 7408, 8518, 9733, 11059, 12500, 14060, 15746, 17561, 19511,
                21600, 23832, 26214, 28749, 31443, 34300, 37324, 40522, 43897, 47455, 51200, 55136,
                59270, 63605, 68147, 72900, 77868, 83058, 88473, 94119, 100000, 106120, 112486,
                119101, 125971, 133100, 140492, 148154, 156089, 164303, 172800, 181584, 190662,
                200037, 209715, 219700, 229996, 240610, 251545, 262807, 274400, 286328, 298598,
                311213, 324179, 337500, 351180, 365226, 379641, 394431, 409600, 425152, 441094,
                457429, 474163, 491300, 508844, 526802, 545177, 563975, 583200, 602856, 622950,
                643485, 664467, 685900, 707788, 730138, 752953, 776239, 800000,
            ],
            ExperienceGrowth::Slow => [
                0, 10, 33, 80, 156, 270, 428, 640, 911, 1250, 1663, 2160, 2746, 3430, 4218, 5120,
                6141, 7290, 8573, 10000, 11576, 13310, 15208, 17280, 19531, 21970, 24603, 27440,
                30486, 33750, 37238, 40960, 44921, 49130, 53593, 58320, 63316, 68590, 74148, 80000,
                86151, 92610, 99383, 106480, 113906, 121670, 129778, 138240, 147061, 156250,
                165813, 175760, 186096, 196830, 207968, 219520, 231491, 243890, 256723, 270000,
                283726, 297910, 312558, 327680, 343281, 359370, 375953, 393040, 410636, 428750,
                447388, 466560, 486271, 506530, 527343, 548720, 570666, 593190, 616298, 640000,
                664301, 689210, 714733, 740880, 767656, 795070, 823128, 851840, 881211, 911250,
                941963, 973360, 1005446, 1038230, 1071718, 1105920, 1140841, 1176490, 1212873,
                1250000,
            ],
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Default, EnumString, Display, PartialEq, Eq, Clone, Copy)]
pub enum EggGroup {
    Monster,
    Fairy,
    #[strum(serialize = "Human-like")]
    HumanLike,
    Field,
    Flying,
    Dragon,
    Bug,
    #[strum(serialize = "Water 1")]
    Water1,
    #[strum(serialize = "Water 2")]
    Water2,
    #[strum(serialize = "Water 3")]
    Water3,
    Grass,
    Amorphous,
    Mineral,
    Ditto,
    #[default]
    #[strum(serialize = "No Eggs Discovered")]
    NoEggsDiscovered,
}
#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Clone)]
pub struct FormMetadata {
    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = nationalDex))]
    pub national_dex: NationalDex,

    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub form_name: &'static str,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = formIndex))]
    pub form_index: u16,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = isBaseForm))]
    pub is_base_form: bool,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = isMega))]
    pub is_mega: bool,

    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub mega_evolution_data: &'static [MegaEvolutionMetadata],

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = isGmax))]
    pub is_gmax: bool,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = isBattleOnly))]
    pub is_battle_only: bool,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = isCosmetic))]
    pub is_cosmetic: bool,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = genderRatio))]
    pub gender_ratio: GenderRatio,

    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub abilities: (AbilityIndexBounded, AbilityIndexBounded),

    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub hidden_ability: Option<AbilityIndexBounded>,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = baseHeight))]
    pub base_height: u32,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = baseWeight))]
    pub base_weight: u32,

    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub evolutions: &'static [SpeciesForm],

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = preEvolution))]
    pub pre_evolution: Option<SpeciesForm>,

    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub egg_groups: (EggGroup, Option<EggGroup>),

    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub introduced: Generation,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = isRestrictedLegend))]
    pub is_restricted_legend: bool,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = isSubLegend))]
    pub is_sub_legend: bool,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = isMythical))]
    pub is_mythical: bool,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = isUltraBeast))]
    pub is_ultra_beast: bool,

    #[cfg_attr(feature = "wasm", wasm_bindgen(readonly, js_name = isParadox))]
    pub is_paradox: bool,

    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub regional: Option<GameSetting>,

    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub sprite: &'static str,

    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub sprite_index: (u8, u8),
}

impl FormMetadata {
    pub const fn species_form(&self) -> SpeciesForm {
        unsafe { SpeciesForm::unchecked_form(self.national_dex, self.form_index) }
    }

    pub const fn species_metadata(&self) -> &SpeciesMetadata {
        self.species_form().get_species_metadata()
    }

    pub fn get_ability(&self, ability_num: AbilityNumber) -> AbilityIndexBounded {
        match ability_num {
            AbilityNumber::First => self.abilities.0,
            AbilityNumber::Second => self.abilities.1,
            AbilityNumber::Hidden => self.hidden_ability.unwrap_or(self.abilities.0),
        }
    }

    pub fn ability_bounded<const NEW_MAX: u16>(
        &self,
        ability_num: AbilityNumber,
    ) -> Option<AbilityIndexBounded<NEW_MAX>> {
        match ability_num {
            AbilityNumber::First => self.abilities.0,
            AbilityNumber::Second => self.abilities.1,
            AbilityNumber::Hidden => self.hidden_ability.unwrap_or(self.abilities.0),
        }
        .change_bound()
    }

    pub fn get_base_evolution(&self) -> SpeciesForm {
        match self.pre_evolution {
            None => self.species_form(),
            Some(species_form) => species_form.get_base_evolution(),
        }
    }

    pub fn is_evolution_of(&self, other: &FormMetadata) -> bool {
        other.evolutions.iter().any(|other_evo| {
            *other_evo == self.species_form() || self.is_evolution_of(other_evo.get_form_metadata())
        })
    }

    #[cfg(feature = "wasm")]
    fn is_mega_form_of(&self, other: &FormMetadata) -> bool {
        other
            .mega_evolution_data
            .iter()
            .any(|mega| mega.mega_form.form_index == self.form_index)
    }

    pub const fn is_totem_form(&self) -> bool {
        crate::variants::is_acquirable_totem_form(self.species_form())
    }

    #[cfg(feature = "wasm")]
    fn has_data_for_source(&self, source: MetadataSource) -> bool {
        use crate::species::metadata_table::source_has_form_metadata;
        source_has_form_metadata(source, self.national_dex as u16, self.form_index)
    }

    pub fn get_base_stats_from(&self, source: MetadataSource) -> Option<BaseStats> {
        base_stats_lookup(self.national_dex, self.form_index, source)
    }

    fn types_from_source_or_latest(
        &self,
        source: Option<MetadataSource>,
    ) -> (PkmType, Option<PkmType>) {
        types_lookup(self.national_dex, self.form_index, source).expect_log(format!(
            "no types found for nat dex {} form {}",
            self.national_dex, self.form_index
        ))
    }

    pub fn type_1(&self) -> PkmType {
        self.types_from_source_or_latest(None).0
    }

    pub fn type_1_with_source(&self, source: MetadataSource) -> Option<PkmType> {
        Some(self.types_from_source_or_latest(Some(source)).0)
    }

    pub fn type_1_index(&self) -> u8 {
        self.types_from_source_or_latest(None).0 as u8
    }

    pub fn type_2(&self) -> Option<PkmType> {
        self.types_from_source_or_latest(None).1
    }

    pub fn type_2_with_source(&self, source: MetadataSource) -> Option<PkmType> {
        self.types_from_source_or_latest(Some(source)).1
    }

    pub fn type_2_index(&self) -> Option<u8> {
        self.types_from_source_or_latest(None).1.map(|t| t as u8)
    }

    /// Tera Type assigned by Pokémon HOME for the species when not originally
    /// from Scarlet/Violet
    pub fn transferred_tera_type(&self) -> TeraType {
        TeraType::Standard(match self.types_from_source_or_latest(None) {
            (PkmType::Normal, Some(type2)) => type2,
            (type1, _) => type1,
        })
    }
}

#[wasm_bindgen]
#[allow(clippy::missing_const_for_fn)]
#[cfg(feature = "wasm")]
impl FormMetadata {
    #[wasm_bindgen(js_name = hasDataForSource)]
    pub fn has_data_for_source_js(&self, source: MetadataSource) -> bool {
        self.has_data_for_source(source)
    }

    #[wasm_bindgen(getter = megaEvolutions)]
    pub fn mega_evolutions(&self) -> Vec<MegaEvolutionMetadata> {
        self.mega_evolution_data.to_vec()
    }

    #[wasm_bindgen(getter = type1)]
    pub fn type_1_wasm(&self) -> TsResult<PkmType> {
        self.types_from_source_or_latest(None).0.try_into_ts()
    }

    #[wasm_bindgen(js_name = type1WithSource)]
    pub fn type_1_with_source_wasm(&self, source: MetadataSource) -> JsResult<Option<Ts<PkmType>>> {
        self.types_from_source_or_latest(Some(source))
            .0
            .try_into_ts()
            .map(Some)
    }

    #[wasm_bindgen(getter = type1Index)]
    pub fn type_1_index_wasm(&self) -> u8 {
        self.types_from_source_or_latest(None).0 as u8
    }

    #[wasm_bindgen(getter = type2)]
    pub fn type_2_wasm(&self) -> JsResult<Option<Ts<PkmType>>> {
        self.types_from_source_or_latest(None)
            .1
            .map(|t| t.try_into_ts())
            .transpose()
    }

    #[wasm_bindgen(js_name = type2WithSource)]
    pub fn type_2_with_source_wasm(&self, source: MetadataSource) -> JsResult<Option<Ts<PkmType>>> {
        self.types_from_source_or_latest(Some(source))
            .1
            .map(|t| t.try_into_ts())
            .transpose()
    }

    #[wasm_bindgen(getter = type2Index)]
    pub fn type_2_index_wasm(&self) -> Option<u8> {
        self.types_from_source_or_latest(None).1.map(|t| t as u8)
    }

    #[wasm_bindgen(getter = genderRatioDisplay)]
    pub fn gender_ratio_display(&self) -> String {
        self.gender_ratio.to_string()
    }

    #[wasm_bindgen(getter)]
    pub fn abilities(&self) -> Vec<AbilityIndexWasm> {
        vec![self.abilities.0.into(), self.abilities.1.into()]
    }

    #[wasm_bindgen(js_name = abilityByNum)]
    pub fn ability_by_num(&self, ability_num: AbilityNumber) -> AbilityIndexWasm {
        self.get_ability(ability_num).into()
    }

    #[wasm_bindgen(js_name = abilityByNumGen3)]
    pub fn ability_by_num_gen_3(&self, ability_num: AbilityNumber) -> AbilityIndexWasm {
        if ability_num == AbilityNumber::Second && self.abilities.1.to_u16() <= 77 {
            self.abilities.1
        } else {
            self.abilities.0
        }
        .into()
    }

    #[wasm_bindgen(getter = hiddenAbility)]
    pub fn hidden_ability(&self) -> Option<AbilityIndexWasm> {
        self.hidden_ability.map(|ability| ability.into())
    }

    #[wasm_bindgen(getter = eggGroups)]
    pub fn egg_groups(&self) -> Vec<String> {
        match self.egg_groups.1 {
            Some(egg_group_1) => vec![self.egg_groups.0.to_string(), egg_group_1.to_string()],
            None => vec![self.egg_groups.0.to_string()],
        }
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn evolutions(&self) -> Vec<SpeciesForm> {
        self.evolutions.to_vec()
    }

    #[wasm_bindgen(getter = formName)]
    pub fn form_name(&self) -> String {
        self.form_name.to_owned()
    }

    #[wasm_bindgen(getter = introducedGen)]
    pub fn introduced_gen(&self) -> Generation {
        self.introduced
    }

    #[wasm_bindgen(getter)]
    pub fn regional(&self) -> Option<String> {
        self.regional.as_ref().map(GameSetting::to_string)
    }

    #[wasm_bindgen(getter)]
    pub fn sprite(&self) -> String {
        self.sprite.to_owned()
    }

    #[wasm_bindgen(getter = spriteCoords)]
    pub fn sprite_coords(&self) -> Vec<u8> {
        vec![self.sprite_index.0, self.sprite_index.1]
    }

    #[wasm_bindgen(js_name = genderFromAtkDv)]
    pub fn gender_from_atk_dv(&self, atk_dv: u8) -> Gender {
        self.gender_ratio.gender_for_atk_dv(atk_dv)
    }

    #[wasm_bindgen(js_name = genderFromPid)]
    pub fn gender_from_pid(&self, pid: u32) -> Gender {
        self.gender_ratio.gender_for_pid(pid)
    }

    #[wasm_bindgen(js_name = isEvolutionOf)]
    pub fn is_evolution_of_js(&self, other: &FormMetadata) -> bool {
        self.is_evolution_of(other)
    }

    #[wasm_bindgen(getter = baseStats)]
    pub fn get_base_stats(&self) -> TsResult<Stats16Le> {
        current_base_stats(self.national_dex, self.form_index)
            .map(Stats16Le::from)
            .unwrap_or_default()
            .try_into_ts()
    }

    #[wasm_bindgen(js_name = baseStatsFrom)]
    pub fn get_base_stats_from_js(
        &self,
        source: MetadataSource,
    ) -> JsResult<Option<Ts<BaseStats>>> {
        Ok(self
            .get_base_stats_from(source)
            .map(|stats| Ts::from_rust(&stats))
            .transpose()?)
    }

    #[wasm_bindgen(js_name = getBaseStat)]
    pub fn get_base_stat(&self, stat: Stat) -> JsResult<u16> {
        let base_stats = self.get_base_stats()?.to_rust()?;
        Ok(match stat {
            Stat::Hp => base_stats.hp,
            Stat::Attack => base_stats.atk,
            Stat::Defense => base_stats.def,
            Stat::SpAttack => base_stats.spa,
            Stat::SpDefense => base_stats.spd,
            Stat::Speed => base_stats.spe,
        })
    }

    #[wasm_bindgen(js_name = getMegaBaseForm)]
    pub fn get_mega_base_form(&self) -> Option<FormMetadata> {
        if !self.is_mega {
            return None;
        }

        self.species_metadata()
            .forms
            .iter()
            .find(|other| self.is_mega_form_of(other))
            .cloned()
    }

    #[wasm_bindgen(js_name = levelUpLearnset)]
    pub fn level_up_learnset(&self, source: Option<MetadataSource>) -> Option<Vec<LearnsetMoveJs>> {
        Some(
            self.species_form()
                .get_levelup_learnset(source)?
                .all_moves()
                .into_iter()
                .map(LearnsetMoveJs::from)
                .collect(),
        )
    }

    #[wasm_bindgen(js_name = moveMasteryLa)]
    pub fn move_mastery_la(&self) -> Option<Vec<LevelupLearnsetMove>> {
        Some(self.species_form().get_move_mastery_la()?.all_moves())
    }

    #[wasm_bindgen(js_name = plusMovesLza)]
    pub fn plus_moves_lza(&self) -> Option<Vec<LevelupLearnsetMove>> {
        Some(self.species_form().get_plus_moves_lza()?.all_moves())
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Clone, Copy)]
pub struct MegaEvolutionMetadata {
    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = megaForm))]
    pub mega_form: SpeciesForm,
    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = requiredItemId))]
    pub required_item_id: Option<u16>,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Clone)]
pub struct SpeciesMetadata {
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub national_dex: NationalDex,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub experience_growth: ExperienceGrowth,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub forms: &'static [FormMetadata],
}

impl SpeciesMetadata {
    pub const fn get_form(&self, form_index: usize) -> Option<&'static FormMetadata> {
        if form_index < self.forms.len() {
            Some(&self.forms[form_index])
        } else {
            None
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[allow(clippy::missing_const_for_fn)]
impl SpeciesMetadata {
    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn forms(&self) -> Vec<FormMetadata> {
        Vec::from(self.forms)
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter = nationalDex))]
    pub fn national_dex(&self) -> u16 {
        self.national_dex as u16
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = calculateLevel))]
    pub fn calculate_level(&self, exp: u32) -> u8 {
        self.experience_growth.calculate_level(exp)
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter = experienceGrowth))]
    pub fn experience_growth(&self) -> String {
        self.experience_growth.to_string()
    }
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy, Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct SpeciesForm {
    national_dex: NationalDex,
    form_index: u16,
}

impl SpeciesForm {
    pub fn new(national_dex_u16: u16, form_index: u16) -> Result<SpeciesForm> {
        let national_dex = NationalDex::new(national_dex_u16)?;

        if get_species_metadata(national_dex_u16).forms.len() <= form_index as usize {
            return Err(Error::FormIndex {
                national_dex,
                form_index,
            });
        }

        Ok(SpeciesForm {
            national_dex,
            form_index,
        })
    }

    pub const fn base_form(national_dex: NationalDex) -> SpeciesForm {
        SpeciesForm {
            national_dex,
            form_index: 0,
        }
    }

    pub const fn new_valid_ndex(national_dex: NationalDex, form_index: u16) -> Result<SpeciesForm> {
        if super::get_ndex_species_metadata(national_dex).forms.len() <= form_index as usize {
            return Err(Error::FormIndex {
                national_dex,
                form_index,
            });
        }

        Ok(SpeciesForm {
            national_dex,
            form_index,
        })
    }

    /// # Safety
    ///
    /// - `form_index` must be less than the total number of forms for the Pokémon with the given `national_dex` number
    pub const unsafe fn unchecked_form(national_dex: NationalDex, form_index: u16) -> SpeciesForm {
        SpeciesForm {
            national_dex,
            form_index,
        }
    }

    /// # Safety
    ///
    /// - `national_dex` must be greater than zero and at most the maximum National Dex number supported by this version of the library.
    /// - `form_index` must be less than the total number of forms for the Pokémon with the given `national_dex` number
    pub const unsafe fn new_unchecked(national_dex: u16, form_index: u16) -> SpeciesForm {
        SpeciesForm {
            national_dex: NationalDex::assert_valid(national_dex),
            form_index,
        }
    }

    pub const fn assert_new(national_dex: u16, form_index: u16) -> SpeciesForm {
        let national_dex = NationalDex::assert_valid(national_dex);
        if super::get_ndex_species_metadata(national_dex).forms.len() <= form_index as usize {
            panic!("invalid form index for national dex")
        }

        SpeciesForm {
            national_dex,
            form_index,
        }
    }

    pub const fn assert_with_ndex(national_dex: NationalDex, form_index: u16) -> SpeciesForm {
        if super::get_ndex_species_metadata(national_dex).forms.len() <= form_index as usize {
            panic!("invalid form index for national dex")
        }

        SpeciesForm {
            national_dex,
            form_index,
        }
    }

    pub fn get_base_evolution(&self) -> SpeciesForm {
        match self.get_form_metadata().pre_evolution {
            None => *self,
            Some(species_form) => species_form.get_base_evolution(),
        }
    }

    pub fn all_evolutions(&self) -> impl Iterator<Item = SpeciesForm> {
        Evolutions::not_including(*self)
    }

    pub fn and_all_evolutions(&self) -> impl Iterator<Item = SpeciesForm> {
        Evolutions::including(*self)
    }

    pub fn all_preevolutions(&self) -> impl Iterator<Item = SpeciesForm> {
        Preevolutions::not_including(*self)
    }

    pub fn and_all_preevolutions(&self) -> impl Iterator<Item = SpeciesForm> {
        Preevolutions::including(*self)
    }

    pub fn is_or_evolves_into(&self, other: SpeciesForm) -> bool {
        self.and_all_evolutions().any(|v| v == other)
    }

    pub fn is_or_evolves_from(&self, other: SpeciesForm) -> bool {
        self.and_all_preevolutions().any(|v| v == other)
    }

    pub const fn get_ndex(&self) -> NationalDex {
        self.national_dex
    }

    pub const fn get_form_index(&self) -> u16 {
        self.form_index
    }

    pub const fn split(&self) -> (NationalDex, u16) {
        (self.national_dex, self.form_index)
    }

    pub fn get_levelup_learnset(&self, source: Option<MetadataSource>) -> Option<LearnsetReader> {
        levelup_learnset_lookup(self.national_dex as u16, self.form_index, source)
    }

    pub fn get_move_mastery_la(&self) -> Option<LevelupLearnsetReader> {
        move_mastery_la_lookup(self.national_dex as u16, self.form_index)
    }

    pub fn get_plus_moves_lza(&self) -> Option<LevelupLearnsetReader> {
        plus_moves_lza_lookup(self.national_dex as u16, self.form_index)
    }

    pub const fn get_species_metadata(&self) -> &'static SpeciesMetadata {
        super::get_ndex_species_metadata(self.national_dex)
    }

    pub const fn get_form_metadata(&self) -> &'static FormMetadata {
        &self.get_species_metadata().forms[self.form_index as usize]
    }

    pub fn metadata_reader_for_source(
        &self,
        source: MetadataSource,
    ) -> Option<MetadataTableReader> {
        metadata_reader_for(source, self.national_dex as u16, self.form_index)
    }

    pub fn current_metadata_reader(&self) -> MetadataTableReader {
        current_metadata_reader(self.national_dex as u16, self.form_index)
    }

    pub fn get_base_stats_from(&self, source: MetadataSource) -> Option<BaseStats> {
        base_stats_lookup(self.national_dex, self.form_index, source)
    }
}

pub trait HasSpeciesForm {
    fn species_form(&self) -> SpeciesForm;

    fn national_dex(&self) -> NationalDex {
        self.species_form().get_ndex()
    }

    fn form_index(&self) -> u16 {
        self.species_form().get_form_index()
    }
}

pub trait BaseForm {
    fn base_form(&self) -> SpeciesForm;
}

impl BaseForm for NationalDex {
    fn base_form(&self) -> SpeciesForm {
        SpeciesForm::base_form(*self)
    }
}

#[derive(Debug, Default, PartialEq, Eq, Clone)]
pub struct Evolutions {
    queue: Vec<SpeciesForm>,
}

impl Evolutions {
    pub fn including(first: SpeciesForm) -> Self {
        Self { queue: vec![first] }
    }

    pub fn not_including(first: SpeciesForm) -> Self {
        Self {
            queue: first.get_form_metadata().evolutions(),
        }
    }
}

impl Iterator for Evolutions {
    type Item = SpeciesForm;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.queue.pop()?;

        self.queue
            .append(&mut current.get_form_metadata().evolutions());

        Some(current)
    }
}

#[derive(Debug, Default, PartialEq, Eq, Clone)]
pub struct Preevolutions {
    queue: Vec<SpeciesForm>,
}

impl Preevolutions {
    pub fn including(first: SpeciesForm) -> Self {
        Self { queue: vec![first] }
    }

    pub fn not_including(first: SpeciesForm) -> Self {
        Self {
            queue: first
                .get_form_metadata()
                .pre_evolution
                .into_iter()
                .collect(),
        }
    }
}

impl Iterator for Preevolutions {
    type Item = SpeciesForm;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.queue.pop()?;

        if let Some(prevo) = current.get_form_metadata().pre_evolution {
            self.queue.push(prevo);
        }

        Some(current)
    }
}

#[wasm_bindgen]
#[allow(clippy::missing_const_for_fn)]
#[cfg(feature = "wasm")]
impl SpeciesForm {
    #[wasm_bindgen(constructor)]
    pub fn new_js(national_dex: u16, form_index: u16) -> core::result::Result<Self, JsValue> {
        Self::new(national_dex, form_index).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter = nationalDex))]
    pub fn get_ndex_wasm(&self) -> u16 {
        self.national_dex as u16
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter = formIndex))]
    pub fn get_form_index_wasm(&self) -> u16 {
        self.form_index
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = getSpeciesMetadata))]
    pub fn get_species_metadata_js(&self) -> SpeciesMetadata {
        self.get_species_metadata().clone()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = getMetadata))]
    pub fn get_form_metadata_js(&self) -> FormMetadata {
        self.get_form_metadata().clone()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = tryNew))]
    pub fn try_new(national_dex: u16, form_index: u16) -> Option<Self> {
        Self::new(national_dex, form_index).ok()
    }
}

#[cfg(feature = "randomize")]
use crate::species::GetSpeciesMetadata;

#[cfg(feature = "randomize")]
impl Randomize for SpeciesForm {
    fn randomized<R: rand::Rng>(rng: &mut R) -> Self {
        let national_dex = NationalDex::randomized(rng);
        println!("randomized ndex: {}", national_dex);
        let form_count = national_dex.get_species_metadata().forms().len();
        let form_index = rng.random_range(0..form_count) as u16;
        println!("randomized form: {}", form_index);

        Self {
            national_dex,
            form_index,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::species::ExperienceGrowth;

    #[test]
    fn slow_level_expected() {
        assert_eq!(ExperienceGrowth::Slow.get_min_exp_for_level(1), 0);
        assert_eq!(ExperienceGrowth::Slow.get_min_exp_for_level(63), 312558);
        assert_eq!(ExperienceGrowth::Slow.calculate_level(317341), 63);
    }
}

#[cfg(test)]
mod test {
    use pkm_rs_types::NationalDex;
    use strum::IntoEnumIterator;

    use crate::species::{ExperienceGrowth, SpeciesForm};

    const ROGGENROLA: SpeciesForm = SpeciesForm::base_form(NationalDex::Roggenrola);
    const BOLDORE: SpeciesForm = SpeciesForm::base_form(NationalDex::Boldore);
    const GIGALITH: SpeciesForm = SpeciesForm::base_form(NationalDex::Gigalith);

    #[test]
    fn evolution_relationships() {
        assert!(BOLDORE.is_or_evolves_into(BOLDORE));
        assert!(ROGGENROLA.is_or_evolves_into(BOLDORE));
        assert!(!BOLDORE.is_or_evolves_into(ROGGENROLA));
        assert!(!GIGALITH.is_or_evolves_into(ROGGENROLA));
        assert!(ROGGENROLA.is_or_evolves_into(GIGALITH));

        assert!(BOLDORE.is_or_evolves_from(BOLDORE));
        assert!(!ROGGENROLA.is_or_evolves_from(BOLDORE));
        assert!(BOLDORE.is_or_evolves_from(ROGGENROLA));
        assert!(GIGALITH.is_or_evolves_from(ROGGENROLA));
        assert!(!ROGGENROLA.is_or_evolves_from(GIGALITH));
    }

    #[test]
    fn thresholds_match() {
        for exp_group in ExperienceGrowth::iter() {
            let thresholds = exp_group.get_thresholds();
            for level in 1..=100 {
                println!("{exp_group}: level {level}",);
                let min_exp = exp_group.get_min_exp_for_level(level);
                assert_eq!(
                    min_exp,
                    thresholds[level as usize - 1],
                    "{exp_group}: level {level} exp required: {min_exp}"
                );
            }
        }
    }
}
