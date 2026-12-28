use pkm_rs_resources::metadata_source::MetadataSource;
use pkm_rs_resources::ribbons::OpenHomeRibbonSet;
use pkm_rs_resources::species::SpeciesForm;
use pkm_rs_types::{AbilityNumber, Stats16Le};

use super::OhpkmConvert;
use crate::PluginIdentifier;
use crate::convert_strategy::ConvertStrategy;
use crate::convert_strategy::PkmConverter;
use crate::format::PkmFormat;
use crate::gen8::bdsp::luminescent_platinum::convert::LUMI_EXTRA_FORM_MAP;
use crate::gen8::bdsp::{Pb8, Pb8Lumi};
use crate::ohpkm::OhpkmV2;
use crate::ohpkm::data_sections::PluginData;
use crate::ohpkm::data_sections::pkm_bytes::StoredPkmBytes;
use crate::result::{Error, Result};
use crate::traits::HasSpeciesAndForm;
use crate::{gen8, ohpkm};

impl OhpkmConvert for Pb8 {
    fn to_main_data(&self) -> ohpkm::data_sections::MainDataV2 {
        ohpkm::data_sections::MainDataV2 {
            personality_value: self.personality_value,
            encryption_constant: self.encryption_constant,
            species_form: self.species_and_form,
            held_item_index: self.held_item_index,
            trainer_id: self.trainer_id,
            secret_id: self.secret_id,
            exp: self.exp,
            ability_index: self
                .ability_index
                .change_bound()
                .expect("Pb8 max ability <= overall max ability"),
            ability_num: self.ability_num,
            markings: self.markings,
            nature: self.nature,
            mint_nature: if self.mint_nature != self.nature {
                Some(self.mint_nature)
            } else {
                None
            },
            is_fateful_encounter: self.is_fateful_encounter,
            gender: self.gender,
            evs: self.evs,
            contest: self.contest,
            pokerus: self.pokerus,
            contest_memory_count: self.contest_memory_count,
            battle_memory_count: self.battle_memory_count,
            sociability: self.sociability,
            height_scalar: self.height_scalar,
            weight_scalar: self.weight_scalar,
            ribbons: OpenHomeRibbonSet::from_modern(self.ribbons),
            moves: self.moves.to_pp_adjusted(
                MetadataSource::BrilliantDiamondShiningPearl,
                ohpkm::MOVE_METADATA_SOURCE,
            ),
            nickname: self.nickname,
            relearn_moves: self.relearn_moves,
            ivs: self.ivs,
            is_egg: self.is_egg,
            is_nicknamed: self.is_nicknamed,
            handler_name: self.handler_name,
            is_current_handler: self.is_current_handler,
            handler_friendship: self.handler_friendship,
            handler_memory: self.handler_memory,
            handler_gender: self.handler_gender,
            handler_language: self.handler_language,
            enjoyment: self.enjoyment,
            game_of_origin: self.game_of_origin,
            game_of_origin_battle: self.game_of_origin_battle,
            language: self.language,
            form_argument: self.form_argument,
            affixed_ribbon: self.affixed_ribbon,
            trainer_name: self.trainer_name,
            trainer_friendship: self.trainer_friendship,
            trainer_memory: self.trainer_memory,
            egg_date: self.egg_date,
            met_date: self.met_date,
            ball: self.ball,
            egg_location_index: Some(self.egg_location_index),
            met_location_index: self.met_location_index,
            met_level: self.met_level,
            hyper_training: self.hyper_training,
            trainer_gender: self.trainer_gender,
            home_tracker: self.home_tracker,
            ..Default::default()
        }
    }

