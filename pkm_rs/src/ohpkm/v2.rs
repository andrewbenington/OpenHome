use super::v2_sections::{
    CobblemonData, GameboyData, Gen45Data, Gen67Data, LearnedMoves, LegendsArceusData,
    LegendsZaData, MainDataV2, MonTags, MostRecentSave, Notes, PastHandlerDataV2, PluginData,
    SV_BASE_TM_BYTES_EXCLUDE_UNUSED, ScarletVioletData, SwordShieldData,
};
use crate::convert_strategy::{
    PidGenerationParameters, PidInitialization, PidModificationStrategy,
};
use crate::gen9_lza::{LZA_BASE_TM_BYTES, LZA_DLC_TM_BYTES, PlusMoveFlags};
use crate::ohpkm::OhpkmConvert;
#[allow(deprecated)]
use crate::ohpkm::deprecated::PastHandlerDataV1;
use crate::ohpkm::extra_form::ExtraFormIndex;
use crate::ohpkm::id::OpenHomeId;
use crate::ohpkm::issues::OhpkmIssue;
use crate::ohpkm::v1::OhpkmV1;
use crate::ohpkm::v2_sections::UnknownHandlerSave;
use crate::ohpkm::v2_sections::pkm_bytes::{OriginalBackup, StoredPkmBytes};
use crate::result::{Error, Result};
use crate::rom_hacks::cobblemon::conversion::ball::ball_map::CobblemonBall;
use crate::sectioned_data::{DataSection, SectionTag, SectionedData};
use crate::traits::{HasSpeciesAndForm, IsShiny, PkmBytes};

use num_enum::{IntoPrimitive, TryFromPrimitive};
use pkm_rs_resources::abilities::AbilityIndexBounded;
use pkm_rs_resources::ball::Ball;
use pkm_rs_resources::moves::{MoveIndex, MoveSlot, MoveSlots, la_tutor, lza_tm, sv_tm, swsh_tr};
use pkm_rs_resources::natures::{NatureIndex, WithNature};
use pkm_rs_resources::ribbons::{CobblemonRibbon, ModernRibbon, OpenHomeRibbon, OpenHomeRibbonSet};
use pkm_rs_resources::species::SpeciesForm;
use pkm_rs_resources::species::SpeciesMetadata;
use pkm_rs_types::Dvs;
use pkm_rs_types::strings::SizedUtf16String;
use pkm_rs_types::{
    AbilityNumber, BinaryGender, ContestStats, FlagSet, Gender, Geolocations, HyperTraining, Ivs,
    Language, MarkingsSixShapesColors, NationalDex, OriginGame, PkmType, PokeDate, Pokerus,
    ShinyLeaves, Stats8, Stats16Le, StatsPreSplit, TeraType, TrainerData, TrainerMemory,
};
use serde::Serialize;
use std::num::NonZeroU64;
use strum_macros::Display;

#[cfg(feature = "wasm")]
use arrayref::array_ref;
#[cfg(feature = "wasm")]
use pkm_rs_resources::abilities::AbilityIndexWasm;
#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
#[cfg(feature = "wasm")]
use pkm_rs_types::{JsResult, TryIntoTs, TsResult};
#[cfg(feature = "wasm")]
use tsify::Ts;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
use crate::gen9_sv;
#[cfg(feature = "wasm")]
use crate::ohpkm::v2_sections::{MonTag, pkm_bytes};

const MAGIC_NUMBER: u32 = 0x57575757;
const CURRENT_VERSION: u16 = 2;

#[cfg(feature = "wasm")]
fn parse_display_color_to_rgb(value: &str) -> Option<[u8; 3]> {
    let trimmed = value.trim();

    if let Some(hex) = trimmed.strip_prefix('#') {
        let parse_hex = |s: &str| u8::from_str_radix(s, 16).ok();

        return match hex.len() {
            3 => {
                let mut chars = hex.chars();
                let r = chars.next()?;
                let g = chars.next()?;
                let b = chars.next()?;
                let rr = parse_hex(&format!("{r}{r}"))?;
                let gg = parse_hex(&format!("{g}{g}"))?;
                let bb = parse_hex(&format!("{b}{b}"))?;
                Some([rr, gg, bb])
            }
            6 | 8 => {
                let r = parse_hex(&hex[0..2])?;
                let g = parse_hex(&hex[2..4])?;
                let b = parse_hex(&hex[4..6])?;
                Some([r, g, b])
            }
            _ => None,
        };
    }

    if (trimmed.starts_with("rgb(") || trimmed.starts_with("rgba(")) && trimmed.ends_with(')') {
        let body = trimmed.split_once('(')?.1.strip_suffix(')')?;
        let parts: Vec<&str> = body.split(',').map(str::trim).collect();
        if parts.len() < 3 {
            return None;
        }

        let parse_component = |part: &str| {
            let component = part.parse::<f32>().ok()?;
            if !(0.0..=255.0).contains(&component) {
                return None;
            }
            Some(component.round() as u8)
        };

        let r = parse_component(parts[0])?;
        let g = parse_component(parts[1])?;
        let b = parse_component(parts[2])?;
        return Some([r, g, b]);
    }

    None
}

#[cfg(feature = "wasm")]
fn rgb_to_display_color(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Display, IntoPrimitive, TryFromPrimitive)]
#[repr(u16)]
pub enum OhpkmSectionTag {
    MainData = 0x00,
    GameboyData = 0x01,
    Gen45Data = 0x02,
    Gen67Data = 0x03,
    SwordShield = 0x04,
    BdspTmFlags = 0x05,
    LegendsArceus = 0x06,
    ScarletViolet = 0x07,
    LegendsZa = 0x11,
    Cobblemon = 0x12,
    PluginData = 0x09,
    Notes = 0x0A,
    MostRecentSave = 0x0B,
    Tag = 0x0C,
    OriginalBackup = 0x0D,
    //  UNUSED:  0x0E,
    PastHandlerV2 = 0x0F,
    LearnedMoves = 0x10,

    // deprecated, but can't mark it as such without warnings
    PastHandlerV1 = 0x08,
}

impl OhpkmSectionTag {
    // The minimum guaranteed size of the section's data after being serialized to bytes. This number should never increase,
    // because that would break the ability to read older OHPKM files. If new fields are added to a section, they should be added
    // after the existing fields, and the new fields should be either optional or default to a specific value. If neither of these
    // options work, then the existing section should be deprecated and a new one (e.g. "PluginDataV2") should be used. The old
    // section's code should be preserved to allow for reading old files. Any files with deprecated sections should convert them
    // to current versions when read, so that the next time they are written they don't have deprecated sections anymore.
    pub const fn min_size(&self) -> usize {
        match *self {
            Self::MainData => 305,
            Self::GameboyData => 13,
            Self::Gen45Data => 5,
            Self::Gen67Data => 33,
            Self::SwordShield => 20,
            Self::BdspTmFlags => 14,
            Self::LegendsArceus => 44,
            Self::ScarletViolet => 37,
            Self::LegendsZa => 83,
            Self::Cobblemon => 0, // TODO: update
            Self::PastHandlerV2 => 40,
            Self::PluginData => 0,
            Self::Notes => 0,
            Self::MostRecentSave => 31,
            Self::Tag => 0,
            Self::OriginalBackup => 2, // Size of the tag
            Self::LearnedMoves => 2,   // Size of length field

            #[allow(deprecated)]
            Self::PastHandlerV1 => 39,
        }
    }
}

impl SectionTag for OhpkmSectionTag {
    fn from_index(index: u16) -> Option<Self> {
        Self::try_from(index).ok()
    }

    fn min_size(&self) -> usize {
        self.min_size()
    }

    fn index(&self) -> u16 {
        *self as u16
    }
}

#[derive(Default, Debug, Clone, Serialize)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = OhpkmWasm))]
pub struct OhpkmV2 {
    main_data: MainDataV2,
    gameboy_data: Option<GameboyData>,
    gen45_data: Option<Gen45Data>,
    gen67_data: Option<Gen67Data>,
    swsh_data: Option<SwordShieldData>,
    la_data: Option<LegendsArceusData>,
    sv_data: Option<ScarletVioletData>,
    lza_data: Option<LegendsZaData>,
    cblmn_data: Option<CobblemonData>,
    handler_data: Vec<PastHandlerDataV2>,
    learned_moves: Option<LearnedMoves>,
    plugin_data: Option<PluginData>,
    notes: Option<Notes>,
    most_recent_save: Option<MostRecentSave>,
    #[cfg_attr(feature = "randomize", randomize(skip))]
    tags: Option<MonTags>,
    #[cfg_attr(feature = "randomize", randomize(skip))]
    #[serde(skip)]
    original_data: Option<OriginalBackup>,
}

type DataUpdated = bool;

impl OhpkmV2 {
    pub fn convert_without_backup<PKM: OhpkmConvert>(other: &PKM) -> Self {
        let mut ohpkm = Self {
            main_data: other.to_main_data(),
            gen67_data: other.to_gen_67_data(),
            swsh_data: other.to_swsh_data(),
            la_data: other.to_la_data(),
            sv_data: other.to_sv_data(),
            lza_data: other.to_lza_data(),
            learned_moves: other.to_learned_moves(),
            gameboy_data: None,
            gen45_data: None,
            handler_data: Vec::new(),
            plugin_data: other.to_plugin_data(),
            cblmn_data: other.to_cobblemon_data(),
            notes: None,
            most_recent_save: None,
            tags: None,
            original_data: None,
        };

        ohpkm.regenerate_openhome_id();
        ohpkm.sync_learned_moves();

        ohpkm
    }

    pub fn convert_with_backup<PKM: OhpkmConvert>(
        other: &PKM,
        original_bytes: &[u8],
    ) -> Result<Self> {
        let mut ohpkm = Self::convert_without_backup(other);
        let stored_bytes = PKM::bytes_to_stored(original_bytes)?;
        ohpkm.set_original_data_bytes(stored_bytes);

        Ok(ohpkm)
    }

    pub const fn openhome_id(&self) -> OpenHomeId {
        self.main_data.openhome_id
    }

    pub fn regenerate_openhome_id(&mut self) {
        self.main_data.openhome_id = OpenHomeId::new(
            self.species_and_form().get_ndex(),
            self.trainer_id(),
            self.secret_id(),
            self.personality_value(),
        );
    }

    pub fn gen_345_id(&self, strategy: &PidModificationStrategy) -> String {
        let base_mon = self.main_data.species_and_form.get_base_evolution();
        let gen3_compatible_pid =
            crate::convert_strategy::generate_pk3_compatible_pid(&self.into(), strategy);
        format!(
            "{:04}-{:04x}{:04x}-{:08x}",
            base_mon.get_ndex(),
            self.trainer_id(),
            self.secret_id(),
            gen3_compatible_pid
        )
    }

    pub const fn personality_value(&self) -> u32 {
        self.main_data.personality_value
    }

    pub const fn set_personality_value(&mut self, v: u32) {
        self.main_data.personality_value = v;
    }

    pub const fn encryption_constant(&self) -> u32 {
        self.main_data.encryption_constant
    }

    pub const fn set_encryption_constant(&mut self, v: u32) {
        self.main_data.encryption_constant = v;
    }

    pub const fn species_and_form(&self) -> SpeciesForm {
        self.main_data.species_and_form
    }

    pub const fn set_species_and_form(&mut self, v: &SpeciesForm) {
        self.main_data.species_and_form = *v;
    }

    pub const fn held_item_index(&self) -> u16 {
        self.main_data.held_item_index
    }

    pub const fn set_held_item_index(&mut self, v: u16) {
        self.main_data.held_item_index = v;
    }

    pub const fn trainer_id(&self) -> u16 {
        self.main_data.trainer_id
    }

    pub const fn set_trainer_id(&mut self, v: u16) {
        self.main_data.trainer_id = v;
    }

    pub const fn secret_id(&self) -> u16 {
        self.main_data.secret_id
    }

    pub const fn set_secret_id(&mut self, v: u16) {
        self.main_data.secret_id = v;
    }

    pub const fn exp(&self) -> u32 {
        self.main_data.exp
    }

    pub const fn set_exp(&mut self, v: u32) {
        self.main_data.exp = v;
    }

    pub const fn ability_index(&self) -> AbilityIndexBounded {
        self.main_data.ability_index
    }

    pub const fn set_ability_index(&mut self, v: &AbilityIndexBounded) -> Result<()> {
        self.main_data.ability_index = *v;
        Ok(())
    }

    pub const fn ability_num(&self) -> AbilityNumber {
        self.main_data.ability_num
    }

    pub const fn set_ability_num(&mut self, v: AbilityNumber) {
        self.main_data.ability_num = v;
    }

    pub const fn favorite(&self) -> bool {
        self.main_data.favorite
    }

    pub const fn set_favorite(&mut self, v: bool) {
        self.main_data.favorite = v;
    }

    pub const fn is_shadow(&self) -> bool {
        self.main_data.is_shadow
    }

    pub const fn set_is_shadow(&mut self, v: bool) {
        self.main_data.is_shadow = v;
    }

    pub const fn markings(&self) -> MarkingsSixShapesColors {
        self.main_data.markings
    }

    pub const fn set_markings(&mut self, v: &MarkingsSixShapesColors) {
        self.main_data.markings = *v;
    }

    pub const fn nature(&self) -> NatureIndex {
        self.main_data.nature
    }

    pub const fn set_nature(&mut self, v: &NatureIndex) {
        self.main_data.nature = *v;
    }

    pub fn mint_nature(&self) -> NatureIndex {
        self.main_data.mint_nature.unwrap_or(self.main_data.nature)
    }

    pub fn set_mint_nature(&mut self, v: &NatureIndex) {
        self.main_data.mint_nature = if *v != self.nature() { Some(*v) } else { None };
    }

    pub const fn is_fateful_encounter(&self) -> bool {
        self.main_data.is_fateful_encounter
    }

    pub const fn set_is_fateful_encounter(&mut self, v: bool) {
        self.main_data.is_fateful_encounter = v;
    }

    pub const fn gender(&self) -> Gender {
        self.main_data.gender
    }

    pub const fn set_gender(&mut self, v: Gender) {
        self.main_data.gender = v;
    }

    pub const fn evs(&self) -> Stats8 {
        self.main_data.evs
    }

    pub const fn set_evs(&mut self, v: &Stats8) {
        self.main_data.evs = *v;
    }

    pub const fn contest(&self) -> ContestStats {
        self.main_data.contest
    }

    pub const fn set_contest(&mut self, v: &ContestStats) {
        self.main_data.contest = *v;
    }

    pub const fn pokerus(&self) -> Pokerus {
        self.main_data.pokerus
    }

    pub const fn set_pokerus(&mut self, v: Pokerus) {
        self.main_data.pokerus = v;
    }

    pub const fn contest_memory_count(&self) -> u8 {
        self.main_data.contest_memory_count
    }

    pub const fn set_contest_memory_count(&mut self, v: u8) {
        self.main_data.contest_memory_count = v;
    }

    pub const fn battle_memory_count(&self) -> u8 {
        self.main_data.battle_memory_count
    }

    pub const fn set_battle_memory_count(&mut self, v: u8) {
        self.main_data.battle_memory_count = v;
    }

    pub const fn ribbons(&self) -> OpenHomeRibbonSet {
        self.main_data.ribbons
    }

    pub const fn set_ribbons(&mut self, v: OpenHomeRibbonSet) {
        self.main_data.ribbons = v;
    }

    pub const fn sociability(&self) -> u32 {
        self.main_data.sociability
    }

    pub const fn set_sociability(&mut self, v: u32) {
        self.main_data.sociability = v;
    }

    pub const fn height_scalar(&self) -> u8 {
        self.main_data.height_scalar
    }

    pub const fn set_height_scalar(&mut self, v: u8) {
        self.main_data.height_scalar = v;
    }

