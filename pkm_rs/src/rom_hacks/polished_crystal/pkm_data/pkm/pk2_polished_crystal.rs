use crate::convert_strategy::ConvertStrategy;
use crate::result::{Error, Result};
use pkm_rs_resources::polished_crystal::form::polished_form_index::NationalFormIndex;
use crate::traits::{HasSpeciesAndForm, PkmBytes};
#[cfg(feature = "wasm")]
use pkm_rs_types::JsResult;

use pkm_rs_derive::IsShinyPolishedCrystal;
use pkm_rs_resources::natures::NatureIndex;
use pkm_rs_resources::species::FormMetadata;
use pkm_rs_resources::species::SpeciesForm as NationalSpeciesForm;
use pkm_rs_resources::species::SpeciesMetadata;
use pkm_rs_resources::species::{get_ndex_species_metadata, SpeciesForm};
use pkm_rs_resources::stats;
use pkm_rs_types::{AbilityNumber, BinaryGender, Dvs, Gender, MarkingsSixShapesColors, PokeDate};
use pkm_rs_types::{
    HyperTraining, Language, OriginGame, Pokerus, Stats16Le, Stats8, TryIntoTs, TsResult,
};
use serde::Serialize;
use strum::EnumProperty;
use tsify::Ts;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
use crate::checksum::{Checksum, RefreshChecksum};
#[cfg(feature = "wasm")]
use crate::ohpkm::{OhpkmConvert, OhpkmV2};
use crate::rom_hacks::polished_crystal::items::national_item_index::{convert_national_to_polished_item_index, NationalItemIndex};
use crate::rom_hacks::polished_crystal::items::polished_item_index::convert_polished_to_national_item_index;
use pkm_rs_resources::polished_crystal::polished_pkm_form::PolishedPkmForm;
use pkm_rs_resources::polished_crystal::form::polished_pkm_species_and_form::convert_to_polished_form_index;
use pkm_rs_resources::polished_crystal::form::polished_pkm_species_and_form::PolishedPkmSpeciesAndForm;
use crate::rom_hacks::polished_crystal::pkm_data::moves::polished_crystal_move_slot::MovesWithOnlyPPUp;
#[cfg(feature = "wasm")]
use crate::rom_hacks::polished_crystal::pkm_data::pkm::pk2_polished_crystal_buffer::{
    PK2PolishedCrystalBuffer, PK2PolishedCrystalBufferMut,
};
use pkm_rs_resources::polished_crystal::polished_pkm_species::PolishedPkmSpecies;
use crate::rom_hacks::polished_crystal::trainer_data::PolishedCrystalPlayerName;
#[cfg(feature = "wasm")]
use pkm_rs_resources::abilities::AbilityIndexWasm;
use pkm_rs_resources::ball::Ball;
use pkm_rs_resources::polished_crystal::polished_abilities::PolishedAbility;
use pkm_rs_resources::polished_crystal::polished_crystal_moves::PolishedCrystalMove;
use pkm_rs_resources::polished_crystal::polished_pkm_form_to_abilities_mapping::POLISHED_PKM_FORM_TO_ABILITIES_MAPPING;
use pkm_rs_types::OriginGame::PolishedCrystal;
use pkm_rs_types::polished_crystal_ivs::PolishedCrystalIvs;
#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
use pkm_rs_types::strings::polished_crystal_string::PolishedCrystalString;
use crate::location::Location;
use crate::rom_hacks::polished_crystal::pkm_data::ball::polished_ball::PolishedBall;

const MON_NICKNAME_LENGTH: usize = 10;
pub type PolishedCrystalMonNicknameString = PolishedCrystalString<MON_NICKNAME_LENGTH>;

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = PK2PolishedCrystalWasm))]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Default, Serialize, Clone, Copy, IsShinyPolishedCrystal)]
pub struct PK2PolishedCrystal {

    /**
    * This needs to be stored as a National SpeciesAndForm structure, not as a POLISHED one.
    */
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub species_and_form: NationalSpeciesForm,

    /**
    * Stored as the national item index number, NOT the polished index numnber.
    */
    pub held_item_index: u16,
    pub trainer_id: u16,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub ability: PolishedAbility,

    pub exp: u32,