    fn from_ohpkm(ohpkm: &OhpkmV2, strategy: ConvertStrategy) -> Result<Self> {
        let form_metadata = ohpkm.get_form_metadata();
        let converter = PkmConverter::new(PkmFormat::PB8, strategy);
        let met_data = converter.met_data(ohpkm);

        let ability_index = if let Some(current_ability) = ohpkm.ability_index().change_bound() {
            current_ability
        } else if let Some(bound_checked) = form_metadata.ability_bounded(ohpkm.ability_num()) {
            bound_checked
        } else if let Some(first_ability) = form_metadata.ability_bounded(AbilityNumber::First) {
            first_ability
        } else {
            return Err(Error::AbilityIndex(
                form_metadata.get_ability(AbilityNumber::First).to_u16(),
            ));
        };

        let mut mon = Self {
            encryption_constant: ohpkm.encryption_constant(),
            sanity: 0,
            checksum: 0,
            species_and_form: ohpkm.species_and_form(),
            held_item_index: ohpkm.held_item_index(),
            trainer_id: ohpkm.trainer_id(),
            secret_id: ohpkm.secret_id(),
            exp: ohpkm.exp(),
            ability_index,
            ability_num: ohpkm.ability_num(),
            markings: ohpkm.markings(),
            personality_value: ohpkm.personality_value(),
            nature: ohpkm.nature(),
            mint_nature: ohpkm.mint_nature(),
            is_fateful_encounter: ohpkm.is_fateful_encounter(),
            gender: ohpkm.gender(),
            evs: ohpkm.evs(),
            contest: ohpkm.contest(),
            pokerus: ohpkm.pokerus(),
            ribbons: ohpkm.ribbons().get_modern().into_iter().collect(),
            sociability: ohpkm.sociability(),
            height_scalar: ohpkm.height_scalar(),
            weight_scalar: ohpkm.weight_scalar(),
            contest_memory_count: ohpkm.contest_memory_count(),
            battle_memory_count: ohpkm.battle_memory_count(),
            form_argument: ohpkm.form_argument(),
            affixed_ribbon: ohpkm.affixed_ribbon(),
            nickname: ohpkm.nickname(),
            moves: ohpkm.moves().to_pp_adjusted(
                ohpkm::MOVE_METADATA_SOURCE,
                MetadataSource::BrilliantDiamondShiningPearl,
            ),
            relearn_moves: ohpkm.relearn_moves(),
            ivs: converter.ivs(ohpkm),
            is_egg: ohpkm.is_egg(),
            is_nicknamed: ohpkm.is_nicknamed(),
            handler_name: ohpkm.handler_name(),
            handler_gender: ohpkm.handler_gender(),
            is_current_handler: ohpkm.is_current_handler(),
            handler_friendship: ohpkm.handler_friendship(),
            handler_memory: ohpkm.handler_memory(),
            handler_language: ohpkm.handler_language(),
            enjoyment: ohpkm.enjoyment(),
            trainer_name: ohpkm.trainer_name(),
            trainer_friendship: ohpkm.trainer_friendship(),
            trainer_memory: ohpkm.trainer_memory(),
            egg_date: ohpkm.egg_date(),
            met_date: ohpkm.met_date(),
            egg_location_index: ohpkm.egg_location_index().unwrap_or(0),
            met_location_index: met_data.location_index,
            ball: ohpkm.ball(), // BDSP handles Hisui balls internally
            met_level: ohpkm.met_level(),
            trainer_gender: ohpkm.trainer_gender(),
            home_tracker: ohpkm.home_tracker(),
            hyper_training: ohpkm.hyper_training(),
            game_of_origin: met_data.origin,
            game_of_origin_battle: ohpkm.game_of_origin_battle(),
            language: ohpkm.language(),
            palma: ohpkm.palma().unwrap_or_default(),
            status_condition: 0,
            stat_level: 0,
            current_hp: 0,
            stats: Stats16Le::default(),
            ..Default::default()
        };

        mon.stat_level = mon.calculate_level();
        mon.stats = mon.calculate_stats();
        mon.current_hp = mon.stats.hp;

        mon.refresh_checksum();

        Ok(mon)
    }

    fn bytes_to_stored(bytes: &[u8]) -> Result<StoredPkmBytes> {
        bytes
            .as_array()
            .ok_or(Error::buffer_size_with_source(
                "Pb8::OhpkmConvert::bytes_to_stored",
                gen8::PK8_PB8_DATA_SIZE,
                bytes.len(),
            ))
            .copied()
            .map(Box::new)
            .map(StoredPkmBytes::Pb8)
    }
}