    pub const fn weight_scalar(&self) -> u8 {
        self.main_data.weight_scalar
    }

    pub const fn set_weight_scalar(&mut self, v: u8) {
        self.main_data.weight_scalar = v;
    }

    pub const fn scale(&self) -> u8 {
        self.main_data.scale
    }

    pub const fn set_scale(&mut self, v: u8) {
        self.main_data.scale = v;
    }

    pub const fn ivs(&self) -> Ivs {
        self.main_data.ivs
    }

    pub const fn set_ivs(&mut self, v: Ivs) {
        self.main_data.ivs = v;
    }

    pub const fn is_egg(&self) -> bool {
        self.main_data.is_egg
    }

    pub const fn set_is_egg(&mut self, v: bool) {
        self.main_data.is_egg = v;
    }

    pub const fn is_nicknamed(&self) -> bool {
        self.main_data.is_nicknamed
    }

    pub const fn set_is_nicknamed(&mut self, v: bool) {
        self.main_data.is_nicknamed = v;
    }

    pub const fn handler_language(&self) -> Option<Language> {
        self.main_data.handler_language
    }

    pub const fn set_handler_language(&mut self, v: Option<Language>) {
        self.main_data.handler_language = v;
    }

    pub const fn is_current_handler(&self) -> bool {
        self.main_data.is_current_handler
    }

    pub const fn set_is_current_handler(&mut self, v: bool) {
        self.main_data.is_current_handler = v;
    }

    pub const fn handler_id(&self) -> u16 {
        self.main_data.handler_id
    }

    pub const fn set_handler_id(&mut self, v: u16) {
        self.main_data.handler_id = v;
    }

    pub const fn handler_friendship(&self) -> u8 {
        self.main_data.handler_friendship
    }

    pub const fn set_handler_friendship(&mut self, v: u8) {
        self.main_data.handler_friendship = v;
    }

    pub const fn handler_memory(&self) -> TrainerMemory {
        self.main_data.handler_memory
    }

    pub const fn set_handler_memory(&mut self, v: &TrainerMemory) {
        self.main_data.handler_memory = *v;
    }

    pub const fn handler_affection(&self) -> u8 {
        self.main_data.handler_affection
    }

    pub const fn set_handler_affection(&mut self, v: u8) {
        self.main_data.handler_affection = v;
    }

    pub const fn handler_gender(&self) -> BinaryGender {
        self.main_data.handler_gender
    }

    pub const fn set_handler_gender(&mut self, v: BinaryGender) {
        self.main_data.handler_gender = v;
    }

    pub const fn fullness(&self) -> u8 {
        self.main_data.fullness
    }

    pub const fn set_fullness(&mut self, v: u8) {
        self.main_data.fullness = v;
    }

    pub const fn enjoyment(&self) -> u8 {
        self.main_data.enjoyment
    }

    pub const fn set_enjoyment(&mut self, v: u8) {
        self.main_data.enjoyment = v;
    }

    pub const fn game_of_origin(&self) -> OriginGame {
        self.main_data.game_of_origin
    }

    pub const fn set_game_of_origin(&mut self, v: OriginGame) {
        self.main_data.game_of_origin = v;
    }

    pub const fn game_of_origin_battle(&self) -> Option<OriginGame> {
        self.main_data.game_of_origin_battle
    }

    pub const fn set_game_of_origin_battle(&mut self, v: Option<OriginGame>) {
        self.main_data.game_of_origin_battle = v;
    }

    pub const fn console_region(&self) -> u8 {
        self.main_data.console_region
    }

    pub const fn set_console_region(&mut self, v: u8) {
        self.main_data.console_region = v;
    }

    pub const fn language(&self) -> Language {
        self.main_data.language
    }

    pub const fn set_language(&mut self, v: Language) {
        self.main_data.language = v;
    }

    pub const fn form_argument(&self) -> u32 {
        self.main_data.form_argument
    }

    pub const fn set_form_argument(&mut self, v: u32) {
        self.main_data.form_argument = v;
    }

    pub const fn affixed_ribbon(&self) -> Option<ModernRibbon> {
        self.main_data.affixed_ribbon // TODO: handle CobblemonRibbon
    }

    pub const fn set_affixed_ribbon(&mut self, v: Option<ModernRibbon>) {
        self.main_data.affixed_ribbon = v; // TODO: handle CobblemonRibbon
    }

    pub const fn extra_form_index(&self) -> Option<ExtraFormIndex> {
        self.main_data.extra_form
    }

    pub const fn set_extra_form_index(&mut self, v: Option<ExtraFormIndex>) {
        self.main_data.extra_form = v;
    }

    pub const fn trainer_friendship(&self) -> u8 {
        self.main_data.trainer_friendship
    }

    pub const fn set_trainer_friendship(&mut self, v: u8) {
        self.main_data.trainer_friendship = v;
    }

    pub const fn trainer_memory(&self) -> TrainerMemory {
        self.main_data.trainer_memory
    }

    pub const fn set_trainer_memory(&mut self, v: &TrainerMemory) {
        self.main_data.trainer_memory = *v;
    }

    pub const fn trainer_affection(&self) -> u8 {
        self.main_data.trainer_affection
    }

    pub const fn set_trainer_affection(&mut self, v: u8) {
        self.main_data.trainer_affection = v;
    }

    pub const fn egg_date(&self) -> Option<PokeDate> {
        self.main_data.egg_date
    }

    pub const fn set_egg_date(&mut self, v: Option<PokeDate>) {
        self.main_data.egg_date = v;
    }

    pub const fn met_date(&self) -> PokeDate {
        self.main_data.met_date
    }

    pub const fn set_met_date(&mut self, v: &PokeDate) {
        self.main_data.met_date = *v;
    }

    pub const fn ball(&self) -> Ball {
        self.main_data.ball
    }

    pub const fn set_ball(&mut self, v: Ball) {
        self.main_data.ball = v;
    }

    pub const fn egg_location_index(&self) -> Option<u16> {
        self.main_data.egg_location_index
    }

    pub const fn set_egg_location_index(&mut self, v: Option<u16>) {
        self.main_data.egg_location_index = v;
    }

    pub const fn met_location_index(&self) -> u16 {
        self.main_data.met_location_index
    }

    pub const fn set_met_location_index(&mut self, v: u16) {
        self.main_data.met_location_index = v;
    }

    pub const fn met_level(&self) -> u8 {
        self.main_data.met_level
    }

    pub const fn set_met_level(&mut self, v: u8) {
        self.main_data.met_level = v;
    }

    pub const fn hyper_training(&self) -> HyperTraining {
        self.main_data.hyper_training
    }

    pub const fn set_hyper_training(&mut self, v: &HyperTraining) {
        self.main_data.hyper_training = *v;
    }

    pub const fn trainer_gender(&self) -> BinaryGender {
        self.main_data.trainer_gender
    }

    pub const fn set_trainer_gender(&mut self, v: BinaryGender) {
        self.main_data.trainer_gender = v;
    }

    pub const fn obedience_level(&self) -> u8 {
        self.main_data.obedience_level
    }

    pub const fn set_obedience_level(&mut self, v: u8) {
        self.main_data.obedience_level = v;
    }

    pub const fn nickname(&self) -> SizedUtf16String<26> {
        self.main_data.nickname
    }

    pub const fn set_nickname(&mut self, value: SizedUtf16String<26>) {
        self.main_data.nickname = value;
    }

    pub const fn trainer_name(&self) -> SizedUtf16String<26> {
        self.main_data.trainer_name
    }

    pub const fn set_trainer_name(&mut self, value: SizedUtf16String<26>) {
        self.main_data.trainer_name = value;
    }

    pub const fn handler_name(&self) -> SizedUtf16String<26> {
        self.main_data.handler_name
    }

    pub const fn set_handler_name(&mut self, value: SizedUtf16String<26>) {
        self.main_data.handler_name = value;
    }

    pub const fn moves(&self) -> MoveSlots {
        self.main_data.moves
    }

    pub const fn set_moves(&mut self, value: MoveSlots) {
        self.main_data.moves = value;
    }

    pub const fn relearn_moves(&self) -> [MoveSlot; 4] {
        self.main_data.relearn_moves
    }

    pub const fn set_relearn_moves(&mut self, value: [MoveSlot; 4]) {
        self.main_data.relearn_moves = value;
    }

    pub fn get_learned_moves(&self) -> Vec<MoveIndex> {
        self.learned_moves
            .as_ref()
            .map(|moves| moves.all_ordered())
            .unwrap_or_default()
    }

    pub const fn home_tracker(&self) -> Option<u64> {
        self.main_data.home_tracker
    }

    pub const fn set_home_tracker(&mut self, tracker: Option<u64>) {
        self.main_data.home_tracker = tracker
    }

    pub fn add_modern_ribbons(&mut self, ribbon_indices: Vec<usize>) {
        ribbon_indices
            .into_iter()
            .filter_map(ModernRibbon::from_index)
            .map(OpenHomeRibbon::Mod)
            .for_each(|r| self.main_data.ribbons.add_ribbon(r));
    }

    pub fn add_gen3_ribbons(&mut self, ribbon_indices: Vec<usize>) {
        use pkm_rs_resources::ribbons::DsGen3Ribbon;

        ribbon_indices
            .into_iter()
            .map(DsGen3Ribbon::from_index)
            .map(DsGen3Ribbon::to_openhome)
            .for_each(|r| self.main_data.ribbons.add_ribbon(r));
    }

    pub fn add_cobblemon_ribbons(&mut self, ribbon_indices: Vec<usize>) {
        ribbon_indices
            .into_iter()
            .map(CobblemonRibbon::from_index)
            .map(CobblemonRibbon::to_openhome)
            .for_each(|r| self.main_data.ribbons.add_ribbon(r));
    }

    // Species/Form metadata

    pub fn type1(&self) -> PkmType {
        self.get_form_metadata().type_1()
    }

    pub fn type2(&self) -> Option<PkmType> {
        self.get_form_metadata().type_2()
    }

    // Plugins

    pub fn plugin_origin(&self) -> Option<String> {
        Some(self.plugin_data.clone()?.plugin_origin)
    }

    pub fn set_plugin_origin(&mut self, value: Option<String>) {
        match value {
            Some(plugin_origin) => {
                self.plugin_data.get_or_insert_default().plugin_origin = plugin_origin
            }
            None => self.plugin_data = None,
        }
    }

    // Game Boy

    pub fn dvs(&self) -> Dvs {
        match self.gameboy_data {
            Some(data) => data.dvs,
            None => GameboyData::from_main_data(&self.main_data).dvs,
        }
    }

    pub fn met_time_of_day(&self) -> Option<u8> {
        Some(self.gameboy_data?.met_time_of_day)
    }

    pub fn evs_g12(&self) -> Option<StatsPreSplit> {
        Some(self.gameboy_data?.evs_g12)
    }

    pub const fn update_evs_g12(&mut self, value: StatsPreSplit) {
        if let Some(gameboy_data) = &mut self.gameboy_data {
            gameboy_data.evs_g12 = value
        }
    }

    pub const fn set_gameboy_data(
        &mut self,
        dvs: Dvs,
        met_time_of_day: u8,
        evs_g12: StatsPreSplit,
    ) {
        self.gameboy_data = Some(GameboyData {
            dvs,
            met_time_of_day,
            evs_g12,
        })
    }

    // Gen 4/5

    pub fn encounter_type(&self) -> Option<u8> {
        Some(self.gen45_data?.encounter_type)
    }

    pub fn set_encounter_type(&mut self, value: Option<u8>) {
        match value {
            Some(encounter_type) => {
                self.gen45_data.get_or_insert_default().encounter_type = encounter_type
            }
            None => {
                if let Some(gen45_data) = &mut self.gen45_data {
                    gen45_data.encounter_type = 0
                }
            }
        }
    }

    pub fn performance(&self) -> Option<u8> {
        Some(self.gen45_data?.performance)
    }

    pub fn set_performance(&mut self, value: Option<u8>) {
        match value {
            Some(performance) => self.gen45_data.get_or_insert_default().performance = performance,
            None => {
                if let Some(gen45_data) = &mut self.gen45_data {
                    gen45_data.performance = 0
                }
            }
        }
    }

    pub fn shiny_leaves(&self) -> Option<ShinyLeaves> {
        Some(self.gen45_data?.shiny_leaves)
    }

    pub fn set_shiny_leaves(&mut self, value: Option<ShinyLeaves>) {
        match value {
            Some(shiny_leaves) => {
                self.gen45_data.get_or_insert_default().shiny_leaves = shiny_leaves
            }
            None => {
                if let Some(gen45_data) = &mut self.gen45_data {
                    gen45_data.shiny_leaves = ShinyLeaves::default()
                }
            }
        }
    }

    pub fn poke_star_fame(&self) -> Option<u8> {
        Some(self.gen45_data?.poke_star_fame)
    }

    pub fn set_poke_star_fame(&mut self, value: Option<u8>) {
        match value {
            Some(poke_star_fame) => {
                self.gen45_data.get_or_insert_default().poke_star_fame = poke_star_fame
            }
            None => {
                if let Some(gen45_data) = &mut self.gen45_data {
                    gen45_data.poke_star_fame = 0
                }
            }
        }
    }

    pub fn is_ns_pokemon(&self) -> Option<bool> {
        Some(self.gen45_data?.is_ns_pokemon)
    }

    pub fn set_is_ns_pokemon(&mut self, value: Option<bool>) {
        match value {
            Some(is_ns_pokemon) => {
                self.gen45_data.get_or_insert_default().is_ns_pokemon = is_ns_pokemon
            }
            None => {
                if let Some(gen45_data) = &mut self.gen45_data {
                    gen45_data.is_ns_pokemon = false
                }
            }
        }
    }

    // Gen 6/7

    pub fn training_bag_hits(&self) -> Option<u8> {
        Some(self.gen67_data?.training_bag_hits)
    }