    pub nature: NatureIndex,
    pub gender: Gender,

    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub evs: Stats8,
    pub pokerus: Pokerus,
    pub time_of_day_index_caught: u8,

    // Placeholder value, since secret IDs don't exist in this game.
    pub secret_id: u16,

    // Placeholder value, since personality values don't exist in this game.
    pub personality_value: u32,

    pub is_egg: bool,
    pub handler_friendship: u8,
    pub trainer_friendship: u8,

    // egg_date and met_date are both blank because we don't keep track of them.
    pub egg_date: Option<PokeDate>,
    pub met_date: Option<PokeDate>,
    pub egg_location_index: u16,
    pub location_index_caught: u16,
    pub level_current: u8,
    pub level_caught: u8,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub hyper_training: HyperTraining,
    pub game_of_origin: OriginGame,
    pub language: Language,
    pub status_condition: u32,
    #[cfg_attr(feature = "randomize", randomize(skip))]
    pub stat_level: u8,
    #[cfg_attr(feature = "randomize", randomize(skip))]
    pub current_hp: u16,
    #[cfg_attr(feature = "randomize", randomize(skip))]
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub stats: Stats16Le,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub ivs: PolishedCrystalIvs,
    pub shininess: bool,
    pub dvs: Dvs,

    pub nickname: PolishedCrystalMonNicknameString,

    pub ot_nickname: PolishedCrystalPlayerName,

    // Placeholder, non-used fields
    pub trainer_gender: BinaryGender,
    pub encryption_constant: u32,
    pub sanity: u16,
    pub checksum: u16,

    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub markings: MarkingsSixShapesColors,
    pub ability_number: AbilityNumber,
    pub moves: MovesWithOnlyPPUp,
    pub ball: Ball,

    // Potentially unused
    pub met_level : u8,

    // For determining shininess:
    pub shininess_ability_nature_byte : u8
}


#[cfg(feature = "wasm")]
impl PK2PolishedCrystal {

    // ------------------------------------------------------------------
    // Deserialise from a PK2PolishedCrystalBuffer (the single source of all byte offsets).
    // This is specifically for a BOX mon, and is NOT for a party mon yet.
    // ------------------------------------------------------------------
    pub fn from_buffer<S: AsRef<[u8]>>(buf: &PK2PolishedCrystalBuffer<S>) -> Result<Self> {
        let ability_index = buf.ability_index_raw();
        let species_and_form = buf.species_and_form()?;


        let ivs = buf.ivs();
        let mut mon = PK2PolishedCrystal {

            // Should be stored relative to Polished Crystal's dex.
            species_and_form: species_and_form.convert_to_national_species_and_form(),

            // Convert from polished item index to national item index.
            held_item_index: convert_polished_to_national_item_index(buf.held_item_index()).unwrap_or(NationalItemIndex::from(0)).get().unwrap(),
            trainer_id: buf.trainer_id(),
            moves: buf.pc_mon_move_info(),
            exp: buf.exp(),
            evs: buf.evs(),
            ivs,
            dvs: buf.convert_to_dvs(ivs),
            shininess: buf.shininess(),
            ability: PolishedAbility::get_ability_from_species_and_form(species_and_form, ability_index),
            nature: buf.nature()?,
            shininess_ability_nature_byte: buf.shininess_ability_nature_byte(),
            gender: buf.gender(),
            is_egg: buf.is_egg(),
            handler_friendship: buf.pc_mon_handler_friendship(),
            pokerus: buf.pc_mon_pokerus(),
            time_of_day_index_caught: buf.time_of_day_caught(),
            level_caught: buf.level_caught(),
            ball: Ball::from(buf.polished_ball_caught()),
            location_index_caught: buf.polished_location_caught().into(),
            level_current: buf.pc_mon_level_current(),
            hyper_training: buf.pc_mon_hyper_training(),
            nickname: buf.pc_mon_nickname(),
            ot_nickname: buf.pc_mon_ot_nickname(),
            met_level: buf.met_level(),

            // Primitive representation of AbilityNumber is always 2 * the stored byte
            ability_number: AbilityNumber::from(buf.ability_index_raw() * 2u8),

            // These are all filler values that the Gen 2 games don't keep track of at all.
            trainer_friendship: 0,
            game_of_origin: PolishedCrystal,

            // Polished Crystal only comes in English for the time being.
            language: Language::English,
            status_condition: 0,
            personality_value: 0,
            secret_id: 0,
            encryption_constant: 0,
            sanity: 0,
            checksum: 0,
            markings: Default::default(),
            egg_date: None,
            egg_location_index: 0,
            met_date: None,

            trainer_gender: Default::default(),

            // Placeholder until calculated below.
            current_hp: 0,
            stats: Default::default(),
            stat_level: 0,
        };

        mon.stat_level = mon.calculate_level();
        mon.stats = mon.calculate_stats();
        mon.current_hp = mon.stats.hp;
        mon.ability_number = calculate_ability_number(
            convert_to_polished_species_and_form(&mon.species_and_form), mon.ability);

        Ok(mon)
    }