impl OhpkmConvert for Pb8Lumi {
    fn to_main_data(&self) -> ohpkm::data_sections::MainDataV2 {
        // handle Luminescent Platinum extra forms
        let (ndex, form_index) = self.species_and_form.split();

        let (species_form, extra_form) =
            match LUMI_EXTRA_FORM_MAP.get_by_left(&(ndex as u16, form_index)) {
                Some(&(ndex, form_index, extra_form)) => (
                    SpeciesForm::new(ndex, form_index)
                        .expect("LUMI_EXTRA_FORM_MAP maps to a valid extra form"),
                    extra_form,
                ),
                None => (self.species_and_form, None),
            };

        ohpkm::data_sections::MainDataV2 {
            personality_value: self.personality_value,
            encryption_constant: self.encryption_constant,
            species_form,
            held_item_index: self.held_item_index,
            trainer_id: self.trainer_id,
            secret_id: self.secret_id,
            exp: self.exp,
            ability_index: self
                .ability_index
                .change_bound()
                .expect("Pb8 max ability <= overall max ability"),
            ability_num: self.ability_num,
            markings: self.markings,
            nature: self.nature,
            mint_nature: if self.mint_nature != self.nature {
                Some(self.mint_nature)
            } else {
                None
            },
            is_fateful_encounter: self.is_fateful_encounter,
            gender: self.gender,
            evs: self.evs,
            contest: self.contest,
            pokerus: self.pokerus,
            contest_memory_count: self.contest_memory_count,
            battle_memory_count: self.battle_memory_count,
            sociability: self.sociability,
            height_scalar: self.height_scalar,
            weight_scalar: self.weight_scalar,
            ribbons: OpenHomeRibbonSet::from_modern(self.ribbons),
            moves: self.moves.to_pp_adjusted(
                MetadataSource::LuminescentPlatinum,
                ohpkm::MOVE_METADATA_SOURCE,
            ),
            nickname: self.nickname,
            relearn_moves: self.relearn_moves,
            ivs: self.ivs,
            is_egg: self.is_egg,
            is_nicknamed: self.is_nicknamed,
            handler_name: self.handler_name,
            is_current_handler: self.is_current_handler,
            handler_friendship: self.handler_friendship,
            handler_memory: self.handler_memory,
            handler_gender: self.handler_gender,
            handler_language: self.handler_language,
            enjoyment: self.enjoyment,
            game_of_origin: self.game_of_origin,
            game_of_origin_battle: self.game_of_origin_battle,
            language: self.language,
            form_argument: self.form_argument,
            affixed_ribbon: self.affixed_ribbon,
            extra_form,
            trainer_name: self.trainer_name,
            trainer_friendship: self.trainer_friendship,
            trainer_memory: self.trainer_memory,
            egg_date: self.egg_date,
            met_date: self.met_date,
            ball: self.ball,
            egg_location_index: Some(self.egg_location_index),
            met_location_index: self.met_location_index,
            met_level: self.met_level,
            hyper_training: self.hyper_training,
            trainer_gender: self.trainer_gender,
            home_tracker: self.home_tracker,
            ..Default::default()
        }
    }

    fn to_plugin_data(&self) -> Option<PluginData> {
        Some(PluginData {
            plugin_origin: PluginIdentifier::LuminescentPlatinum.to_string(),
        })
    }