    pub fn set_training_bag_hits(&mut self, value: Option<u8>) {
        match value {
            Some(training_bag_hits) => {
                self.gen67_data.get_or_insert_default().training_bag_hits = training_bag_hits
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.training_bag_hits = 0
                }
            }
        }
    }

    pub fn training_bag(&self) -> Option<u8> {
        Some(self.gen67_data?.training_bag)
    }

    pub fn set_training_bag(&mut self, value: Option<u8>) {
        match value {
            Some(training_bag) => {
                self.gen67_data.get_or_insert_default().training_bag = training_bag
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.training_bag = 0
                }
            }
        }
    }

    pub fn super_training_flags(&self) -> Option<u32> {
        Some(self.gen67_data?.super_training_flags)
    }

    pub fn set_super_training_flags(&mut self, value: Option<u32>) {
        match value {
            Some(super_training_flags) => {
                self.gen67_data.get_or_insert_default().super_training_flags = super_training_flags
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.super_training_flags = 0
                }
            }
        }
    }

    pub fn super_training_dist_flags(&self) -> Option<u8> {
        Some(self.gen67_data?.super_training_dist_flags)
    }

    pub fn set_super_training_dist_flags(&mut self, value: Option<u8>) {
        match value {
            Some(super_training_dist_flags) => {
                self.gen67_data
                    .get_or_insert_default()
                    .super_training_dist_flags = super_training_dist_flags
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.super_training_dist_flags = 0
                }
            }
        }
    }

    pub fn secret_super_training_unlocked(&self) -> Option<bool> {
        Some(self.gen67_data?.secret_super_training_unlocked)
    }

    pub fn set_secret_super_training_unlocked(&mut self, value: Option<bool>) {
        match value {
            Some(secret_super_training_unlocked) => {
                self.gen67_data
                    .get_or_insert_default()
                    .secret_super_training_unlocked = secret_super_training_unlocked
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.secret_super_training_unlocked = false
                }
            }
        }
    }

    pub fn secret_super_training_complete(&self) -> Option<bool> {
        Some(self.gen67_data?.secret_super_training_complete)
    }

    pub fn set_secret_super_training_complete(&mut self, value: Option<bool>) {
        match value {
            Some(secret_super_training_complete) => {
                self.gen67_data
                    .get_or_insert_default()
                    .secret_super_training_complete = secret_super_training_complete
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.secret_super_training_complete = false
                }
            }
        }
    }

    pub fn country(&self) -> Option<u8> {
        Some(self.gen67_data?.country)
    }

    pub fn set_country(&mut self, value: Option<u8>) {
        match value {
            Some(country) => self.gen67_data.get_or_insert_default().country = country,
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.country = 0
                }
            }
        }
    }

    pub fn region(&self) -> Option<u8> {
        Some(self.gen67_data?.region)
    }

    pub fn set_region(&mut self, value: Option<u8>) {
        match value {
            Some(region) => self.gen67_data.get_or_insert_default().region = region,
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.region = 0
                }
            }
        }
    }

    pub fn geolocations(&self) -> Option<Geolocations> {
        Some(self.gen67_data?.geolocations)
    }

    pub fn set_geolocations(&mut self, value: Option<Geolocations>) {
        match value {
            Some(geolocations) => {
                self.gen67_data.get_or_insert_default().geolocations = geolocations
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.geolocations = Geolocations::default()
                }
            }
        }
    }

    pub fn resort_event_status(&self) -> Option<u8> {
        Some(self.gen67_data?.resort_event_status)
    }

    pub fn set_resort_event_status(&mut self, value: Option<u8>) {
        match value {
            Some(resort_event_status) => {
                self.gen67_data.get_or_insert_default().resort_event_status = resort_event_status
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.resort_event_status = 0
                }
            }
        }
    }

    pub fn avs(&self) -> Option<Stats16Le> {
        Some(self.gen67_data?.avs)
    }

    pub fn set_avs(&mut self, value: Option<Stats16Le>) {
        match value {
            Some(avs) => self.gen67_data.get_or_insert_default().avs = avs,
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.avs = Stats16Le::default()
                }
            }
        }
    }

    // Sword/Shield

    pub fn can_gigantamax(&self) -> Option<bool> {
        Some(self.swsh_data?.can_gigantamax)
    }

    pub fn set_can_gigantamax(&mut self, value: Option<bool>) {
        match value {
            Some(can_gigantamax) => {
                self.swsh_data.get_or_insert_default().can_gigantamax = can_gigantamax
            }
            None => {
                if let Some(swsh_data) = &mut self.swsh_data {
                    swsh_data.can_gigantamax = false
                }
            }
        }
    }

    pub fn dynamax_level(&self) -> Option<u8> {
        Some(self.swsh_data?.dynamax_level)
    }

    pub fn set_dynamax_level(&mut self, value: Option<u8>) {
        match value {
            Some(dynamax_level) => {
                self.swsh_data.get_or_insert_default().dynamax_level = dynamax_level
            }
            None => {
                if let Some(swsh_data) = &mut self.swsh_data {
                    swsh_data.dynamax_level = 0
                }
            }
        }
    }

    pub fn palma(&self) -> Option<u32> {
        Some(self.swsh_data?.palma)
    }

    pub fn set_palma(&mut self, value: Option<u32>) {
        match value {
            Some(palma) => self.swsh_data.get_or_insert_default().palma = palma,
            None => {
                if let Some(swsh_data) = &mut self.swsh_data {
                    swsh_data.palma = 0
                }
            }
        }
    }

    pub fn tr_flags_swsh(&self) -> Option<Vec<u8>> {
        Some(self.swsh_data?.tr_flags.to_vec())
    }

    pub fn set_tr_flags_swsh(&mut self, value: Option<Vec<u8>>) {
        match value {
            Some(tr_flags) => self.swsh_data.get_or_insert_default().tr_flags[0..tr_flags.len()]
                .copy_from_slice(&tr_flags),
            None => {
                if let Some(swsh_data) = &mut self.swsh_data {
                    swsh_data.tr_flags = [0u8; 14]
                }
            }
        }
    }

    // Legends Arceus

    pub fn gvs(&self) -> Option<Stats8> {
        Some(self.la_data?.gvs)
    }

    pub fn set_gvs(&mut self, value: Option<Stats8>) {
        match value {
            Some(gvs) => self.la_data.get_or_insert_default().gvs = gvs,
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.gvs = Stats8::default()
                }
            }
        }
    }

    pub fn alpha_move(&self) -> MoveSlot {
        self.la_data.unwrap_or_default().alpha_move
    }

    pub fn set_alpha_move(&mut self, value: MoveSlot) {
        self.la_data.get_or_insert_default().alpha_move = value
    }

    pub fn move_flags_la(&self) -> Option<Vec<u8>> {
        Some(self.la_data?.move_flags.to_bytes().to_vec())
    }

    pub fn set_move_flags_la(&mut self, value: Option<Vec<u8>>) {
        match value {
            Some(move_flags) => {
                let mut new_bytes = [0u8; 14];
                new_bytes.copy_from_slice(&move_flags);
                self.la_data.get_or_insert_default().move_flags =
                    FlagSet::<14>::from_bytes(new_bytes);
            }
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.move_flags = FlagSet::default();
                }
            }
        }
    }

    pub fn tutor_flags_la(&self) -> Option<Vec<u8>> {
        Some(self.la_data?.tutor_flags.to_bytes().to_vec())
    }

    pub fn set_tutor_flags_la(&mut self, value: Option<Vec<u8>>) {
        match value {
            Some(tutor_flags) => {
                let mut new_bytes = [0u8; 8];
                new_bytes.copy_from_slice(&tutor_flags);
                self.la_data.get_or_insert_default().tutor_flags =
                    FlagSet::<8>::from_bytes(new_bytes);
            }
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.tutor_flags = FlagSet::default();
                }
            }
        }
    }

    pub fn master_flags_la(&self) -> Option<FlagSet<8>> {
        Some(self.la_data?.master_flags)
    }

    pub fn set_master_flags_la(&mut self, value: Option<FlagSet<8>>) {
        match value {
            Some(master_flags) => self.la_data.get_or_insert_default().master_flags = master_flags,
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.master_flags = FlagSet::default();
                }
            }
        }
    }

    pub fn is_noble(&self) -> Option<bool> {
        Some(self.la_data?.is_noble)
    }

    pub fn set_is_noble(&mut self, value: Option<bool>) {
        match value {
            Some(is_noble) => self.la_data.get_or_insert_default().is_noble = is_noble,
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.is_noble = false
                }
            }
        }
    }

    pub const fn is_alpha(&self) -> bool {
        self.main_data.is_alpha()
    }

    pub const fn set_is_alpha(&mut self, v: bool) {
        self.main_data.set_is_alpha(v);
    }

    pub fn flag2_la(&self) -> Option<bool> {
        Some(self.la_data?.flag2)
    }

    pub fn set_flag2_la(&mut self, value: Option<bool>) {
        match value {
            Some(flag2_la) => self.la_data.get_or_insert_default().flag2 = flag2_la,
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.flag2 = false
                }
            }
        }
    }

    pub fn unknown_f3(&self) -> Option<u8> {
        Some(self.la_data?.unknown_f3)
    }

    pub fn set_unknown_f3(&mut self, value: Option<u8>) {
        match value {
            Some(unknown_f3) => self.la_data.get_or_insert_default().unknown_f3 = unknown_f3,
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.unknown_f3 = 0
                }
            }
        }
    }

    pub fn unknown_a0(&self) -> Option<u32> {
        Some(self.la_data?.unknown_a0)
    }

    pub fn set_unknown_a0(&mut self, value: Option<u32>) {
        match value {
            Some(unknown_a0) => self.la_data.get_or_insert_default().unknown_a0 = unknown_a0,
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.unknown_a0 = 0
                }
            }
        }
    }

    // Scarlet/Violet

    pub fn tera_type_original(&self) -> TeraType {
        self.sv_data.map(|d| d.tera_type_original).unwrap_or(
            self.species_and_form()
                .get_form_metadata()
                .transferred_tera_type(),
        )
    }

    pub fn tera_type_override(&self) -> Option<TeraType> {
        self.sv_data.and_then(|d| d.tera_type_override)
    }

    pub fn set_tera_type_override(&mut self, value: u8) -> Result<()> {
        self.sv_data
            .get_or_insert(ScarletVioletData::default_generated_tera_type(
                self.main_data.species_and_form,
            ))
            .tera_type_override = TeraType::from_byte_override(value)?;

        Ok(())
    }

    pub fn tm_flags_sv(&self) -> Option<[u8; SV_BASE_TM_BYTES_EXCLUDE_UNUSED]> {
        Some(self.sv_data?.tm_flags.to_bytes())
    }

    pub fn set_tm_flags_sv(&mut self, value: Option<Vec<u8>>) {
        match value {
            Some(tm_flags) => {
                let mut new_bytes = [0u8; SV_BASE_TM_BYTES_EXCLUDE_UNUSED];
                new_bytes.copy_from_slice(&tm_flags);
                self.sv_data.get_or_insert_default().tm_flags =
                    FlagSet::<SV_BASE_TM_BYTES_EXCLUDE_UNUSED>::from_bytes(new_bytes);
            }
            None => {
                if let Some(sv_data) = &mut self.sv_data {
                    sv_data.tm_flags = FlagSet::<SV_BASE_TM_BYTES_EXCLUDE_UNUSED>::default();
                }
            }
        }
    }

    pub fn tm_flags_sv_dlc(&self) -> Option<Vec<u8>> {
        Some(self.sv_data?.tm_flags_dlc.to_bytes().to_vec())
    }

    pub fn set_tm_flags_sv_dlc(&mut self, value: Option<Vec<u8>>) {
        match value {
            Some(tm_flags_dlc) => {
                let mut new_bytes = [0u8; 13];
                new_bytes.copy_from_slice(&tm_flags_dlc);
                self.sv_data.get_or_insert_default().tm_flags_dlc =
                    FlagSet::<13>::from_bytes(new_bytes);
            }
            None => {
                if let Some(sv_data) = &mut self.sv_data {
                    sv_data.tm_flags_dlc = FlagSet::<13>::default();
                }
            }
        }
    }

    // Legends Z-A

    pub fn plus_moves_lza(&self) -> Option<PlusMoveFlags> {
        Some(self.lza_data?.plus_moves)
    }

    pub fn tm_flags_lza_base(&self) -> Option<FlagSet<{ LZA_BASE_TM_BYTES }>> {
        Some(self.lza_data?.tm_flags_base)
    }

    pub fn set_tm_flags_lza_base(&mut self, value: Option<FlagSet<{ LZA_BASE_TM_BYTES }>>) {
        match value {
            Some(flags) => {
                self.lza_data.get_or_insert_default().tm_flags_base = flags;
            }
            None => {
                if let Some(lza_data) = &mut self.lza_data {
                    lza_data.tm_flags_base = FlagSet::default();
                }
            }
        }
    }

    pub fn tm_flags_lza_dlc(&self) -> Option<FlagSet<{ LZA_DLC_TM_BYTES }>> {
        Some(self.lza_data?.tm_flags_dlc)
    }

    pub fn set_tm_flags_lza_dlc(&mut self, value: Option<FlagSet<{ LZA_DLC_TM_BYTES }>>) {
        match value {
            Some(flags) => {
                self.lza_data.get_or_insert_default().tm_flags_dlc = flags;
            }
            None => {
                if let Some(lza_data) = &mut self.lza_data {
                    lza_data.tm_flags_dlc = FlagSet::default();
                }
            }
        }
    }

    // Cobblemon

    pub fn cobblemon_ball(&self) -> Option<CobblemonBall> {
        Some(self.cblmn_data?.cobblemon_ball)
    }

    pub fn set_cobblemon_ball(&mut self, value: Option<CobblemonBall>) {
        match value {
            Some(cobblemon_ball) => {
                self.cblmn_data.get_or_insert_default().cobblemon_ball = cobblemon_ball
            }
            None => {
                if let Some(cblmn_data) = &mut self.cblmn_data {
                    cblmn_data.cobblemon_ball = CobblemonBall::from(self.main_data.ball)
                }
            }
        }
    }

    pub fn cobblemon_is_tradeable(&self) -> bool {
        self.cblmn_data.map(|d| d.is_tradeable).unwrap_or(true)
    }

    pub fn set_cobblemon_is_tradeable(&mut self, value: Option<bool>) {
        match value {
            Some(is_tradeable) => {
                self.cblmn_data.get_or_insert_default().is_tradeable = is_tradeable
            }
            None => {
                // toggle the value if not provided
                if let Some(cblmn_data) = &mut self.cblmn_data {
                    cblmn_data.is_tradeable = !cblmn_data.is_tradeable
                }
            }
        }
    }

    pub fn cobblemon_trainer_is_player(&self) -> bool {
        self.cblmn_data
            .map(|d| d.trainer_is_player)
            .unwrap_or(false)
    }

    pub fn set_cobblemon_trainer_is_player(&mut self, value: Option<bool>) {
        match value {
            Some(trainer_is_player) => {
                self.cblmn_data.get_or_insert_default().trainer_is_player = trainer_is_player
            }
            None => {
                // toggle the value if not provided
                if let Some(cblmn_data) = &mut self.cblmn_data {
                    cblmn_data.trainer_is_player = !cblmn_data.trainer_is_player
                }
            }
        }
    }

    // Past Handlers

    pub fn handlers(&self) -> Vec<PastHandlerDataV2> {
        self.handler_data.clone()
    }

    pub fn matching_unknown_handler(&self, save: &UnknownHandlerSave) -> Option<PastHandlerDataV2> {
        let sized_string = SizedUtf16String::<26>::from(save.get_name());
        self.handler_data
            .iter()
            .find(|h| h.unknown_trainer_data_matches(&sized_string, save.get_gender()))
            .cloned()
    }

    pub fn find_known_handler(
        &mut self,
        tid: u16,
        sid: u16,
        game: OriginGame,
        plugin: Option<String>,
    ) -> Option<PastHandlerDataV2> {
        self.handler_data
            .iter()
            .find(|h| h.known_trainer_data_matches(tid, sid, game, &plugin))
            .cloned()
    }

    pub fn register_handler(
        &mut self,
        handler: TrainerData,
        plugin: Option<String>,
    ) -> DataUpdated {
        if let Some(origin_game) = handler.origin_game
            && let Some(matching_known_record) = self.handler_data.iter_mut().find(|h| {
                h.known_trainer_data_matches(handler.id, handler.secret_id, origin_game, &plugin)
            })
        {
            matching_known_record.update_from(&handler, plugin);

            true
        } else if let Some(matching_unknown_record) = self
            .handler_data
            .iter_mut()
            .find(|h| h.unknown_trainer_data_matches(&handler.name, handler.gender))
        {
            matching_unknown_record.update_from(&handler, plugin);

            true
        } else {
            let mut handler_data = PastHandlerDataV2::from(handler);
            handler_data.origin_plugin = plugin;
            self.handler_data.push(handler_data);

            false
        }
    }

    // Other metadata

    pub fn notes(&self) -> Option<String> {
        Some(self.notes.clone()?.0)
    }

    pub fn set_notes(&mut self, value: Option<String>) {
        match value {
            Some(notes) => self.notes = Some(Notes(notes)),
            None => self.notes = None,
        }
    }

    pub fn most_recent_save(&self) -> Option<MostRecentSave> {
        self.most_recent_save.clone()
    }

    pub const fn get_started_tracking_seconds(&self) -> Option<NonZeroU64> {
        self.main_data.started_tracking_seconds
    }

    pub const fn set_started_tracking_if_missing(
        &mut self,
        started_tracking_seconds: Option<NonZeroU64>,
    ) {
        self.main_data
            .with_timestamp_if_missing(started_tracking_seconds);
    }

    pub fn original_data_bytes(&self) -> Option<StoredPkmBytes> {
        self.original_data
            .as_ref()
            .map(|data| data.tagged_bytes().to_owned())
    }

    pub fn set_original_data_bytes(&mut self, original_bytes: StoredPkmBytes) {
        self.original_data = Some(OriginalBackup::new(original_bytes));
    }

    // Calculated

    pub fn is_shiny(&self) -> bool {
        self.main_data.is_shiny()
    }

    pub fn is_square_shiny(&self) -> bool {
        self.main_data.is_square_shiny()
    }

    // Helpers

    pub fn trade_to_save(&mut self, game: OriginGame) {
        if game.is_gameboy() && self.gameboy_data.is_none() {
            self.gameboy_data = Some(GameboyData::from_main_data(&self.main_data));
        }
    }

    pub fn set_recent_save(
        &mut self,
        game: OriginGame,
        trainer_id: u16,
        secret_id: u16,
        trainer_name: String,
        save_path: String,
    ) {
        self.most_recent_save = Some(MostRecentSave {
            trainer_id,
            secret_id,
            game,
            trainer_name: trainer_name.into(),
            file_path: save_path,
        })
    }

    pub fn get_present_sections(&self) -> Vec<String> {
        self.to_sectioned_data()
            .all_section_tags()
            .iter()
            .map(|t| t.to_string())
            .collect()
    }

    #[cfg(feature = "wasm")]
    pub fn get_xor_checksum(&self) -> u64 {
        crate::checksum::checksum_u64_le(&self.to_bytes())
    }
}