    pub fn write_to_box_buffer(&self, buf: &mut PK2PolishedCrystalBufferMut) {
        buf.set_species_form_gender_egg_status(&self.species_and_form);


        // In the save file, we used the Polished item index, so convert accordingly from
        // a national index.
        let pol_item_index = NationalItemIndex::from(self.held_item_index);
        buf.set_held_item_index(convert_national_to_polished_item_index(
            Some(pol_item_index)));

        buf.set_trainer_id(self.trainer_id);
        buf.set_exp(self.exp);
        buf.set_shininess_ability_nature(self);
        buf.set_evs(self.evs);
        buf.set_pokerus(self.pokerus);
        buf.set_nickname(&self.nickname);
        buf.set_move_slots(&self.moves);
        buf.set_ivs(&self.ivs);
        buf.set_handler_friendship(self.handler_friendship);

        buf.set_trainer_friendship(self.trainer_friendship);
        buf.set_met_date(None);
        buf.set_polished_ball(PolishedBall::from(self.ball));
        buf.set_hyper_training(self.hyper_training);
    }

    pub fn write_to_party_buffer(&self, buf: &mut PK2PolishedCrystalBufferMut) {
        self.write_to_box_buffer(buf);
    }

    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self> {
        let size = bytes.len();
        match size {
            Self::BOX_SIZE => Self::from_buffer(&PK2PolishedCrystalBuffer::box_span(bytes)),
            Self::PARTY_SIZE => Self::from_buffer(&PK2PolishedCrystalBuffer::party_span(bytes)),
            _ => Err(Error::buffer_size(Self::BOX_SIZE, size)),
        }
    }

    pub fn from_encrypted_bytes(mut bytes: Box<[u8]>) -> Result<Self> {
        Self::from_buffer(PK2PolishedCrystalBuffer::box_or_party_span_mut(&mut bytes).decrypted())
    }

    pub fn to_box_bytes_encrypted(self) -> Box<[u8]> {
        let mut bytes = self.to_box_bytes();
        PK2PolishedCrystalBuffer::box_span_mut(&mut bytes).encrypt();

        bytes
    }

    pub fn calculate_checksum(&self) -> u16 {

        let mut bytes = [0u8; Self::BOX_SIZE];
        self.write_box_bytes(&mut bytes);
        PK2PolishedCrystalBuffer::box_span(&bytes).calculate_checksum()
    }

    pub fn calculate_stats(&self) -> Stats16Le {

        let base_stats = get_base_stats(self.polished_species_and_form());

        stats::calculate_polished_crystal_stats(
            &self.ivs.to_modern_ivs(),
            &self.evs,
            self.calculate_level() as u16,
            self.nature().get_metadata(),
            Some(self.hyper_training),
            base_stats
        )
        .expect("pk2 has valid species/form, present in Polished Crystal data")
    }

    pub fn recalculate_stats(&mut self) {
        self.stats = self.calculate_stats();
    }

    #[allow(unused_variables)]
    pub fn empty_box_slot_bytes(trainer_name: &PolishedCrystalPlayerName) -> Box<[u8]> {
        let mut bytes = Box::new([0u8; Self::BOX_SIZE]);
        let mut buffer = PK2PolishedCrystalBufferMut::box_span_mut(bytes.as_mut_slice());

        buffer.refresh_checksum();

        buffer.encrypt();

        bytes
    }