    fn from_ohpkm(ohpkm: &crate::ohpkm::OhpkmV2, strategy: ConvertStrategy) -> Result<Self> {
        // TODO: handle extra forms
        let form_metadata = ohpkm.get_form_metadata();
        let converter = PkmConverter::new(PkmFormat::PB8, strategy);
        let met_data = converter.met_data(ohpkm);

        let ability_index = if let Some(current_ability) = ohpkm.ability_index().change_bound() {
            current_ability
        } else if let Some(bound_checked) = form_metadata.ability_bounded(ohpkm.ability_num()) {
            bound_checked
        } else if let Some(first_ability) = form_metadata.ability_bounded(AbilityNumber::First) {
            first_ability
        } else {
            return Err(Error::AbilityIndex(
                form_metadata.get_ability(AbilityNumber::First).to_u16(),
            ));
        };

        let mut mon = Self {
            encryption_constant: ohpkm.encryption_constant(),
            sanity: 0,
            checksum: 0,
            species_and_form: ohpkm.species_and_form(),
            held_item_index: ohpkm.held_item_index(),
            trainer_id: ohpkm.trainer_id(),
            secret_id: ohpkm.secret_id(),
            exp: ohpkm.exp(),
            ability_index,
            ability_num: ohpkm.ability_num(),
            markings: ohpkm.markings(),
            personality_value: ohpkm.personality_value(),
            nature: ohpkm.nature(),
            mint_nature: ohpkm.mint_nature(),
            is_fateful_encounter: ohpkm.is_fateful_encounter(),
            gender: ohpkm.gender(),
            evs: ohpkm.evs(),
            contest: ohpkm.contest(),
            pokerus: ohpkm.pokerus(),
            ribbons: ohpkm.ribbons().get_modern().into_iter().collect(),
            sociability: ohpkm.sociability(),
            height_scalar: ohpkm.height_scalar(),
            weight_scalar: ohpkm.weight_scalar(),
            contest_memory_count: ohpkm.contest_memory_count(),
            battle_memory_count: ohpkm.battle_memory_count(),
            form_argument: ohpkm.form_argument(),
            affixed_ribbon: ohpkm.affixed_ribbon(),
            nickname: ohpkm.nickname(),
            moves: ohpkm.moves().to_pp_adjusted(
                ohpkm::MOVE_METADATA_SOURCE,
                MetadataSource::LuminescentPlatinum,
            ),
            relearn_moves: ohpkm.relearn_moves(),
            ivs: converter.ivs(ohpkm),
            is_egg: ohpkm.is_egg(),
            is_nicknamed: ohpkm.is_nicknamed(),
            handler_name: ohpkm.handler_name(),
            handler_gender: ohpkm.handler_gender(),
            is_current_handler: ohpkm.is_current_handler(),
            handler_friendship: ohpkm.handler_friendship(),
            handler_memory: ohpkm.handler_memory(),
            handler_language: ohpkm.handler_language(),
            enjoyment: ohpkm.enjoyment(),
            trainer_name: ohpkm.trainer_name(),
            trainer_friendship: ohpkm.trainer_friendship(),
            trainer_memory: ohpkm.trainer_memory(),
            egg_date: ohpkm.egg_date(),
            met_date: ohpkm.met_date(),
            egg_location_index: ohpkm.egg_location_index().unwrap_or(0),
            met_location_index: met_data.location_index,
            ball: ohpkm.ball(), // BDSP handles Hisui balls internally
            met_level: ohpkm.met_level(),
            trainer_gender: ohpkm.trainer_gender(),
            home_tracker: ohpkm.home_tracker(),
            hyper_training: ohpkm.hyper_training(),
            game_of_origin: met_data.origin,
            game_of_origin_battle: ohpkm.game_of_origin_battle(),
            language: ohpkm.language(),
            palma: ohpkm.palma().unwrap_or_default(),
            status_condition: 0,
            stat_level: 0,
            current_hp: 0,
            stats: Stats16Le::default(),
            ..Default::default()
        };

        mon.stat_level = mon.calculate_level();
        mon.stats = mon.calculate_stats();
        mon.current_hp = mon.stats.hp;

        mon.refresh_checksum();

        Ok(mon)
    }

    fn bytes_to_stored(bytes: &[u8]) -> Result<StoredPkmBytes> {
        bytes
            .as_array()
            .ok_or(Error::buffer_size_with_source(
                "Pb8Lumi::OhpkmConvert::bytes_to_stored",
                gen8::PK8_PB8_DATA_SIZE,
                bytes.len(),
            ))
            .copied()
            .map(Box::new)
            .map(StoredPkmBytes::Pb8Lumi)
    }
}