impl OhpkmV2 {
    pub fn new(national_dex: u16, form_index: u16) -> Result<Self> {
        Ok(Self {
            main_data: MainDataV2::new(national_dex, form_index)?,
            gameboy_data: None,
            gen45_data: None,
            gen67_data: None,
            swsh_data: None,
            la_data: None,
            sv_data: None,
            lza_data: None,
            cblmn_data: None,
            handler_data: Vec::new(),
            plugin_data: None,
            learned_moves: None,
            notes: None,
            most_recent_save: None,
            tags: None,
            original_data: None,
        })
    }

    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let sectioned_data = SectionedData::<OhpkmSectionTag>::from_bytes(bytes, MAGIC_NUMBER)?;

        if sectioned_data.version != 2 {
            return Err(Error::other("Bad version number"));
        }

        #[allow(deprecated)]
        let past_handler_data_v1 = PastHandlerDataV1::extract_all_from(&sectioned_data)?;
        let past_handler_data_v2 = if !past_handler_data_v1.is_empty() {
            past_handler_data_v1
                .into_iter()
                .map(PastHandlerDataV2::from_v1)
                .collect()
        } else {
            PastHandlerDataV2::extract_all_from(&sectioned_data)?
        };

        let result = Self {
            main_data: MainDataV2::extract_from(&sectioned_data)?
                .ok_or(Error::other("Main data not present in OHPKM V2 file"))?,
            gameboy_data: GameboyData::extract_from(&sectioned_data)?,
            gen45_data: Gen45Data::extract_from(&sectioned_data)?,
            gen67_data: Gen67Data::extract_from(&sectioned_data)?,
            swsh_data: SwordShieldData::extract_from(&sectioned_data)?,
            la_data: LegendsArceusData::extract_from(&sectioned_data)?,
            sv_data: ScarletVioletData::extract_from(&sectioned_data)?,
            lza_data: LegendsZaData::extract_from(&sectioned_data)?,
            cblmn_data: CobblemonData::extract_from(&sectioned_data)?,
            handler_data: past_handler_data_v2,
            learned_moves: LearnedMoves::extract_from(&sectioned_data)?,
            plugin_data: PluginData::extract_from(&sectioned_data)?,
            notes: Notes::extract_from(&sectioned_data)?,
            most_recent_save: MostRecentSave::extract_from(&sectioned_data)?,
            tags: MonTags::extract_from(&sectioned_data)?,
            original_data: OriginalBackup::extract_from(&sectioned_data)?,
        };

        Ok(result)
    }

    pub fn from_bytes_fixing_errors(bytes: &[u8]) -> Result<Self> {
        let sectioned_data = SectionedData::<OhpkmSectionTag>::from_bytes(bytes, MAGIC_NUMBER)?;

        if sectioned_data.version != 2 {
            return Err(Error::other("Bad version number"));
        }

        #[allow(deprecated)]
        let past_handler_data_v1 = PastHandlerDataV1::extract_all_from(&sectioned_data)?;
        let past_handler_data_v2 = if !past_handler_data_v1.is_empty() {
            past_handler_data_v1
                .into_iter()
                .map(PastHandlerDataV2::from_v1)
                .collect()
        } else {
            PastHandlerDataV2::extract_all_from(&sectioned_data)?
        };

        let result = Self {
            main_data: MainDataV2::extract_from(&sectioned_data)?
                .ok_or(Error::other("Main data not present in OHPKM V2 file"))?,
            gameboy_data: GameboyData::extract_from(&sectioned_data).ok().flatten(),
            gen45_data: Gen45Data::extract_from(&sectioned_data).ok().flatten(),
            gen67_data: Gen67Data::extract_from(&sectioned_data).ok().flatten(),
            swsh_data: SwordShieldData::extract_from(&sectioned_data)
                .ok()
                .flatten(),
            la_data: LegendsArceusData::extract_from(&sectioned_data)
                .ok()
                .flatten(),
            sv_data: ScarletVioletData::extract_from(&sectioned_data)
                .ok()
                .flatten(),
            lza_data: LegendsZaData::extract_from(&sectioned_data).ok().flatten(),
            cblmn_data: CobblemonData::extract_from(&sectioned_data).ok().flatten(),
            handler_data: past_handler_data_v2,
            learned_moves: LearnedMoves::extract_from(&sectioned_data).ok().flatten(),
            plugin_data: PluginData::extract_from(&sectioned_data).ok().flatten(),
            notes: Notes::extract_from(&sectioned_data).ok().flatten(),
            most_recent_save: MostRecentSave::extract_from(&sectioned_data).ok().flatten(),
            tags: MonTags::extract_from(&sectioned_data).ok().flatten(),
            original_data: OriginalBackup::extract_from(&sectioned_data).ok().flatten(),
        };

        Ok(result)
    }

    pub fn default_with_species(national_dex: u16, form_index: u16) -> Result<Self> {
        Ok(Self {
            main_data: MainDataV2::new(national_dex, form_index)?,
            ..Default::default()
        })
    }

    pub fn from_v1(old: OhpkmV1) -> Self {
        Self {
            main_data: MainDataV2::from_v1(old),
            gameboy_data: GameboyData::from_v1(old),
            gen45_data: Gen45Data::from_v1(old),
            gen67_data: Gen67Data::from_v1(old),
            swsh_data: SwordShieldData::from_v1(old),
            la_data: LegendsArceusData::from_v1(old),
            sv_data: ScarletVioletData::from_v1(old),
            lza_data: None, // z-a move flags weren't tracked in v1
            cblmn_data: None,
            handler_data: PastHandlerDataV2::from_ohpkm_v1(old).map_or(Vec::new(), |hd| vec![hd]),
            learned_moves: LearnedMoves::from_v1(old),
            plugin_data: PluginData::from_v1(old),
            notes: None,
            most_recent_save: None,
            tags: None,
            original_data: None,
        }
    }

    pub fn to_sectioned_data(&self) -> SectionedData<OhpkmSectionTag> {
        let mut sectioned_data = SectionedData::new(MAGIC_NUMBER, CURRENT_VERSION);

        let mut to_be_sectioned = self.clone();
        to_be_sectioned.fix_errors();

        // destructure here to give an error when adding a new section (force handling)
        let Self {
            main_data,
            gameboy_data,
            gen45_data,
            gen67_data,
            swsh_data,
            la_data,
            sv_data,
            lza_data,
            cblmn_data,
            handler_data,
            learned_moves,
            plugin_data,
            notes,
            most_recent_save,
            tags,
            original_data,
        } = to_be_sectioned;

        sectioned_data
            .add(main_data)
            .add_if_some(gameboy_data)
            .add_if_some(gen45_data)
            .add_if_some(gen67_data)
            .add_if_some(swsh_data)
            .add_if_some(la_data)
            .add_if_some(sv_data)
            .add_if_some(lza_data)
            .add_if_some(cblmn_data)
            .add_all(handler_data)
            .add_if_some(plugin_data)
            .add_if_some(notes)
            .add_if_some(learned_moves)
            .add_if_some(most_recent_save)
            .add_if_some(tags)
            .add_if_some(original_data);

        sectioned_data
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        self.to_sectioned_data().to_bytes()
    }

    pub fn nickname_matches_species(&self) -> bool {
        self.main_data.nickname_matches_species()
    }

    pub fn nickname_matches_species_ignore_case(&self) -> bool {
        self.main_data.nickname_matches_species_ignore_case()
    }

    pub const fn species_metadata(&self) -> &'static SpeciesMetadata {
        self.main_data.species_and_form.get_species_metadata()
    }

    pub fn fix_errors(&mut self) -> Vec<OhpkmIssue> {
        let mut fixed_issues = Vec::<OhpkmIssue>::new();

        self.sync_learned_moves();
        self.update_la_mastered_moves_by_current_level();
        self.update_plus_moves_by_current_level();
        self.copy_deprecated_la_alpha_fields();

        fixed_issues.append(&mut self.main_data.fix_errors());

        if let Some(sv_data) = self.sv_data.as_mut() {
            fixed_issues.append(&mut sv_data.fix_errors());
        }

        fixed_issues
    }

    pub fn get_nickname(&self) -> String {
        self.main_data.nickname.to_string()
    }

    pub const fn get_game_of_origin(&self) -> OriginGame {
        self.main_data.game_of_origin
    }

    pub const fn get_met_location_index(&self) -> u16 {
        self.main_data.met_location_index
    }

    pub const fn get_is_fateful_encounter(&self) -> bool {
        self.main_data.is_fateful_encounter
    }

    pub const fn get_ivs(&self) -> Ivs {
        self.main_data.ivs
    }

    pub const fn get_hyper_training(&self) -> HyperTraining {
        self.main_data.hyper_training
    }

    pub const fn originates_from_plugin(&self) -> bool {
        self.plugin_data.is_some()
    }

    pub const fn pid_bit_flipped_for_shiny(&self) -> bool {
        self.main_data.pid_bit_flipped_for_shiny
    }

    pub fn ability_was_changed(&self) -> bool {
        !self.originates_from_plugin() && self.main_data.ability_was_changed()
    }

    pub fn revert_ability_by_num(&mut self) {
        self.main_data.revert_ability_by_num()
    }

    fn update_la_mastered_moves_by_current_level(&mut self) {
        let Some(move_mastery_data) = self.species_and_form().get_move_mastery_la() else {
            return;
        };

        let current_level = self.calculate_level();

        let Some(la_data) = self.la_data.as_mut() else {
            return;
        };

        for move_mastery in move_mastery_data
            .all_moves()
            .iter()
            .filter(|move_mastery| current_level >= move_mastery.get_level())
        {
            la_data.set_mastered_move(move_mastery.move_id_raw());
        }
    }

    fn update_plus_moves_by_current_level(&mut self) {
        let Some(plus_move_data) = self.species_and_form().get_plus_moves_lza() else {
            return;
        };

        let current_level = self.calculate_level();

        let Some(lza_data) = self.lza_data.as_mut() else {
            return;
        };

        for plus_move in plus_move_data
            .all_moves()
            .iter()
            .filter(|plus_move| current_level >= plus_move.get_level())
        {
            lza_data.add_plus_move_by_id(plus_move.move_id_raw());
        }
    }

    pub fn sync_learned_moves(&mut self) {
        let mut learned_moves = self.learned_moves.take().unwrap_or_default();

        learned_moves.add_from_slots(
            self.moves()
                .into_iter()
                .map(|move_data| move_data.move_index),
        );

        if let Some(swsh_data) = self.swsh_data {
            let swsh_tr_move_ids = FlagSet::from_bytes(swsh_data.tr_flags)
                .get_flags()
                .into_iter()
                .filter_map(swsh_tr::move_id_by_tr_index);
            learned_moves.add_moves(swsh_tr_move_ids);
        };

        if let Some(la_data) = self.la_data {
            let la_tutor_move_ids = la_data
                .tutor_flags
                .get_flags()
                .into_iter()
                .filter_map(la_tutor::move_id_by_tutor_index);
            learned_moves.add_moves(la_tutor_move_ids);
        };

        if let Some(sv_data) = self.sv_data {
            let sv_tm_move_ids = sv_data
                .tm_flags
                .get_flags()
                .into_iter()
                .filter_map(sv_tm::move_id_by_tm_index);
            learned_moves.add_moves(sv_tm_move_ids);
        };

        if let Some(lza_data) = self.lza_data {
            let base_game_tm_move_ids = lza_data
                .tm_flags_base
                .get_flags()
                .into_iter()
                .filter_map(lza_tm::move_id_by_base_game_tm_index);
            learned_moves.add_moves(base_game_tm_move_ids);

            let dlc_tm_move_ids = lza_data
                .tm_flags_dlc
                .get_flags()
                .into_iter()
                .filter_map(lza_tm::move_id_by_dlc_tm_index);
            learned_moves.add_moves(dlc_tm_move_ids);

            learned_moves.add_moves(lza_data.plus_moves.get_move_ids());
        };

        learned_moves.add_from_slots(self.main_data.relearn_moves);

        if learned_moves.count() > 0 {
            self.learned_moves = Some(learned_moves);
        }
    }

    #[allow(deprecated)]
    pub const fn copy_deprecated_la_alpha_fields(&mut self) {
        if let Some(la_data) = self.la_data
            && la_data.is_alpha
        {
            self.main_data.set_is_alpha(true);
        }
    }
}

#[cfg(test)]
impl OhpkmV2 {
    pub fn get_main_data(&self) -> &MainDataV2 {
        &self.main_data
    }
}

impl WithNature for OhpkmV2 {
    fn nature(&self) -> NatureIndex {
        self.nature()
    }

    fn mint_nature(&self) -> Option<NatureIndex> {
        Some(self.mint_nature())
    }
}

impl From<&OhpkmV2> for PidGenerationParameters {
    fn from(value: &OhpkmV2) -> Self {
        let (national_dex, form_index) = value.species_and_form().split();
        Self {
            species_form: value.species_and_form(),
            nature: Some(value.mint_nature()),
            gender: Some(value.gender()),
            is_shiny: value.is_shiny(),
            unown_letter: if national_dex == NationalDex::Unown {
                Some(form_index as u8)
            } else {
                None
            },
            trainer_id: value.trainer_id(),
            secret_id: value.secret_id(),
            initialization: PidInitialization::ExistingPid(value.personality_value()),
        }
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_class = OhpkmWasm)]
#[allow(clippy::missing_const_for_fn)]
impl OhpkmV2 {
    #[wasm_bindgen(constructor)]
    pub fn from_byte_vector(bytes: &[u8]) -> JsResult<Self> {
        if !bytes.is_empty() {
            Ok(Self::from_bytes(bytes)?)
        } else {
            Ok(Self::default())
        }
    }

    #[wasm_bindgen(js_name = "fromByteVectorFixingErrors")]
    pub fn from_byte_vector_fixing_errors(bytes: &[u8]) -> JsResult<Self> {
        Ok(if !bytes.is_empty() {
            Self::from_bytes(bytes)?
        } else {
            Self::default()
        })
    }

    #[wasm_bindgen(js_name = "defaultWithSpecies")]
    pub fn default_with_species_js(national_dex: u16, form_index: u16) -> JsResult<Self> {
        Ok(Self::default_with_species(national_dex, form_index)?)
    }

