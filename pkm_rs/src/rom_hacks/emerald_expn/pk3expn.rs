use crate::checksum::Checksum;
use crate::ohpkm::extra_form::ExtraFormIndex;
use crate::result::{Error, Result, StdResult};
use crate::rom_hacks::emerald_expn::pk3expn_zerocopy::{
    Pk3ExpnData0x1B, Pk3ExpnData0x1BZcpy, Pk3ExpnData0x1E, Pk3ExpnData0x1EZcpy, Pk3ExpnData0x2A,
    Pk3ExpnData0x2AZcpy, Pk3ExpnData0x2C, Pk3ExpnData0x2CZcpy, Pk3ExpnData0x4C,
    Pk3ExpnData0x4CZcpy, Pk3ExpnData0x12, Pk3ExpnData0x12Zcpy, Pk3ExpnData0x13,
    Pk3ExpnData0x13Zcpy, Pk3ExpnData0x20, Pk3ExpnData0x20Zcpy, Pk3ExpnData0x24,
    Pk3ExpnData0x24Zcpy, Pk3ExpnData0x34, Pk3ExpnData0x34Zcpy, Pk3ExpnData0x46,
    Pk3ExpnData0x46Zcpy, Pk3ExpnData0x48, Pk3ExpnData0x48Zcpy, TeraTypeEmeraldExpn,
};
use crate::strings::{Gen3Encoding, Gen3NicknameString, Gen3TrainerString};
use crate::traits::{HasSpeciesAndForm, IsShiny, PkmBytes};

use super::conversion::species::pokemon_index::SpeciesEmeraldExpn;
use super::pk3expn_buffer::Pk3ExpnBoxRaw;

use pkm_rs_resources::ball::Ball;
use pkm_rs_resources::items::Item;
use pkm_rs_resources::items::types_extra::ItemEmeraldExpn;
use pkm_rs_resources::lookup;
use pkm_rs_resources::moves::MoveSlots;
use pkm_rs_resources::natures::NatureIndex;
use pkm_rs_resources::ribbons::Gen3RibbonSet;
use pkm_rs_resources::species::{BaseForm, SpeciesForm};
use pkm_rs_types::{
    AbilityNumber, BinaryGender, ContestStats, Gender, HyperTraining, Ivs, Language,
    MarkingsFourShapes, NationalDex, OriginGame, Pokerus, Stats8, Stats16Le, TeraType,
};

use serde::Serialize;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;
use zerocopy::{FromZeros, transmute_ref};

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = Pk3ExpnWasm))]
#[derive(Debug, Default, Serialize, Clone, Copy)]
pub struct Pk3Expn {
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub pokemon_index: SpeciesEmeraldExpn,
    pub checksum: u16,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub held_item_index: Option<ItemEmeraldExpn>,
    pub trainer_id: u16,
    pub secret_id: u16,
    pub exp: u32,
    pub has_species_data: bool,
    pub is_bad_egg: bool,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub ability_num: AbilityNumber,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub markings: MarkingsFourShapes,
    pub personality_value: u32,
    pub is_fateful_encounter: bool,
    pub gender: Gender,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub evs: Stats8,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub contest: ContestStats,
    pub pokerus: Pokerus,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub ribbons: Gen3RibbonSet,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub nickname: Gen3NicknameString<12>,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub moves: MoveSlots,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub ivs: Ivs,
    pub is_egg: bool,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub trainer_name: Gen3TrainerString<7>,
    pub trainer_friendship: u8,
    pub met_location_index: u8,
    pub ball: Ball,
    pub met_level: u8,
    pub trainer_gender: BinaryGender,
    pub game_of_origin: OriginGame,
    pub language: Language,
    pub is_shiny: bool,
    pub is_shadow: bool,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub hyper_training: HyperTraining,
    pub dynamax_level: u8,
    pub can_gigantamax: bool,
    pub mint_nature: NatureIndex,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub tera_type: TeraTypeEmeraldExpn,
    pub status_condition: u32,
    pub stat_level: u8,
    pub current_hp: u16,
    #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
    pub stats: Stats16Le,
}

impl Pk3Expn {
    // ------------------------------------------------------------------
    // Deserialise from a Pk3ExpnBuffer (byte slice wrapper with field accessors)
    // ------------------------------------------------------------------

    //pub fn from_buffer(buf: &Pk3ExpnBoxBuffer) -> Result<Self> {
    //    let pokemon_index = buf.species()?;
    //    let personality_value = buf.personality_value.get();
    //    let language = buf.language()?;
    //    let str_encoding = Gen3Encoding::from_language(language);