    pub fn is_empty_slot(bytes: Option<[u8; 49]>) -> bool {
        let owned = bytes.to_owned();

        if owned.is_none() {
            return true
        }

        let mut x = owned.unwrap();
        let buffer = PK2PolishedCrystalBuffer::box_span_mut(&mut x);
        buffer.polished_index_number() == 0
    }

    fn polished_species_and_form(&self) -> PolishedPkmSpeciesAndForm {
        convert_to_polished_species_and_form(&self.species_and_form)
    }

    fn nature(&self) -> NatureIndex {
       self.nature
    }
}

fn calculate_ability_number(species_form: PolishedPkmSpeciesAndForm, ability: PolishedAbility) -> AbilityNumber {

    let form = species_form.form;

    let option = POLISHED_PKM_FORM_TO_ABILITIES_MAPPING[&form].into_iter().position(|x| x == ability);

    AbilityNumber::from(option.unwrap() as u8 * 2u8)
}

fn get_base_stats(polished_species_form: PolishedPkmSpeciesAndForm) -> Stats16Le {

    // Access the fields of the Pokémon
    let pkm_form : PolishedPkmForm = polished_species_form.form;

    let hp = pkm_form.get_int("hp").unwrap() as u16;
    let atk = pkm_form.get_int("atk").unwrap() as u16;
    let def = pkm_form.get_int("def").unwrap() as u16;
    let spa = pkm_form.get_int("spa").unwrap() as u16;
    let spd = pkm_form.get_int("spd").unwrap() as u16;
    let spe = pkm_form.get_int("spe").unwrap() as u16;

    Stats16Le::new(hp, atk, def, spa, spd, spe)
}






#[cfg(feature = "wasm")]
impl PkmBytes for PK2PolishedCrystal {
    const BOX_SIZE: usize = 49;
    const PARTY_SIZE: usize = 260;

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        Self::try_from_bytes(bytes)
    }

    fn write_box_bytes(&self, bytes: &mut [u8]) {
        self.write_to_box_buffer(&mut PK2PolishedCrystalBufferMut::box_span_mut(bytes))
    }

    fn write_party_bytes(&self, bytes: &mut [u8]) {
        let mut buffer = PK2PolishedCrystalBufferMut::party_span_mut(bytes);
        self.write_to_box_buffer(&mut buffer);
        self.write_to_party_buffer(&mut buffer);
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

#[cfg(feature = "wasm")]
impl HasSpeciesAndForm for PK2PolishedCrystal {
    fn get_species_metadata(&self) -> &'static SpeciesMetadata {
        let species_and_form = &self.species_and_form;
        get_ndex_species_metadata(species_and_form.get_ndex())
    }

    fn get_form_metadata(&self) -> &'static FormMetadata {
        let national_species_and_form = &self.species_and_form;
        let national_metadata = national_species_and_form.get_species_metadata();
        &(&national_metadata.forms[
          convert_to_polished_species_and_form(national_species_and_form).form_index.0 as usize])
    }

    fn calculate_level(&self) -> u8 {
        self.get_species_metadata()
            .experience_growth
            .calculate_level(self.exp)
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_class = PK2PolishedCrystalWasm)]
#[allow(clippy::missing_const_for_fn)]
impl PK2PolishedCrystal {
    #[wasm_bindgen(js_name = fromOhpkmBytes)]
    pub fn from_ohpkm_bytes(bytes: Vec<u8>, strategy: Ts<ConvertStrategy>) -> JsResult<Self> {
        let ohpkm = OhpkmV2::from_bytes(&bytes)?;
        Ok(Self::from_ohpkm(&ohpkm, strategy.to_rust()?)?)
    }