    pub fn to_bytes_js(&self) -> Vec<u8> {
        self.to_bytes()
    }

    pub fn from_v1_bytes(bytes: Vec<u8>) -> JsResult<Self> {
        Ok(OhpkmV1::from_bytes(&bytes).map(OhpkmV2::from_v1)?)
    }

    pub fn get_section_bytes(&self) -> std::result::Result<js_sys::Object, JsValue> {
        let obj = js_sys::Object::new();

        // destructure here to give an error when adding a new section (force handling)
        let Self {
            main_data,
            gameboy_data,
            gen45_data,
            gen67_data,
            swsh_data,
            la_data,
            sv_data,
            lza_data,
            cblmn_data,
            handler_data,
            learned_moves,
            plugin_data,
            notes,
            most_recent_save,
            tags,
            original_data,
        } = self;

        js_sys::Reflect::set(
            &obj,
            &JsValue::from("MainData"),
            &JsValue::from(main_data.to_bytes()),
        )?;

        add_section_bytes_to_js_object(&obj, gameboy_data)?;
        add_section_bytes_to_js_object(&obj, gen45_data)?;
        add_section_bytes_to_js_object(&obj, gen67_data)?;
        add_section_bytes_to_js_object(&obj, swsh_data)?;
        add_section_bytes_to_js_object(&obj, la_data)?;
        add_section_bytes_to_js_object(&obj, sv_data)?;
        add_section_bytes_to_js_object(&obj, lza_data)?;
        add_section_bytes_to_js_object(&obj, cblmn_data)?;

        for handler in handler_data {
            add_section_bytes_to_js_object(&obj, &Some(handler.clone()))?;
        }

        add_section_bytes_to_js_object(&obj, learned_moves)?;
        add_section_bytes_to_js_object(&obj, plugin_data)?;
        add_section_bytes_to_js_object(&obj, notes)?;
        add_section_bytes_to_js_object(&obj, most_recent_save)?;
        add_section_bytes_to_js_object(&obj, tags)?;
        add_section_bytes_to_js_object(&obj, original_data)?;

        Ok(obj)
    }

    #[wasm_bindgen(getter = openhomeId)]
    pub fn openhome_id_js(&self) -> String {
        self.openhome_id().to_string()
    }

    #[wasm_bindgen(js_name = regenerateOpenhomeId)]
    pub fn regenerate_openhome_id_js(&mut self) {
        self.regenerate_openhome_id();
    }

    #[wasm_bindgen(getter = personalityValue)]
    pub fn personality_value_js(&self) -> u32 {
        self.personality_value()
    }
    #[wasm_bindgen(setter = personalityValue)]
    pub fn set_personality_value_js(&mut self, v: u32) {
        self.set_personality_value(v);
    }

    #[wasm_bindgen(getter = encryptionConstant)]
    pub fn encryption_constant_js(&self) -> u32 {
        self.encryption_constant()
    }
    #[wasm_bindgen(setter = encryptionConstant)]
    pub fn set_encryption_constant_js(&mut self, v: u32) {
        self.set_encryption_constant(v);
    }

    #[wasm_bindgen(getter = speciesAndForm)]
    pub fn species_and_form_js(&self) -> SpeciesForm {
        self.species_and_form()
    }
    #[wasm_bindgen(setter = speciesAndForm)]
    pub fn set_species_and_form_js(&mut self, v: &SpeciesForm) {
        self.set_species_and_form(v);
    }

    #[wasm_bindgen(getter = heldItemIndex)]
    pub fn held_item_index_js(&self) -> u16 {
        self.held_item_index()
    }
    #[wasm_bindgen(setter = heldItemIndex)]
    pub fn set_held_item_index_js(&mut self, v: u16) {
        self.set_held_item_index(v);
    }

    #[wasm_bindgen(getter = trainerID)]
    pub fn trainer_id_js(&self) -> u16 {
        self.trainer_id()
    }
    #[wasm_bindgen(setter = trainerID)]
    pub fn set_trainer_id_js(&mut self, v: u16) {
        self.set_trainer_id(v);
    }

    #[wasm_bindgen(getter = secretID)]
    pub fn secret_id_js(&self) -> u16 {
        self.secret_id()
    }
    #[wasm_bindgen(setter = secretID)]
    pub fn set_secret_id_js(&mut self, v: u16) {
        self.set_secret_id(v);
    }

    #[wasm_bindgen(getter = exp)]
    pub fn exp_js(&self) -> u32 {
        self.exp()
    }
    #[wasm_bindgen(setter = exp)]
    pub fn set_exp_js(&mut self, v: u32) {
        self.set_exp(v);
    }

    #[wasm_bindgen(getter = abilityIndex)]
    pub fn ability_index_js(&self) -> AbilityIndexWasm {
        AbilityIndexWasm::from(self.ability_index())
    }
    #[wasm_bindgen(setter = abilityIndex)]
    pub fn set_ability_index_js(&mut self, v: &AbilityIndexWasm) -> Result<()> {
        self.set_ability_index(&AbilityIndexBounded::try_from(*v)?)
    }

    #[wasm_bindgen(getter = abilityNum)]
    pub fn ability_num_js(&self) -> u8 {
        self.ability_num().to_byte()
    }
    #[wasm_bindgen(setter = abilityNum)]
    pub fn set_ability_num_js(&mut self, v: u8) {
        self.set_ability_num(AbilityNumber::from_u8_first_three_bits(v).unwrap_or_default());
    }

    #[wasm_bindgen(getter = favorite)]
    pub fn favorite_js(&self) -> bool {
        self.favorite()
    }
    #[wasm_bindgen(setter = favorite)]
    pub fn set_favorite_js(&mut self, v: bool) {
        self.set_favorite(v);
    }

    #[wasm_bindgen(getter = isShadow)]
    pub fn is_shadow_js(&self) -> bool {
        self.is_shadow()
    }
    #[wasm_bindgen(setter = isShadow)]
    pub fn set_is_shadow_js(&mut self, v: bool) {
        self.set_is_shadow(v);
    }

    #[wasm_bindgen(getter = markings)]
    pub fn markings_js(&self) -> TsResult<MarkingsSixShapesColors> {
        self.markings().try_into_ts()
    }

    #[wasm_bindgen(setter = markings)]
    pub fn set_markings_js(&mut self, v: Ts<MarkingsSixShapesColors>) -> JsResult<()> {
        self.set_markings(&v.to_rust()?);

        Ok(())
    }

    #[wasm_bindgen(getter = nature)]
    pub fn nature_js(&self) -> NatureIndex {
        self.nature()
    }

    #[wasm_bindgen(setter = nature)]
    pub fn set_nature_js(&mut self, v: &NatureIndex) {
        self.set_nature(v);
    }

    #[wasm_bindgen(getter = statNature)]
    pub fn stat_nature_js(&self) -> NatureIndex {
        self.mint_nature()
    }
    #[wasm_bindgen(setter = statNature)]
    pub fn set_stat_nature_js(&mut self, v: &NatureIndex) {
        self.set_mint_nature(v);
    }

    #[wasm_bindgen(getter = isFatefulEncounter)]
    pub fn is_fateful_encounter_js(&self) -> bool {
        self.is_fateful_encounter()
    }
    #[wasm_bindgen(setter = isFatefulEncounter)]
    pub fn set_is_fateful_encounter_js(&mut self, v: bool) {
        self.set_is_fateful_encounter(v);
    }

    #[wasm_bindgen(getter = gender)]
    pub fn gender_js(&self) -> Gender {
        self.gender()
    }
    #[wasm_bindgen(setter = gender)]
    pub fn set_gender_js(&mut self, v: Gender) {
        self.set_gender(v);
    }

    #[wasm_bindgen(getter = evs)]
    pub fn evs_js(&self) -> TsResult<Stats16Le> {
        Stats16Le::from(self.evs()).try_into_ts()
    }
    #[wasm_bindgen(setter = evs)]
    pub fn set_evs_js(&mut self, v: Ts<Stats16Le>) -> JsResult<()> {
        self.set_evs(&v.to_rust()?.try_into()?);

        Ok(())
    }

    #[wasm_bindgen(getter = contest)]
    pub fn contest_js(&self) -> TsResult<ContestStats> {
        self.contest().try_into_ts()
    }
    #[wasm_bindgen(setter = contest)]
    pub fn set_contest_js(&mut self, v: Ts<ContestStats>) -> JsResult<()> {
        self.set_contest(&v.to_rust()?);

        Ok(())
    }

    #[wasm_bindgen(getter = pokerus)]
    pub fn pokerus_js(&self) -> Pokerus {
        self.pokerus()
    }
    #[wasm_bindgen(setter = pokerus)]
    pub fn set_pokerus_js(&mut self, v: Pokerus) {
        self.set_pokerus(v);
    }

    #[wasm_bindgen(getter = contestMemoryCount)]
    pub fn contest_memory_count_js(&self) -> u8 {
        self.contest_memory_count()
    }
    #[wasm_bindgen(setter = contestMemoryCount)]
    pub fn set_contest_memory_count_js(&mut self, v: u8) {
        self.set_contest_memory_count(v);
    }

    #[wasm_bindgen(getter = battleMemoryCount)]
    pub fn battle_memory_count_js(&self) -> u8 {
        self.battle_memory_count()
    }
    #[wasm_bindgen(setter = battleMemoryCount)]
    pub fn set_battle_memory_count_js(&mut self, v: u8) {
        self.set_battle_memory_count(v);
    }

    #[wasm_bindgen(getter = ribbons)]
    pub fn ribbons_js(&self) -> Vec<String> {
        self.ribbons()
            .into_iter()
            .map(|r| {
                let ribbon_name = r.to_string();
                if ribbon_name.ends_with(" Ribbon") {
                    ribbon_name.strip_suffix(" Ribbon").unwrap().to_owned()
                } else {
                    ribbon_name
                }
            })
            .collect()
    }
    #[wasm_bindgen(setter = ribbons)]
    pub fn set_ribbons_js(&mut self, v: Vec<String>) {
        self.set_ribbons(OpenHomeRibbonSet::from_names(v));
    }

    #[wasm_bindgen(getter = sociability)]
    pub fn sociability_js(&self) -> u32 {
        self.sociability()
    }
    #[wasm_bindgen(setter = sociability)]
    pub fn set_sociability_js(&mut self, v: u32) {
        self.set_sociability(v);
    }

    #[wasm_bindgen(getter = heightScalar)]
    pub fn height_scalar_js(&self) -> u8 {
        self.height_scalar()
    }
    #[wasm_bindgen(setter = heightScalar)]
    pub fn set_height_scalar_js(&mut self, v: u8) {
        self.set_height_scalar(v);
    }

    #[wasm_bindgen(getter = weightScalar)]
    pub fn weight_scalar_js(&self) -> u8 {
        self.weight_scalar()
    }
    #[wasm_bindgen(setter = weightScalar)]
    pub fn set_weight_scalar_js(&mut self, v: u8) {
        self.set_weight_scalar(v);
    }

    #[wasm_bindgen(getter = scale)]
    pub fn scale_js(&self) -> u8 {
        self.scale()
    }
    #[wasm_bindgen(setter = scale)]
    pub fn set_scale_js(&mut self, v: u8) {
        self.set_scale(v);
    }

    #[wasm_bindgen(getter = ivs)]
    pub fn ivs_js(&self) -> TsResult<Stats16Le> {
        Stats16Le::from(self.ivs()).try_into_ts()
    }
    #[wasm_bindgen(setter = ivs)]
    pub fn set_ivs_js(&mut self, v: Ts<Stats16Le>) -> JsResult<()> {
        self.set_ivs(v.to_rust()?.to_ivs_capped());

        Ok(())
    }

    #[wasm_bindgen(getter = isEgg)]
    pub fn is_egg_js(&self) -> bool {
        self.is_egg()
    }
    #[wasm_bindgen(setter = isEgg)]
    pub fn set_is_egg_js(&mut self, v: bool) {
        self.set_is_egg(v);
    }

    #[wasm_bindgen(getter = isNicknamed)]
    pub fn is_nicknamed_js(&self) -> bool {
        self.is_nicknamed()
    }
    #[wasm_bindgen(setter = isNicknamed)]
    pub fn set_is_nicknamed_js(&mut self, v: bool) {
        self.set_is_nicknamed(v);
    }

    #[wasm_bindgen(getter = handlerLanguage)]
    pub fn handler_language_js(&self) -> Option<Language> {
        self.handler_language()
    }
    #[wasm_bindgen(setter = handlerLanguage)]
    pub fn set_handler_language_js(&mut self, v: Option<Language>) {
        self.set_handler_language(v)
    }

    #[wasm_bindgen(getter = isCurrentHandler)]
    pub fn is_current_handler_js(&self) -> bool {
        self.is_current_handler()
    }
    #[wasm_bindgen(setter = isCurrentHandler)]
    pub fn set_is_current_handler_js(&mut self, v: bool) {
        self.set_is_current_handler(v);
    }

    #[wasm_bindgen(getter = handlerId)]
    pub fn handler_id_js(&self) -> u16 {
        self.handler_id()
    }
    #[wasm_bindgen(setter = handlerId)]
    pub fn set_handler_id_js(&mut self, v: u16) {
        self.set_handler_id(v);
    }

    #[wasm_bindgen(getter = handlerFriendship)]
    pub fn handler_friendship_js(&self) -> u8 {
        self.handler_friendship()
    }
    #[wasm_bindgen(setter = handlerFriendship)]
    pub fn set_handler_friendship_js(&mut self, v: u8) {
        self.set_handler_friendship(v);
    }

    #[wasm_bindgen(getter = handlerMemory)]
    pub fn handler_memory_js(&self) -> TsResult<TrainerMemory> {
        self.handler_memory().try_into_ts()
    }
    #[wasm_bindgen(setter = handlerMemory)]
    pub fn set_handler_memory_js(&mut self, v: Ts<TrainerMemory>) -> JsResult<()> {
        self.set_handler_memory(&v.to_rust()?);

        Ok(())
    }

    #[wasm_bindgen(getter = handlerAffection)]
    pub fn handler_affection_js(&self) -> u8 {
        self.handler_affection()
    }
    #[wasm_bindgen(setter = handlerAffection)]
    pub fn set_handler_affection_js(&mut self, v: u8) {
        self.set_handler_affection(v);
    }

    #[wasm_bindgen(getter = handlerGender)]
    pub fn handler_gender_js(&self) -> BinaryGender {
        self.handler_gender()
    }
    #[wasm_bindgen(setter = handlerGender)]
    pub fn set_handler_gender_js(&mut self, v: BinaryGender) {
        self.set_handler_gender(v);
    }

    #[wasm_bindgen(getter = fullness)]
    pub fn fullness_js(&self) -> u8 {
        self.fullness()
    }
    #[wasm_bindgen(setter = fullness)]
    pub fn set_fullness_js(&mut self, v: u8) {
        self.set_fullness(v);
    }

    #[wasm_bindgen(getter = enjoyment)]
    pub fn enjoyment_js(&self) -> u8 {
        self.enjoyment()
    }
    #[wasm_bindgen(setter = enjoyment)]
    pub fn set_enjoyment_js(&mut self, v: u8) {
        self.set_enjoyment(v);
    }

    #[wasm_bindgen(getter = gameOfOrigin)]
    pub fn game_of_origin_js(&self) -> OriginGame {
        self.game_of_origin()
    }
    #[wasm_bindgen(setter = gameOfOrigin)]
    pub fn set_game_of_origin_js(&mut self, v: OriginGame) {
        self.set_game_of_origin(v);
    }