    //    let mut mon = Pk3Expn {
    //        pokemon_index,
    //        checksum: buf.checksum.get(),
    //        held_item_index: ItemEmeraldExpn::new(buf.held_item_index()),
    //        trainer_id: buf.trainer_id.get(),
    //        secret_id: buf.secret_id.get(),
    //        exp: buf.exp(),
    //        has_species_data: buf.has_species(),
    //        is_bad_egg: buf.is_bad_egg(),
    //        ability_num: buf.ability_num()?,
    //        markings: buf.markings(),
    //        personality_value,
    //        is_fateful_encounter: buf.is_fateful_encounter(),
    //        gender: pokemon_index
    //            .to_national_dex()
    //            .base_form()
    //            .get_form_metadata()
    //            .gender_from_pid(personality_value),
    //        evs: buf.evs(),
    //        contest: buf.contest(),
    //        pokerus: buf.pokerus(),
    //        //ribbons: buf.ribbons(),
    //        nickname: buf.nickname(str_encoding),
    //        //moves: buf.move_slots(),
    //        ivs: buf.ivs(),
    //        is_egg: buf.is_egg_flag_2(),
    //        trainer_name: buf.trainer_name(str_encoding),
    //        trainer_friendship: buf.friendship,
    //        met_location_index: buf.met_location_index,
    //        ball: buf.ball(),
    //        met_level: buf.met_level(),
    //        trainer_gender: buf.trainer_gender(),
    //        game_of_origin: buf.game_of_origin(),
    //        language,
    //        is_shiny: buf.is_shiny(),
    //        is_shadow: buf.is_shadow(),
    //        //hyper_training: buf.hyper_training(),
    //        dynamax_level: buf.dynamax_level(),
    //        can_gigantamax: buf.can_gigantamax(),
    //        mint_nature: buf.mint_nature()?,
    //        tera_type: buf.tera_type(),
    //        ..Default::default()
    //    };

    //    //mon.stat_level = mon.calculate_level();
    //    //mon.stats = mon.calculate_stats();
    //    mon.current_hp = mon.stats.hp;

    //    Ok(mon)
    //}

    pub fn to_box_bytes(&self) -> Result<Box<[u8; super::BOX_SIZE]>> {
        let box_data = Pk3ExpnBoxRaw::try_from(self)?;
        let bytes_ref: &[u8; super::BOX_SIZE] = transmute_ref!(&box_data);

        Ok(Box::new(*bytes_ref))
    }

    pub fn get_national_dex(&self) -> NationalDex {
        self.pokemon_index.to_national_dex()
    }

    pub fn species_and_form(&self) -> SpeciesForm {
        SpeciesForm::new_valid_ndex(self.get_national_dex(), self.pokemon_index.to_form_index())
            .expect("Emerald Expn. form is valid")
    }

    pub fn extra_form_index(&self) -> Option<ExtraFormIndex> {
        self.pokemon_index.to_extra_form_index()
    }

    pub fn is_nicknamed(&self) -> bool {
        self.nickname.to_string()
            != lookup::species_name(self.get_national_dex(), self.language).to_uppercase()
    }

    //pub fn calculate_checksum(&self) -> u16 {
    //    let mut bytes = [0u8; Self::BOX_SIZE];
    //    self.write_box_bytes(&mut bytes);
    //    Pk3ExpnBoxBuffer::box_span(&bytes).calculate_checksum()
    //}

    //pub fn refresh_checksum(&mut self) {
    //    self.checksum = self.calculate_checksum();
    //}

    pub fn nature(&self) -> NatureIndex {
        NatureIndex::new_from_modulo(self.personality_value)
    }

    pub fn modern_held_item(&self) -> Option<Item> {
        self.held_item_index?.to_modern()
    }
}

impl PkmBytes for Pk3Expn {
    const BOX_SIZE: usize = super::BOX_SIZE;
    const PARTY_SIZE: usize = super::PARTY_SIZE;

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        todo!()
    }

    fn write_box_bytes(&self, bytes: &mut [u8]) {
        if bytes.len() != super::BOX_SIZE {
            return;
        }
    }
}

impl TryFrom<&Pk3Expn> for Pk3ExpnBoxRaw {
    type Error = crate::result::Error;