    #[wasm_bindgen(js_name = fromDecryptedBytes)]
    pub fn from_bytes_wasm(bytes: Box<[u8]>) -> core::result::Result<Self, JsValue> {
        Self::from_bytes(&bytes).map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = fromEncryptedBytes)]
    pub fn take_from_encrypted_bytes(bytes: Box<[u8]>) -> core::result::Result<Self, JsValue> {
        Self::from_encrypted_bytes(bytes).map_err(JsValue::from)
    }

    #[wasm_bindgen(js_name = toBytes)]
    pub fn get_bytes_wasm(&self) -> Box<[u8]> {
        self.to_box_bytes()
    }

    #[wasm_bindgen(getter = abilityIndex)]
    pub fn ability_index(&self) -> AbilityIndexWasm {
        AbilityIndexWasm::try_from(self.ability as u8)
            .expect("AbilityIndexWasm should accept any valid ability index")
    }

    #[wasm_bindgen(getter)]
    pub fn move_indices(&self) -> Vec<u16> {
        self.moves.indices()
    }

    #[wasm_bindgen(setter)]
    pub fn set_move_indices(&mut self, value: &[u16]) {
        self.moves.set_indices(value);
    }

    #[wasm_bindgen(getter)]
    pub fn move_pp(&mut self) -> Vec<u8> {
        let map = self.moves.iter_mut().map(|x| {
            let option_index = x.polished_move_index.index();
            if (option_index == None) {
                return 0;
            }


            let index : u16 = option_index.unwrap().to_raw();
            PolishedCrystalMove::from(index).get_int("polishedPP").unwrap() as u8
        });
        map.collect::<Vec<u8>>()
    }

    #[wasm_bindgen(getter)]
    pub fn move_pp_ups(&self) -> Vec<u8> {
        self.moves.pp_ups()
    }

    #[wasm_bindgen(setter)]
    pub fn set_move_pp_ups(&mut self, value: &[u8]) {
        self.moves.set_pp_ups(value);
    }

    #[wasm_bindgen]
    pub fn set_species_and_form(
        &mut self,
        national_dex: u16,
        form_index: u16,
    ) -> core::result::Result<(), JsValue> {

        // The Species and form should be stored as the national variants, NOT the Polished
        // variant.
        match NationalSpeciesForm::new(national_dex, form_index) {
            Ok(_species_and_form) => {
                self.species_and_form = _species_and_form;
                Ok(())
            }
            Err(e) => Err(JsValue::from_str(&e.to_string())),
        }
    }


    #[wasm_bindgen(getter = nationalDex)]
    pub fn national_dex_wasm(&self) -> u16 {
        Into::<u16>::into(self.species_and_form.get_ndex())
    }

    #[wasm_bindgen(getter = formIndex)]
    pub fn form_index_wasm(&self) -> u16 {
        Into::<u16>::into(self.species_and_form.get_form_index())
    }

    #[wasm_bindgen(getter = evs)]
    pub fn evs_wasm(&self) -> TsResult<Stats16Le> {
        Stats16Le::from(self.evs).try_into_ts()
    }

    #[wasm_bindgen(getter = ivs)]
    pub fn ivs_wasm(&self) -> TsResult<Stats16Le> {
        Stats16Le::from(self.ivs).try_into_ts()
    }

    #[wasm_bindgen(js_name = toOhpkm)]
    pub fn to_ohpkm(&self) -> Result<OhpkmV2> {
        OhpkmV2::convert_with_backup(self, &self.to_box_bytes())
    }

    #[wasm_bindgen(js_name = isEmptySlot)]
    pub fn is_empty_slot_wasm(bytes: Vec<u8>) -> bool {
        Self::is_empty_slot(Some(<[u8; 49]>::try_from(bytes).unwrap()))
    }

    #[wasm_bindgen(js_name = calculateChecksum)]
    pub fn calculate_checksum_wasm(&self) -> u16 {
        self.calculate_checksum()
    }

    #[wasm_bindgen(js_name = calculateLevel)]
    pub fn calculate_level_wasm(&self) -> u8 {
        self.calculate_level()
    }

    #[wasm_bindgen(js_name = calculateStats)]
    pub fn calculate_stats_wasm(&self) -> TsResult<Stats16Le> {
        self.calculate_stats().try_into_ts()
    }

    #[wasm_bindgen(js_name = recalculateStats)]
    pub fn recalculate_stats_wasm(&mut self) {
        self.recalculate_stats()
    }

    #[wasm_bindgen(getter = hyperTraining)]
    pub fn hyper_training_wasm(&self) -> TsResult<HyperTraining> {
        self.hyper_training.try_into_ts()
    }
}

pub fn convert_to_polished_species_and_form(species_form: &SpeciesForm) -> PolishedPkmSpeciesAndForm {
    let polished_species = PolishedPkmSpecies::from(species_form.get_ndex());
    PolishedPkmSpeciesAndForm::new(
        polished_species,
        convert_to_polished_form_index(&polished_species, NationalFormIndex::from(species_form.get_form_index()))
    )
}