    #[wasm_bindgen(getter = gameOfOriginBattle)]
    pub fn game_of_origin_battle_js(&self) -> Option<OriginGame> {
        self.game_of_origin_battle()
    }
    #[wasm_bindgen(setter = gameOfOriginBattle)]
    pub fn set_game_of_origin_battle_js(&mut self, v: Option<OriginGame>) {
        self.set_game_of_origin_battle(v);
    }

    #[wasm_bindgen(getter = consoleRegion)]
    pub fn console_region_js(&self) -> u8 {
        self.console_region()
    }
    #[wasm_bindgen(setter = consoleRegion)]
    pub fn set_console_region_js(&mut self, v: u8) {
        self.set_console_region(v);
    }

    #[wasm_bindgen(getter = language)]
    pub fn language_js(&self) -> Language {
        self.language()
    }
    #[wasm_bindgen(setter = language)]
    pub fn set_language_js(&mut self, v: Language) {
        self.set_language(v);
    }

    #[wasm_bindgen(getter = formArgument)]
    pub fn form_argument_js(&self) -> u32 {
        self.form_argument()
    }
    #[wasm_bindgen(setter = formArgument)]
    pub fn set_form_argument_js(&mut self, v: u32) {
        self.set_form_argument(v);
    }

    #[wasm_bindgen(getter = affixedRibbon)]
    pub fn affixed_ribbon_js(&self) -> Option<ModernRibbon> {
        self.affixed_ribbon()
    }
    #[wasm_bindgen(setter = affixedRibbon)]
    pub fn set_affixed_ribbon_js(&mut self, v: Option<ModernRibbon>) {
        self.set_affixed_ribbon(v);
    }

    #[wasm_bindgen(getter = extraFormIndex)]
    pub fn extra_form_index_js(&self) -> Option<ExtraFormIndex> {
        self.extra_form_index()
    }

    #[wasm_bindgen(setter = extraFormIndex)]
    pub fn set_extra_form_index_js(&mut self, v: Option<ExtraFormIndex>) {
        self.set_extra_form_index(v);
    }

    #[wasm_bindgen(getter = trainerFriendship)]
    pub fn trainer_friendship_js(&self) -> u8 {
        self.trainer_friendship()
    }
    #[wasm_bindgen(setter = trainerFriendship)]
    pub fn set_trainer_friendship_js(&mut self, v: u8) {
        self.set_trainer_friendship(v);
    }

    #[wasm_bindgen(getter = trainerMemory)]
    pub fn trainer_memory_js(&self) -> TsResult<TrainerMemory> {
        self.trainer_memory().try_into_ts()
    }
    #[wasm_bindgen(setter = trainerMemory)]
    pub fn set_trainer_memory_js(&mut self, v: Ts<TrainerMemory>) -> JsResult<()> {
        self.set_trainer_memory(&v.to_rust()?);

        Ok(())
    }

    #[wasm_bindgen(getter = trainerAffection)]
    pub fn trainer_affection_js(&self) -> u8 {
        self.main_data.trainer_affection
    }
    #[wasm_bindgen(setter = trainerAffection)]
    pub fn set_trainer_affection_js(&mut self, v: u8) {
        self.main_data.trainer_affection = v;
    }

    #[wasm_bindgen(getter = eggDateWasm)]
    pub fn egg_date_js(&self) -> Option<PokeDate> {
        self.main_data.egg_date
    }
    #[wasm_bindgen(setter = eggDateWasm)]
    pub fn set_egg_date_js(&mut self, v: Option<PokeDate>) {
        self.main_data.egg_date = v;
    }

    #[wasm_bindgen(getter = metDateWasm)]
    pub fn met_date_js(&self) -> PokeDate {
        self.main_data.met_date
    }
    #[wasm_bindgen(setter = metDateWasm)]
    pub fn set_met_date_js(&mut self, v: &PokeDate) {
        self.main_data.met_date = *v;
    }

    #[wasm_bindgen(getter = ball)]
    pub fn ball_js(&self) -> Ball {
        self.main_data.ball
    }
    #[wasm_bindgen(setter = ball)]
    pub fn set_ball_js(&mut self, v: Ball) {
        self.main_data.ball = v;
    }

    #[wasm_bindgen(getter = eggLocationIndex)]
    pub fn egg_location_index_js(&self) -> Option<u16> {
        self.main_data.egg_location_index
    }
    #[wasm_bindgen(setter = eggLocationIndex)]
    pub fn set_egg_location_index_js(&mut self, v: Option<u16>) {
        self.main_data.egg_location_index = v;
    }

    #[wasm_bindgen(getter = metLocationIndex)]
    pub fn met_location_index_js(&self) -> u16 {
        self.main_data.met_location_index
    }
    #[wasm_bindgen(setter = metLocationIndex)]
    pub fn set_met_location_index_js(&mut self, v: u16) {
        self.main_data.met_location_index = v;
    }

    #[wasm_bindgen(getter = metLevel)]
    pub fn met_level_js(&self) -> u8 {
        self.main_data.met_level
    }
    #[wasm_bindgen(setter = metLevel)]
    pub fn set_met_level_js(&mut self, v: u8) {
        self.main_data.met_level = v;
    }

    #[wasm_bindgen(getter = hyperTraining)]
    pub fn hyper_training_js(&self) -> TsResult<HyperTraining> {
        self.main_data.hyper_training.try_into_ts()
    }
    #[wasm_bindgen(setter = hyperTraining)]
    pub fn set_hyper_training_js(&mut self, v: Ts<HyperTraining>) -> JsResult<()> {
        self.main_data.hyper_training = v.to_rust()?;

        Ok(())
    }

    #[wasm_bindgen(getter = trainerGender)]
    pub fn trainer_gender_js(&self) -> BinaryGender {
        self.main_data.trainer_gender
    }
    #[wasm_bindgen(setter = trainerGender)]
    pub fn set_trainer_gender_js(&mut self, v: BinaryGender) {
        self.main_data.trainer_gender = v;
    }

    #[wasm_bindgen(getter = obedienceLevel)]
    pub fn obedience_level_js(&self) -> u8 {
        self.main_data.obedience_level
    }
    #[wasm_bindgen(setter = obedienceLevel)]
    pub fn set_obedience_level_js(&mut self, v: u8) {
        self.main_data.obedience_level = v;
    }

    #[wasm_bindgen(getter = nickname)]
    pub fn nickname_js(&self) -> String {
        self.nickname().to_string()
    }

    #[wasm_bindgen(setter = nickname)]
    pub fn set_nickname_js(&mut self, value: String) {
        self.main_data.nickname = SizedUtf16String::<26>::from(value);
    }

    #[wasm_bindgen(getter = trainerName)]
    pub fn trainer_name_js(&self) -> String {
        self.main_data.trainer_name.to_string()
    }

    #[wasm_bindgen(setter = trainerName)]
    pub fn set_trainer_name_js(&mut self, value: String) {
        self.main_data.trainer_name = SizedUtf16String::<26>::from(value);
    }

    #[wasm_bindgen(getter = handlerName)]
    pub fn handler_name_js(&self) -> String {
        self.main_data.handler_name.to_string()
    }

    #[wasm_bindgen(setter = handlerName)]
    pub fn set_handler_name_js(&mut self, value: String) {
        self.main_data.handler_name = SizedUtf16String::<26>::from(value);
    }

    #[wasm_bindgen(getter = movesWasm)]
    pub fn move_indices_js(&self) -> Vec<u16> {
        self.main_data.moves.indices()
    }

    #[wasm_bindgen(setter = movesWasm)]
    pub fn set_move_indices_js(&mut self, value: &[u16]) {
        self.main_data.moves.set_indices(value);
    }

    #[wasm_bindgen(getter = movePpWasm)]
    pub fn move_pp_js(&self) -> Vec<u8> {
        self.main_data.moves.pp()
    }

    #[wasm_bindgen(setter = movePpWasm)]
    pub fn set_move_pp_js(&mut self, value: &[u8]) {
        self.main_data.moves.set_pp(value);
    }

    #[wasm_bindgen(getter = movePpUpsWasm)]
    pub fn move_pp_ups_js(&self) -> Vec<u8> {
        self.main_data.moves.pp_ups()
    }

    #[wasm_bindgen(setter = movePpUpsWasm)]
    pub fn set_move_pp_ups_js(&mut self, value: &[u8]) {
        self.main_data.moves.set_pp_ups(value);
    }

    #[wasm_bindgen(getter = relearnMovesWasm)]
    pub fn relearn_move_indices_js(&self) -> Vec<u16> {
        self.main_data
            .relearn_moves
            .into_iter()
            .map(u16::from)
            .collect()
    }

    #[wasm_bindgen(setter = relearnMovesWasm)]
    pub fn set_relearn_move_indices_js(&mut self, value: &[u16]) {
        self.main_data.relearn_moves = [
            MoveSlot::from(value[0]),
            MoveSlot::from(value[1]),
            MoveSlot::from(value[2]),
            MoveSlot::from(value[3]),
        ]
    }

    #[wasm_bindgen(getter = learnedMovesWasm)]
    pub fn get_learned_moves_wasm(&self) -> Vec<usize> {
        self.learned_moves
            .as_ref()
            .map(|moves| {
                moves
                    .all_ordered()
                    .iter()
                    .map(MoveIndex::to_raw)
                    .map(|id| id as usize)
                    .collect()
            })
            .unwrap_or_default()
    }

    #[wasm_bindgen(js_name = populateLearnedMoves)]
    pub fn populate_learned_moves_wasm(&mut self) {
        self.sync_learned_moves();
        self.update_la_mastered_moves_by_current_level();
        self.update_plus_moves_by_current_level();
    }

    #[wasm_bindgen(getter = homeTracker)]
    pub fn home_tracker_js(&self) -> Option<u64> {
        self.home_tracker()
    }

    #[wasm_bindgen(setter = homeTracker)]
    pub fn set_home_tracker_js(&mut self, tracker: Option<u64>) {
        self.set_home_tracker(tracker);
    }

    #[wasm_bindgen(js_name = addModernRibbons)]
    pub fn add_modern_ribbons_js(&mut self, ribbon_indices: Vec<usize>) {
        ribbon_indices
            .into_iter()
            .filter_map(ModernRibbon::from_index)
            .map(OpenHomeRibbon::Mod)
            .for_each(|r| self.main_data.ribbons.add_ribbon(r));
    }

    #[wasm_bindgen(js_name = addGen3Ribbons)]
    pub fn add_gen3_ribbons_js(&mut self, ribbon_indices: Vec<usize>) {
        use pkm_rs_resources::ribbons::DsGen3Ribbon;

        ribbon_indices
            .into_iter()
            .map(DsGen3Ribbon::from_index)
            .map(DsGen3Ribbon::to_openhome)
            .for_each(|r| self.main_data.ribbons.add_ribbon(r));
    }

    // #[wasm_bindgen]
    // pub fn set_species_and_form(&mut self, national_dex: u16, form_index: u16) -> JsResult<_js()> {
    //     match SpeciesForm::new(national_dex, form_index) {
    //         Ok(species_and_form) => {
    //             self.main_data.species_and_form = species_and_form;
    //             Ok(())
    //         }
    //         Err(e) => Err(JsValue::from_str(&e.to_string())),
    //     }
    // }

    // Plugins

    #[wasm_bindgen(getter = pluginOriginWasm)]
    pub fn plugin_origin_js(&self) -> Option<String> {
        Some(self.plugin_data.clone()?.plugin_origin)
    }

    #[wasm_bindgen(setter = pluginOriginWasm)]
    pub fn set_plugin_origin_js(&mut self, value: Option<String>) {
        match value {
            Some(plugin_origin) => {
                self.plugin_data.get_or_insert_default().plugin_origin = plugin_origin
            }
            None => self.plugin_data = None,
        }
    }

    // Game Boy

    #[wasm_bindgen(getter = dvs)]
    pub fn dvs_js(&self) -> TsResult<StatsPreSplit> {
        let dvs: StatsPreSplit = match self.gameboy_data {
            Some(data) => data.dvs,
            None => GameboyData::from_main_data(&self.main_data).dvs,
        }
        .into();

        dvs.try_into_ts()
    }

    #[wasm_bindgen(getter = metTimeOfDay)]
    pub fn met_time_of_day_js(&self) -> Option<u8> {
        Some(self.gameboy_data?.met_time_of_day)
    }

    #[wasm_bindgen(getter = evsG12)]
    pub fn evs_g12_js(&self) -> JsResult<Option<Ts<StatsPreSplit>>> {
        self.gameboy_data
            .map(|gb_data| gb_data.evs_g12.try_into_ts())
            .transpose()
    }

    #[wasm_bindgen(setter = evsG12)]
    pub fn update_evs_g12_js(&mut self, value: Ts<StatsPreSplit>) -> JsResult<()> {
        if let Some(gameboy_data) = &mut self.gameboy_data {
            gameboy_data.evs_g12 = value.to_rust()?;
        }

        Ok(())
    }

    #[wasm_bindgen(js_name = setGameboyData)]
    pub fn set_gameboy_data_js(
        &mut self,
        dvs: Ts<StatsPreSplit>,
        met_time_of_day: u8,
        evs_g12: Ts<StatsPreSplit>,
    ) -> JsResult<()> {
        self.gameboy_data = Some(GameboyData {
            dvs: dvs.to_rust()?.into(),
            met_time_of_day,
            evs_g12: evs_g12.to_rust()?,
        });

        Ok(())
    }

    // Gen 3/4/5

    #[wasm_bindgen(getter = pidBitFlippedForShiny)]
    pub fn pid_bit_flipped_for_shiny_js(&self) -> bool {
        self.main_data.pid_bit_flipped_for_shiny
    }

    // Gen 4/5

    #[wasm_bindgen(getter = encounterType)]
    pub fn encounter_type_js(&self) -> Option<u8> {
        Some(self.gen45_data?.encounter_type)
    }