    fn try_from(value: &Pk3Expn) -> StdResult<Self, Self::Error> {
        let nickname_raw = value.nickname.bytes();
        let mut nickname_first_10_raw = [0u8; 10];
        nickname_first_10_raw.copy_from_slice(&nickname_raw[..10]);

        Ok(Self {
            personality_value: value.personality_value.into(),
            trainer_id: value.trainer_id.into(),
            secret_id: value.secret_id.into(),
            nickname_first_10_raw,
            data_0x12: Pk3ExpnData0x12Zcpy(
                Pk3ExpnData0x12::new()
                    .with_language(value.language as u8)
                    .with_mint_nature(value.mint_nature.to_byte())
                    .into_bits(),
            ),
            data_0x13: Pk3ExpnData0x13Zcpy(
                Pk3ExpnData0x13::new()
                    .with_is_bad_egg(value.is_bad_egg)
                    .with_has_species(value.has_species_data)
                    //.with_is_egg(value.is_egg)
                    //.with_block_box_rs()
                    //.with_days_since_form_change()
                    .into_bits(),
            ),
            trainer_name: value.trainer_name.bytes(),
            data_0x1b: Pk3ExpnData0x1BZcpy(
                Pk3ExpnData0x1B::new()
                    .with_markings(value.markings.to_byte())
                    //.with_compressed_status()
                    .into_bits(),
            ),
            checksum: value.checksum.into(),
            data_0x1e: Pk3ExpnData0x1EZcpy(
                Pk3ExpnData0x1E::new()
                    //.with_hp_lost()
                    .with_is_shiny(value.is_shiny)
                    .into_bits(),
            ),
            data_0x20: Pk3ExpnData0x20Zcpy(
                Pk3ExpnData0x20::new()
                    //.with_species_index(value.pokemon_index.to_le_bytes())
                    .with_tera_type(value.tera_type.0)
                    //.with_held_item_index(value.held_item_index?.to_le_bytes())
                    .into_bits(),
            ),
            data_0x24: Pk3ExpnData0x24Zcpy(
                Pk3ExpnData0x24::new()
                    .with_experience(value.exp.into())
                    .with_nickname_char_11(nickname_raw[10])
                    .into_bits(),
            ),
            //pp_ups: value.moves.,
            friendship: value.trainer_friendship,
            data_0x2a: Pk3ExpnData0x2AZcpy(
                Pk3ExpnData0x2A::new()
                    .with_ball(value.ball as u8)
                    .with_nickname_char_12(nickname_raw[11])
                    .into_bits(),
            ),
            data_0x2c: Pk3ExpnData0x2CZcpy(
                Pk3ExpnData0x2C::new()
                    //.with_move_1()
                    //.with_evolution_tracker_1()
                    //.with_move_2()
                    //.with_evolution_tracker_2()
                    //.with_move_3()
                    //.with_evolution_tracker_3()
                    //.with_move_4()
                    //.with_evolution_tracker_4()
                    .with_hyper_trained_hp(value.hyper_training.hp)
                    .with_hyper_trained_atk(value.hyper_training.atk)
                    .into_bits(),
            ),
            data_0x34: Pk3ExpnData0x34Zcpy(
                Pk3ExpnData0x34::new()
                    //.with_pp_1()
                    .with_hyper_trained_def(value.hyper_training.def)
                    //.with_pp_2()
                    .with_hyper_trained_spe(value.hyper_training.spe)
                    //.with_pp_3()
                    .with_hyper_trained_spa(value.hyper_training.spa)
                    //.with_pp_4()
                    .with_hyper_trained_spd(value.hyper_training.spd)
                    .into_bits(),
            ),
            evs: value.evs.into(),
            contest: value.contest.into(),
            pokerus: value.pokerus.to_byte(),
            met_location_index: value.met_location_index,
            data_0x46: Pk3ExpnData0x46Zcpy(
                Pk3ExpnData0x46::new()
                    .with_met_level(value.met_level)
                    .with_game_of_origin(value.game_of_origin as u8)
                    .with_dynamax_level(value.dynamax_level)
                    .with_trainer_gender(value.trainer_gender.to_byte() != 0)
                    .into_bits(),
            ),
            data_0x48: Pk3ExpnData0x48Zcpy(
                Pk3ExpnData0x48::new()
                    //.with_ivs()
                    .with_is_egg(value.is_egg)
                    .with_can_gigantamax(value.can_gigantamax)
                    .into_bits(),
            ),
            data_0x4c: Pk3ExpnData0x4CZcpy(
                Pk3ExpnData0x4C::new()
                    //.with_ribbons()
                    .with_is_shadow(value.is_shadow)
                    .with_ability_num(value.ability_num.to_byte())
                    .with_is_fateful_encounter(value.is_fateful_encounter)
                    .into_bits(),
            ),
            ..Default::default()
        })
    }
}

impl HasSpeciesAndForm for Pk3Expn {
    fn get_species_metadata(&self) -> &'static pkm_rs_resources::species::SpeciesMetadata {
        self.species_and_form().get_species_metadata()
    }

    fn get_form_metadata(&self) -> &'static pkm_rs_resources::species::FormMetadata {
        todo!()
    }

    fn calculate_level(&self) -> u8 {
        todo!()
    }
}

impl IsShiny for Pk3Expn {
    // TODO: check accuracy

    fn is_shiny(&self) -> bool {
        self.is_shiny
            || pkm_rs_types::shiny_xor_value(
                self.personality_value,
                self.trainer_id,
                self.secret_id,
            ) < 8
    }

    fn is_square_shiny(&self) -> bool {
        pkm_rs_types::shiny_xor_value(self.personality_value, self.trainer_id, self.secret_id) == 0
    }
}