    #[wasm_bindgen(setter = encounterType)]
    pub fn set_encounter_type_js(&mut self, value: Option<u8>) {
        match value {
            Some(encounter_type) => {
                self.gen45_data.get_or_insert_default().encounter_type = encounter_type
            }
            None => {
                if let Some(gen45_data) = &mut self.gen45_data {
                    gen45_data.encounter_type = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = performance)]
    pub fn performance_js(&self) -> Option<u8> {
        Some(self.gen45_data?.performance)
    }

    #[wasm_bindgen(setter = performance)]
    pub fn set_performance_js(&mut self, value: Option<u8>) {
        match value {
            Some(performance) => self.gen45_data.get_or_insert_default().performance = performance,
            None => {
                if let Some(gen45_data) = &mut self.gen45_data {
                    gen45_data.performance = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = shinyLeavesWasm)]
    pub fn shiny_leaves_js(&self) -> Option<ShinyLeaves> {
        Some(self.gen45_data?.shiny_leaves)
    }

    #[wasm_bindgen(setter = shinyLeavesWasm)]
    pub fn set_shiny_leaves_js(&mut self, value: Option<ShinyLeaves>) {
        match value {
            Some(shiny_leaves) => {
                self.gen45_data.get_or_insert_default().shiny_leaves = shiny_leaves
            }
            None => {
                if let Some(gen45_data) = &mut self.gen45_data {
                    gen45_data.shiny_leaves = ShinyLeaves::default()
                }
            }
        }
    }

    #[wasm_bindgen(getter = pokeStarFame)]
    pub fn poke_star_fame_js(&self) -> Option<u8> {
        Some(self.gen45_data?.poke_star_fame)
    }

    #[wasm_bindgen(setter = pokeStarFame)]
    pub fn set_poke_star_fame_js(&mut self, value: Option<u8>) {
        match value {
            Some(poke_star_fame) => {
                self.gen45_data.get_or_insert_default().poke_star_fame = poke_star_fame
            }
            None => {
                if let Some(gen45_data) = &mut self.gen45_data {
                    gen45_data.poke_star_fame = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = isNsPokemon)]
    pub fn is_ns_pokemon_js(&self) -> Option<bool> {
        Some(self.gen45_data?.is_ns_pokemon)
    }

    #[wasm_bindgen(setter = isNsPokemon)]
    pub fn set_is_ns_pokemon_js(&mut self, value: Option<bool>) {
        match value {
            Some(is_ns_pokemon) => {
                self.gen45_data.get_or_insert_default().is_ns_pokemon = is_ns_pokemon
            }
            None => {
                if let Some(gen45_data) = &mut self.gen45_data {
                    gen45_data.is_ns_pokemon = false
                }
            }
        }
    }

    // Gen 6/7

    #[wasm_bindgen(getter = trainingBagHits)]
    pub fn training_bag_hits_js(&self) -> Option<u8> {
        Some(self.gen67_data?.training_bag_hits)
    }

    #[wasm_bindgen(setter = trainingBagHits)]
    pub fn set_training_bag_hits_js(&mut self, value: Option<u8>) {
        match value {
            Some(training_bag_hits) => {
                self.gen67_data.get_or_insert_default().training_bag_hits = training_bag_hits
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.training_bag_hits = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = trainingBag)]
    pub fn training_bag_js(&self) -> Option<u8> {
        Some(self.gen67_data?.training_bag)
    }

    #[wasm_bindgen(setter = trainingBag)]
    pub fn set_training_bag_js(&mut self, value: Option<u8>) {
        match value {
            Some(training_bag) => {
                self.gen67_data.get_or_insert_default().training_bag = training_bag
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.training_bag = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = superTrainingFlags)]
    pub fn super_training_flags_js(&self) -> Option<u32> {
        Some(self.gen67_data?.super_training_flags)
    }

    #[wasm_bindgen(setter = superTrainingFlags)]
    pub fn set_super_training_flags_js(&mut self, value: Option<u32>) {
        match value {
            Some(super_training_flags) => {
                self.gen67_data.get_or_insert_default().super_training_flags = super_training_flags
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.super_training_flags = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = superTrainingDistFlags)]
    pub fn super_training_dist_flags_js(&self) -> Option<u8> {
        Some(self.gen67_data?.super_training_dist_flags)
    }

    #[wasm_bindgen(setter = superTrainingDistFlags)]
    pub fn set_super_training_dist_flags_js(&mut self, value: Option<u8>) {
        match value {
            Some(super_training_dist_flags) => {
                self.gen67_data
                    .get_or_insert_default()
                    .super_training_dist_flags = super_training_dist_flags
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.super_training_dist_flags = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = secretSuperTrainingUnlocked)]
    pub fn secret_super_training_unlocked_js(&self) -> Option<bool> {
        Some(self.gen67_data?.secret_super_training_unlocked)
    }

    #[wasm_bindgen(setter = secretSuperTrainingUnlocked)]
    pub fn set_secret_super_training_unlocked_js(&mut self, value: Option<bool>) {
        match value {
            Some(secret_super_training_unlocked) => {
                self.gen67_data
                    .get_or_insert_default()
                    .secret_super_training_unlocked = secret_super_training_unlocked
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.secret_super_training_unlocked = false
                }
            }
        }
    }

    #[wasm_bindgen(getter = secretSuperTrainingComplete)]
    pub fn secret_super_training_complete_js(&self) -> Option<bool> {
        Some(self.gen67_data?.secret_super_training_complete)
    }

    #[wasm_bindgen(setter = secretSuperTrainingComplete)]
    pub fn set_secret_super_training_complete_js(&mut self, value: Option<bool>) {
        match value {
            Some(secret_super_training_complete) => {
                self.gen67_data
                    .get_or_insert_default()
                    .secret_super_training_complete = secret_super_training_complete
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.secret_super_training_complete = false
                }
            }
        }
    }

    #[wasm_bindgen(getter = country)]
    pub fn country_js(&self) -> Option<u8> {
        Some(self.gen67_data?.country)
    }

    #[wasm_bindgen(setter = country)]
    pub fn set_country_js(&mut self, value: Option<u8>) {
        match value {
            Some(country) => self.gen67_data.get_or_insert_default().country = country,
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.country = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = region)]
    pub fn region_js(&self) -> Option<u8> {
        Some(self.gen67_data?.region)
    }

    #[wasm_bindgen(setter = region)]
    pub fn set_region_js(&mut self, value: Option<u8>) {
        match value {
            Some(region) => self.gen67_data.get_or_insert_default().region = region,
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.region = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = geolocations)]
    pub fn geolocations_js(&self) -> Result<Option<Ts<Geolocations>>> {
        Ok(self
            .gen67_data
            .map(|gen67_data| Ts::from_rust(&gen67_data.geolocations))
            .transpose()?)
    }

    #[wasm_bindgen(setter = geolocations)]
    pub fn set_geolocations_js(&mut self, value: Option<Ts<Geolocations>>) -> Result<()> {
        match value {
            Some(geolocations) => {
                self.gen67_data.get_or_insert_default().geolocations = geolocations.to_rust()?;
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.geolocations = Geolocations::default()
                }
            }
        }

        Ok(())
    }

    #[wasm_bindgen(getter = resortEventStatus)]
    pub fn resort_event_status_js(&self) -> Option<u8> {
        Some(self.gen67_data?.resort_event_status)
    }

    #[wasm_bindgen(setter = resortEventStatus)]
    pub fn set_resort_event_status_js(&mut self, value: Option<u8>) {
        match value {
            Some(resort_event_status) => {
                self.gen67_data.get_or_insert_default().resort_event_status = resort_event_status
            }
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.resort_event_status = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = avs)]
    pub fn avs_js(&self) -> JsResult<Option<Ts<Stats16Le>>> {
        self.gen67_data
            .map(|data| data.avs.try_into_ts())
            .transpose()
    }

    #[wasm_bindgen(setter = avs)]
    pub fn set_avs_js(&mut self, value: Option<Ts<Stats16Le>>) -> JsResult<()> {
        match value {
            Some(avs) => self.gen67_data.get_or_insert_default().avs = avs.to_rust()?,
            None => {
                if let Some(gen67_data) = &mut self.gen67_data {
                    gen67_data.avs = Stats16Le::default();
                }
            }
        }

        Ok(())
    }

    // Sword/Shield

    #[wasm_bindgen(getter = canGigantamax)]
    pub fn can_gigantamax_js(&self) -> Option<bool> {
        Some(self.swsh_data?.can_gigantamax)
    }

    #[wasm_bindgen(setter = canGigantamax)]
    pub fn set_can_gigantamax_js(&mut self, value: Option<bool>) {
        match value {
            Some(can_gigantamax) => {
                self.swsh_data.get_or_insert_default().can_gigantamax = can_gigantamax
            }
            None => {
                if let Some(swsh_data) = &mut self.swsh_data {
                    swsh_data.can_gigantamax = false
                }
            }
        }
    }

    #[wasm_bindgen(getter = dynamaxLevel)]
    pub fn dynamax_level_js(&self) -> Option<u8> {
        Some(self.swsh_data?.dynamax_level)
    }

    #[wasm_bindgen(setter = dynamaxLevel)]
    pub fn set_dynamax_level_js(&mut self, value: Option<u8>) {
        match value {
            Some(dynamax_level) => {
                self.swsh_data.get_or_insert_default().dynamax_level = dynamax_level
            }
            None => {
                if let Some(swsh_data) = &mut self.swsh_data {
                    swsh_data.dynamax_level = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = palma)]
    pub fn palma_js(&self) -> Option<u32> {
        Some(self.swsh_data?.palma)
    }

    #[wasm_bindgen(setter = palma)]
    pub fn set_palma_js(&mut self, value: Option<u32>) {
        match value {
            Some(palma) => self.swsh_data.get_or_insert_default().palma = palma,
            None => {
                if let Some(swsh_data) = &mut self.swsh_data {
                    swsh_data.palma = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = trFlagsSwSh)]
    pub fn tr_flags_swsh_js(&self) -> Option<Vec<u8>> {
        Some(self.swsh_data?.tr_flags.to_vec())
    }

    #[wasm_bindgen(setter = trFlagsSwSh)]
    pub fn set_tr_flags_swsh_js(&mut self, value: Option<Vec<u8>>) {
        match value {
            Some(tr_flags) => self.swsh_data.get_or_insert_default().tr_flags[0..tr_flags.len()]
                .copy_from_slice(&tr_flags),
            None => {
                if let Some(swsh_data) = &mut self.swsh_data {
                    swsh_data.tr_flags = [0u8; 14]
                }
            }
        }
    }

    // Legends Arceus

    #[wasm_bindgen(getter = gvs)]
    pub fn gvs_js(&self) -> JsResult<Option<Ts<Stats16Le>>> {
        self.la_data
            .map(|data| Stats16Le::from(data.gvs).try_into_ts())
            .transpose()
    }

    #[wasm_bindgen(setter = gvs)]
    pub fn set_gvs_js(&mut self, value: Option<Ts<Stats16Le>>) -> JsResult<()> {
        match value {
            Some(gvs) => {
                self.la_data.get_or_insert_default().gvs = gvs.to_rust()?.try_into()?;
            }
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.gvs = Stats8::default();
                }
            }
        }

        Ok(())
    }

    #[wasm_bindgen(getter = alphaMove)]
    pub fn alpha_move_js(&self) -> Option<u16> {
        self.alpha_move().to_raw()
    }

    #[wasm_bindgen(setter = alphaMove)]
    pub fn set_alpha_move_js(&mut self, value: Option<u16>) {
        if let Some(value) = value {
            self.set_alpha_move(MoveSlot::from_u16(value));
        }
    }

    #[wasm_bindgen(getter = moveFlagsLA)]
    pub fn move_flags_la_js(&self) -> Option<Vec<u8>> {
        Some(self.la_data?.move_flags.to_bytes().to_vec())
    }

    #[wasm_bindgen(setter = moveFlagsLA)]
    pub fn set_move_flags_la_js(&mut self, value: Option<Vec<u8>>) {
        match value {
            Some(move_flags) => {
                let mut new_bytes = [0u8; 14];
                new_bytes.copy_from_slice(&move_flags);
                self.la_data.get_or_insert_default().move_flags =
                    FlagSet::<14>::from_bytes(new_bytes);
            }
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.move_flags = FlagSet::default();
                }
            }
        }
    }

    #[wasm_bindgen(getter = tutorFlagsLA)]
    pub fn tutor_flags_la_js(&self) -> Option<Vec<u8>> {
        Some(self.la_data?.tutor_flags.to_bytes().to_vec())
    }

    #[wasm_bindgen(setter = tutorFlagsLA)]
    pub fn set_tutor_flags_la_js(&mut self, value: Option<Vec<u8>>) {
        match value {
            Some(tutor_flags) => {
                let mut new_bytes = [0u8; 8];
                new_bytes.copy_from_slice(&tutor_flags);
                self.la_data.get_or_insert_default().tutor_flags =
                    FlagSet::<8>::from_bytes(new_bytes);
            }
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.tutor_flags = FlagSet::default();
                }
            }
        }
    }

    #[wasm_bindgen(getter = masterFlagsLA)]
    pub fn master_flags_la_js(&self) -> Option<Vec<u8>> {
        Some(self.la_data?.master_flags.to_bytes().to_vec())
    }

    #[wasm_bindgen(setter = masterFlagsLA)]
    pub fn set_master_flags_la_js(&mut self, value: Option<Vec<u8>>) {
        self.set_master_flags_la(value.map(|v| {
            let mut new_bytes = [0u8; 8];
            new_bytes.copy_from_slice(&v);
            FlagSet::<8>::from_bytes(new_bytes)
        }));
    }

    #[wasm_bindgen(js_name = isMasteredMoveLa)]
    pub fn is_mastered_move_la(&self, move_id: u16) -> bool {
        if let Some(la_data) = self.la_data
            && let Some(flag) = la_tutor::tutor_index_by_move_id(move_id)
            && la_data.master_flags.get_flag(flag)
        {
            true
        } else {
            self.species_and_form()
                .get_move_mastery_la()
                .and_then(|lookup| lookup.move_data_by_id(move_id))
                .is_some_and(|data| self.calculate_level() >= data.get_level())
        }
    }

    #[wasm_bindgen(getter = isNoble)]
    pub fn is_noble_js(&self) -> Option<bool> {
        Some(self.la_data?.is_noble)
    }

    #[wasm_bindgen(setter = isNoble)]
    pub fn set_is_noble_js(&mut self, value: Option<bool>) {
        match value {
            Some(is_noble) => self.la_data.get_or_insert_default().is_noble = is_noble,
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.is_noble = false
                }
            }
        }
    }

    #[wasm_bindgen(getter = isAlpha)]
    pub fn is_alpha_js(&self) -> bool {
        self.is_alpha()
    }

    #[wasm_bindgen(setter = isAlpha)]
    pub fn set_is_alpha_js(&mut self, v: bool) {
        self.set_is_alpha(v);
    }

    #[wasm_bindgen(getter = flag2LA)]
    pub fn flag2_la_js(&self) -> Option<bool> {
        Some(self.la_data?.flag2)
    }

    #[wasm_bindgen(setter = flag2LA)]
    pub fn set_flag2_la_js(&mut self, value: Option<bool>) {
        match value {
            Some(flag2_la) => self.la_data.get_or_insert_default().flag2 = flag2_la,
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.flag2 = false
                }
            }
        }
    }

    #[wasm_bindgen(getter = unknownF3)]
    pub fn unknown_f3_js(&self) -> Option<u8> {
        Some(self.la_data?.unknown_f3)
    }

    #[wasm_bindgen(setter = unknownF3)]
    pub fn set_unknown_f3_js(&mut self, value: Option<u8>) {
        match value {
            Some(unknown_f3) => self.la_data.get_or_insert_default().unknown_f3 = unknown_f3,
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.unknown_f3 = 0
                }
            }
        }
    }

    #[wasm_bindgen(getter = unknownA0)]
    pub fn unknown_a0_js(&self) -> Option<u32> {
        Some(self.la_data?.unknown_a0)
    }

    #[wasm_bindgen(setter = unknownA0)]
    pub fn set_unknown_a0_js(&mut self, value: Option<u32>) {
        match value {
            Some(unknown_a0) => self.la_data.get_or_insert_default().unknown_a0 = unknown_a0,
            None => {
                if let Some(la_data) = &mut self.la_data {
                    la_data.unknown_a0 = 0
                }
            }
        }
    }

    // Scarlet/Violet

    #[wasm_bindgen(getter = teraTypeOriginal)]
    pub fn tera_type_original_js(&self) -> TsResult<TeraType> {
        self.sv_data
            .map(|d| d.tera_type_original)
            .unwrap_or(
                self.species_and_form()
                    .get_form_metadata()
                    .transferred_tera_type(),
            )
            .try_into_ts()
    }

    #[wasm_bindgen(js_name = setTeraTypeOriginalIf)]
    pub fn set_tera_type_original_if_js(&mut self, value: Option<Ts<TeraType>>) -> Result<()> {
        let Some(value) = value else { return Ok(()) };

        self.sv_data
            .get_or_insert(ScarletVioletData::default_generated_tera_type(
                self.main_data.species_and_form,
            ))
            .tera_type_original = value.to_rust()?;

        Ok(())
    }

    #[wasm_bindgen(getter = teraTypeOverride)]
    pub fn tera_type_override_js(&self) -> JsResult<Option<Ts<TeraType>>> {
        self.sv_data
            .and_then(|d| d.tera_type_override)
            .map(|t| t.try_into_ts())
            .transpose()
    }

    #[wasm_bindgen(setter = teraTypeOverride)]
    pub fn set_tera_type_override_js(&mut self, value: Option<Ts<TeraType>>) -> Result<()> {
        let value_rust = value
            .map(|t| t.to_rust().map_err(Error::tsify))
            .transpose()?;

        self.sv_data
            .get_or_insert(ScarletVioletData::default_generated_tera_type(
                self.main_data.species_and_form,
            ))
            .tera_type_override = value_rust;

        Ok(())
    }

    #[wasm_bindgen(getter = tmFlagsSV)]
    pub fn tm_flags_sv_js(&self) -> Option<Vec<u8>> {
        Some(self.sv_data?.tm_flags.to_bytes().to_vec())
    }

    #[wasm_bindgen(setter = tmFlagsSV)]
    pub fn set_tm_flags_sv_js(&mut self, value: Option<Vec<u8>>) {
        match value {
            Some(tm_flags) => {
                let mut new_bytes = [0u8; SV_BASE_TM_BYTES_EXCLUDE_UNUSED];
                new_bytes.copy_from_slice(&tm_flags);
                self.sv_data.get_or_insert_default().tm_flags =
                    FlagSet::<SV_BASE_TM_BYTES_EXCLUDE_UNUSED>::from_bytes(new_bytes);
            }
            None => {
                if let Some(sv_data) = &mut self.sv_data {
                    sv_data.tm_flags = FlagSet::<SV_BASE_TM_BYTES_EXCLUDE_UNUSED>::default();
                }
            }
        }
    }

    #[wasm_bindgen(getter = tmFlagsSVDLC)]
    pub fn tm_flags_sv_dlc_js(&self) -> Option<Vec<u8>> {
        Some(self.sv_data?.tm_flags_dlc.to_bytes().to_vec())
    }

    #[wasm_bindgen(setter = tmFlagsSVDLC)]
    pub fn set_tm_flags_sv_dlc_js(&mut self, value: Option<Vec<u8>>) {
        match value {
            Some(tm_flags_dlc) => {
                let mut new_bytes = [0u8; gen9_sv::TM_FLAG_BYTE_LENGTH_DLC];
                new_bytes.copy_from_slice(&tm_flags_dlc);
                self.sv_data.get_or_insert_default().tm_flags_dlc =
                    FlagSet::<{ gen9_sv::TM_FLAG_BYTE_LENGTH_DLC }>::from_bytes(new_bytes);
            }
            None => {
                if let Some(sv_data) = &mut self.sv_data {
                    sv_data.tm_flags_dlc =
                        FlagSet::<{ gen9_sv::TM_FLAG_BYTE_LENGTH_DLC }>::default();
                }
            }
        }
    }

    // Legends Z-A

    #[wasm_bindgen(getter = tmFlagsLzaBase)]
    pub fn tm_flags_lza_base_wasm(&self) -> Option<Vec<u8>> {
        self.tm_flags_lza_base()
            .map(|arr| arr.bytes().copied().collect())
    }

    #[wasm_bindgen(setter = tmFlagsLzaBase)]
    pub fn set_tm_flags_lza_base_wasm(&mut self, value: Option<Vec<u8>>) {
        self.set_tm_flags_lza_base(
            value.map(|vec| FlagSet::from_bytes(*array_ref![vec, 0, LZA_BASE_TM_BYTES])),
        )
    }

    #[wasm_bindgen(getter = tmFlagsLzaDlc)]
    pub fn tm_flags_lza_dlc_wasm(&self) -> Option<Vec<u8>> {
        Some(self.lza_data?.tm_flags_dlc.to_bytes().to_vec())
    }

    #[wasm_bindgen(setter = tmFlagsLzaDlc)]
    pub fn set_tm_flags_lza_dlc_wasm(&mut self, value: Option<Vec<u8>>) {
        match value {
            Some(flags) => {
                let mut new_bytes = [0u8; LZA_DLC_TM_BYTES];
                new_bytes.copy_from_slice(&flags);
                self.lza_data.get_or_insert_default().tm_flags_dlc =
                    FlagSet::<LZA_DLC_TM_BYTES>::from_bytes(new_bytes);
            }
            None => {
                if let Some(lza_data) = &mut self.lza_data {
                    lza_data.tm_flags_dlc = FlagSet::default();
                }
            }
        }
    }

    #[wasm_bindgen(getter = plusMoveFlags)]
    pub fn plus_move_flags_lza_wasm(&self) -> Option<PlusMoveFlags> {
        Some(self.lza_data?.plus_moves)
    }

    #[wasm_bindgen(setter = plusMoveFlags)]
    pub fn set_plus_move_flags_lza_wasm(&mut self, value: Option<PlusMoveFlags>) {
        match value {
            Some(plus_moves) => self.lza_data.get_or_insert_default().plus_moves = plus_moves,
            None => {
                if let Some(lza_data) = &mut self.lza_data {
                    lza_data.plus_moves = PlusMoveFlags::default();
                }
            }
        }
    }

    #[wasm_bindgen(js_name = isPlusMove)]
    pub fn is_plus_move(&self, move_id: u16) -> bool {
        self.lza_data
            .is_some_and(|lza_data| lza_data.plus_moves.is_plus_move(move_id))
    }

    #[wasm_bindgen(js_name = toByteArray)]
    pub fn to_bytes_wasm(&self) -> Vec<u8> {
        self.to_bytes()
    }

    #[wasm_bindgen(js_name = getSectionBytes)]
    pub fn get_section_bytes_js(&self) -> std::result::Result<js_sys::Object, JsValue> {
        let obj = js_sys::Object::new();

        js_sys::Reflect::set(
            &obj,
            &JsValue::from("MainData"),
            &JsValue::from(self.main_data.to_bytes()),
        )?;
        add_section_bytes_to_js_object(&obj, &self.gameboy_data)?;
        add_section_bytes_to_js_object(&obj, &self.gen45_data)?;
        add_section_bytes_to_js_object(&obj, &self.gen67_data)?;
        add_section_bytes_to_js_object(&obj, &self.swsh_data)?;
        add_section_bytes_to_js_object(&obj, &self.la_data)?;
        add_section_bytes_to_js_object(&obj, &self.sv_data)?;
        add_section_bytes_to_js_object(&obj, &self.plugin_data)?;

        Ok(obj)
    }

    // Past Handlers
    #[wasm_bindgen(getter = handlers)]
    pub fn handlers_js(&self) -> Vec<PastHandlerDataV2> {
        self.handler_data.clone()
    }

    #[wasm_bindgen(js_name = matchingUnknownHandler)]
    pub fn matching_unknown_handler_js(
        &mut self,
        name: String,
        gender: BinaryGender,
    ) -> Option<PastHandlerDataV2> {
        let sized_string = SizedUtf16String::<26>::from(name);
        self.handler_data
            .iter()
            .find(|h| h.unknown_trainer_data_matches(&sized_string, gender))
            .cloned()
    }

    #[wasm_bindgen(js_name = findKnownHandler)]
    pub fn find_known_handler_js(
        &mut self,
        tid: u16,
        sid: u16,
        game: OriginGame,
        plugin: Option<String>,
    ) -> Option<PastHandlerDataV2> {
        self.handler_data
            .iter()
            .find(|h| h.known_trainer_data_matches(tid, sid, game, &plugin))
            .cloned()
    }

    #[wasm_bindgen(js_name = registerHandler)]
    pub fn register_handler_js(
        &mut self,
        handler: TrainerData,
        plugin: Option<String>,
    ) -> DataUpdated {
        self.register_handler(handler, plugin)
    }

    // Species/Form metadata

    #[wasm_bindgen(getter = type1Index)]
    pub fn type1_index_wasm(&self) -> u8 {
        self.get_form_metadata().type_1_index()
    }

    #[wasm_bindgen(getter = type2Index)]
    pub fn type2_index_wasm(&self) -> Option<u8> {
        self.get_form_metadata().type_2_index()
    }

    // Notes
    #[wasm_bindgen(getter = notes)]
    pub fn notes_js(&self) -> Option<String> {
        Some(self.notes.clone()?.0)
    }

    #[wasm_bindgen(setter = notes)]
    pub fn set_notes_js(&mut self, value: Option<String>) {
        match value {
            Some(notes) => self.notes = Some(Notes(notes)),
            None => self.notes = None,
        }
    }

    // Display Color (CSS color string like '#ff0000' or 'rgba(255, 0, 0, 0.5)')
    #[wasm_bindgen(getter = displayColor)]
    pub fn display_color(&self) -> Option<String> {
        Some(rgb_to_display_color(self.main_data.display_color_rgb?))
    }

    #[wasm_bindgen(setter = displayColor)]
    pub fn set_display_color(&mut self, value: Option<String>) {
        self.main_data.display_color_rgb =
            value.and_then(|color| parse_display_color_to_rgb(&color));
    }

    // Tags (Vec of label, color, icon)
    #[wasm_bindgen(getter = tags)]
    pub fn tags(&self) -> JsValue {
        serde_wasm_bindgen::to_value(&self.tags.clone().unwrap_or_default().0).unwrap()
    }

    /// Set or clear the tags by passing a serialized JSON string or an empty array.
    #[wasm_bindgen(js_name = setTags)]
    pub fn set_tags(&mut self, tags_js: JsValue) {
        if let Ok(vec) = serde_wasm_bindgen::from_value::<Vec<MonTag>>(tags_js) {
            if vec.is_empty() {
                self.tags = None;
            } else {
                self.tags = Some(MonTags(vec));
            }
        }
    }

    // Most Recent save
    #[wasm_bindgen(getter = mostRecentSaveWasm)]
    pub fn most_recent_save_js(&self) -> Option<MostRecentSave> {
        self.most_recent_save.clone()
    }

    #[wasm_bindgen(getter = startedTrackingSeconds)]
    pub fn started_tracking_seconds_js(&self) -> Option<u64> {
        self.get_started_tracking_seconds().map(NonZeroU64::get)
    }

    #[wasm_bindgen(setter = startedTrackingSeconds)]
    pub fn set_started_tracking_seconds_js(&mut self, seconds: u64) {
        self.main_data.started_tracking_seconds = NonZeroU64::new(seconds)
    }

    // Original Data
    #[wasm_bindgen(getter = originalData)]
    pub fn original_data_js(&self) -> Option<OriginalDataJs> {
        self.original_data.as_ref().map(|d| OriginalDataJs {
            tag: d.tag(),
            data: d.data_as_bytes().to_vec(),
        })
    }

    #[wasm_bindgen(js_name = trySetOriginalData)]
    pub fn try_set_original_data_js(&mut self, tag: pkm_bytes::Tag, data: Vec<u8>) -> Result<()> {
        let pkm_bytes = StoredPkmBytes::new(tag, &data)?;

        self.original_data = Some(OriginalBackup::new(pkm_bytes));
        Ok(())
    }

    // Calculated
    #[wasm_bindgen(js_name = isShinyWasm)]
    pub fn is_shiny_js(&self) -> bool {
        self.main_data.is_shiny()
    }

    #[wasm_bindgen(js_name = isSquareShinyWasm)]
    pub fn is_square_shiny_js(&self) -> bool {
        self.main_data.is_square_shiny()
    }

    // Helpers
    #[wasm_bindgen(js_name = tradeToSaveWasm)]
    pub fn trade_to_save_js(&mut self, game: OriginGame) {
        if game.is_gameboy() && self.gameboy_data.is_none() {
            self.gameboy_data = Some(GameboyData::from_main_data(&self.main_data));
        }
    }

    #[wasm_bindgen(js_name = setRecentSaveWasm)]
    pub fn set_recent_save_js(
        &mut self,
        game: OriginGame,
        trainer_id: u16,
        secret_id: u16,
        trainer_name: String,
        save_path: String,
    ) {
        self.set_recent_save(game, trainer_id, secret_id, trainer_name, save_path)
    }

    #[wasm_bindgen(js_name = getPresentSections)]
    pub fn get_present_sections_js(&self) -> Vec<String> {
        self.to_sectioned_data()
            .all_section_tags()
            .iter()
            .map(|t| t.to_string())
            .collect()
    }

    #[wasm_bindgen(js_name = nicknameMatchesSpecies)]
    pub fn nickname_matches_species_js(&self) -> bool {
        self.nickname_matches_species()
    }

    #[wasm_bindgen(js_name = nicknameMatchesSpeciesIgnoreCase)]
    pub fn nickname_matches_species_ignore_case_js(&self) -> bool {
        self.nickname_matches_species_ignore_case()
    }

    #[wasm_bindgen(js_name = resetNicknameToSpecies)]
    pub fn reset_nickname_to_species_js(&mut self) {
        self.main_data.reset_nickname_to_species();
    }

    #[wasm_bindgen(js_name = abilityWasChanged)]
    pub fn ability_was_changed_js(&self) -> bool {
        self.ability_was_changed()
    }

    #[wasm_bindgen(js_name = revertAbilityByNum)]
    pub fn revert_ability_by_num_js(&mut self) {
        self.main_data.revert_ability_by_num()
    }

    #[wasm_bindgen(js_name = calculateChecksum)]
    pub fn get_xor_checksum_u32_js(&self) -> u32 {
        let checksum = crate::checksum::checksum_u64_le(&self.to_bytes());
        let front = checksum as u32;
        let back = (checksum >> u32::BITS) as u32;

        front ^ back
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
pub struct OriginalDataJs {
    pub tag: pkm_bytes::Tag,
    #[wasm_bindgen(getter_with_clone)]
    pub data: Vec<u8>,
}

#[cfg(feature = "wasm")]
fn add_section_bytes_to_js_object<T: DataSection<ErrorType = Error>>(
    obj: &js_sys::Object,
    section: &Option<T>,
) -> std::result::Result<(), JsValue> {
    if let Some(section) = section
        && !section.is_empty()
    {
        js_sys::Reflect::set(
            obj,
            &JsValue::from(T::TAG.to_string()),
            &JsValue::from(section.to_bytes()),
        )?;
    }
    Ok(())
}

impl PkmBytes for OhpkmV2 {
    const BOX_SIZE: usize = 0;

    const PARTY_SIZE: usize = 0;

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        match Self::from_bytes(bytes) {
            Ok(ohpkm) => Ok(ohpkm),
            Err(err) => Err(Error::other(&err.to_string())),
        }
    }

    fn write_box_bytes(&self, dest: &mut [u8]) {
        let bytes = self.to_box_bytes();
        dest.copy_from_slice(&bytes);
    }

    fn to_box_bytes(&self) -> Box<[u8]> {
        self.to_bytes().into_boxed_slice()
    }
}

impl HasSpeciesAndForm for OhpkmV2 {
    fn get_species_metadata(&self) -> &'static pkm_rs_resources::species::SpeciesMetadata {
        self.main_data.species_and_form.get_species_metadata()
    }

    fn get_form_metadata(&self) -> &'static pkm_rs_resources::species::FormMetadata {
        self.main_data.species_and_form.get_form_metadata()
    }

    fn calculate_level(&self) -> u8 {
        self.get_species_metadata()
            .experience_growth
            .calculate_level(self.main_data.exp)
    }
}

impl IsShiny for OhpkmV2 {
    fn is_shiny(&self) -> bool {
        self.main_data.is_shiny()
    }

    fn is_square_shiny(&self) -> bool {
        self.main_data.is_square_shiny()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    #[test]
    fn build_all_ohpkms() -> std::result::Result<(), String> {
        let path = Path::new("test-files").join("pkm-files").join("ohpkm");
        for entry in std::fs::read_dir(path).unwrap() {
            let entry = entry.unwrap();
            if !entry
                .file_name()
                .into_string()
                .map(|s| s.ends_with(".ohpkm"))
                .unwrap_or(false)
            {
                continue;
            }

            let data = std::fs::read(entry.path()).unwrap();
            OhpkmV2::from_bytes(&data).map_err(|e| {
                format!(
                    "failed to build ohpkm file {}: {e}",
                    entry.path().file_name().unwrap().to_string_lossy()
                )
            })?;
        }
        Ok(())
    }
}
