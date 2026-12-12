use pkm_rs_resources::ball::Ball;
use pkm_rs_resources::{metadata_source::MetadataSource, ribbons::OpenHomeRibbonSet};
use pkm_rs_types::{AbilityNumber, Stats16Le};

use crate::convert_strategy::ConvertStrategy;
use crate::convert_strategy::PkmConverter;
use crate::format::PkmFormat;
use crate::gen6::Pk6SpeciesForm;
use crate::ohpkm::data_sections::pkm_bytes::StoredPkmBytes;
use crate::result::{Error, Result};
use crate::traits::PkmBytes;
use crate::{gen6::Pk6, ohpkm::OhpkmV2, traits::HasSpeciesAndForm};

use super::OhpkmConvert;
use crate::ohpkm;

impl OhpkmConvert for Pk6 {
    fn to_main_data(&self) -> ohpkm::data_sections::MainDataV2 {
        let (species_form, extra_form) = self.species_form.to_modern_species_form();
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
                .expect("Pk6 max ability <= overall max ability"),
            ability_num: self.ability_num,
            markings: self.markings.into(),
            nature: self.nature,
            is_fateful_encounter: self.is_fateful_encounter,
            gender: self.gender,
            evs: self.evs,
            contest: self.contest,
            pokerus: self.pokerus,
            contest_memory_count: self.contest_memory_count,
            battle_memory_count: self.battle_memory_count,
            ribbons: OpenHomeRibbonSet::from_modern(self.ribbons),
            moves: self.moves.to_pp_adjusted(
                MetadataSource::UltraSunUltraMoon,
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
            handler_affection: self.handler_affection,
            handler_gender: self.handler_gender,
            fullness: self.fullness,
            enjoyment: self.enjoyment,
            game_of_origin: self.game_of_origin,
            console_region: self.console_region,
            language: self.language,
            form_argument: self.form_argument,
            extra_form,
            trainer_name: self.trainer_name,
            trainer_friendship: self.trainer_friendship,
            trainer_memory: self.trainer_memory,
            trainer_affection: self.trainer_affection,
            egg_date: self.egg_date,
            met_date: self.met_date,
            ball: self.ball,
            egg_location_index: if self.egg_location_index == 0 {
                None
            } else {
                Some(self.egg_location_index)
            },
            met_location_index: self.met_location_index,
            met_level: self.met_level,
            trainer_gender: self.trainer_gender,
            ..Default::default()
        }
    }

    fn to_gen_67_data(&self) -> Option<ohpkm::data_sections::Gen67Data> {
        Some(ohpkm::data_sections::Gen67Data {
            training_bag_hits: self.training_bag_hits,
            training_bag: self.training_bag,
            country: self.country,
            region: self.region,
            geolocations: self.geolocations,
            super_training_flags: self.super_training_flags,
            super_training_dist_flags: self.super_training_dist_flags,
            secret_super_training_unlocked: self.secret_super_training_unlocked,
            secret_super_training_complete: self.secret_super_training_complete,
            ..Default::default()
        })
    }

    fn from_ohpkm(ohpkm: &OhpkmV2, strategy: ConvertStrategy) -> Result<Self> {
        let form_metadata = ohpkm.get_form_metadata();
        let converter = PkmConverter::new(PkmFormat::PK6, strategy);
        let met_data = converter.met_data(ohpkm);

        let mut mon = Self {
            encryption_constant: ohpkm.encryption_constant(),
            sanity: 0,
            checksum: 0,
            species_form: Pk6SpeciesForm::from_species_form_extra(
                ohpkm.species_and_form(),
                ohpkm.extra_form_index(),
            )?,
            held_item_index: ohpkm.held_item_index(),
            trainer_id: ohpkm.trainer_id(),
            secret_id: ohpkm.secret_id(),
            exp: ohpkm.exp(),
            ability_index: ohpkm.ability_index().change_bound().unwrap_or(
                form_metadata
                    .ability_bounded(ohpkm.ability_num())
                    .unwrap_or(form_metadata.ability_bounded(AbilityNumber::First).ok_or(
                        Error::AbilityIndex(
                            form_metadata.get_ability(AbilityNumber::First).to_u16(),
                        ),
                    )?),
            ),
            ability_num: ohpkm.ability_num(),
            training_bag: ohpkm.training_bag().unwrap_or_default(),
            training_bag_hits: ohpkm.training_bag_hits().unwrap_or_default(),
            personality_value: ohpkm.personality_value(),
            nature: ohpkm.nature(),
            is_fateful_encounter: ohpkm.is_fateful_encounter(),
            gender: ohpkm.gender(),
            evs: ohpkm.evs(),
            contest: ohpkm.contest(),
            markings: ohpkm.markings().into(),
            pokerus: ohpkm.pokerus(),
            super_training_flags: ohpkm.super_training_flags().unwrap_or_default(),
            ribbons: ohpkm.ribbons().get_modern().into_iter().collect(),
            contest_memory_count: ohpkm.contest_memory_count(),
            battle_memory_count: ohpkm.battle_memory_count(),
            super_training_dist_flags: ohpkm.super_training_dist_flags().unwrap_or_default(),
            form_argument: ohpkm.form_argument(),
            nickname: ohpkm.nickname(),
            moves: ohpkm.moves().to_pp_adjusted(
                ohpkm::MOVE_METADATA_SOURCE,
                MetadataSource::UltraSunUltraMoon,
            ),
            relearn_moves: ohpkm.relearn_moves(),
            secret_super_training_unlocked: ohpkm
                .secret_super_training_unlocked()
                .unwrap_or_default(),
            secret_super_training_complete: ohpkm
                .secret_super_training_complete()
                .unwrap_or_default(),
            ivs: converter.ivs(ohpkm),
            is_egg: ohpkm.is_egg(),
            is_nicknamed: ohpkm.is_nicknamed(),
            handler_name: ohpkm.handler_name(),
            handler_gender: ohpkm.handler_gender(),
            is_current_handler: ohpkm.is_current_handler(),
            geolocations: ohpkm.geolocations().unwrap_or_default(),
            handler_friendship: ohpkm.handler_friendship(),
            handler_affection: ohpkm.handler_affection(),
            handler_memory: ohpkm.handler_memory(),
            fullness: ohpkm.fullness(),
            enjoyment: ohpkm.enjoyment(),
            trainer_name: ohpkm.trainer_name(),
            trainer_friendship: ohpkm.trainer_friendship(),
            trainer_affection: ohpkm.trainer_affection(),
            trainer_memory: ohpkm.trainer_memory(),
            egg_date: ohpkm.egg_date(),
            met_date: ohpkm.met_date(),
            egg_location_index: ohpkm.egg_location_index().unwrap_or(0),
            met_location_index: met_data.location_index,
            ball: if ohpkm.ball() <= Ball::Beast {
                ohpkm.ball()
            } else {
                Ball::Poke
            },
            met_level: ohpkm.met_level(),
            trainer_gender: ohpkm.trainer_gender(),
            gen4_encounter_type: ohpkm.gen4_encounter_type().unwrap_or_default(),
            game_of_origin: met_data.origin,
            country: ohpkm.country().unwrap_or_default(),
            region: ohpkm.region().unwrap_or_default(),
            console_region: ohpkm.console_region(),
            language: ohpkm.language(),
            status_condition: 0,
            stat_level: 0,
            form_argument_remain: 0,
            form_argument_elapsed: 0,
            current_hp: 0,
            stats: Stats16Le::default(),
        };

        mon.stat_level = mon.calculate_level();
        mon.stats = mon.calculate_stats();
        mon.current_hp = mon.stats.hp;

        mon.refresh_checksum();

        Ok(mon)
    }

    fn bytes_to_stored(bytes: &[u8]) -> Result<StoredPkmBytes> {
        if bytes.len() == Pk6::BOX_SIZE {
            let mut extended = bytes.to_vec();
            extended.resize(Pk6::PARTY_SIZE, 0);
            let extended_len = extended.len();

            return extended
                .try_into()
                .map_err(|_| {
                    Error::buffer_size_with_source(
                        "Pk6::OhpkmConvert::bytes_to_stored",
                        Pk6::PARTY_SIZE,
                        extended_len,
                    )
                })
                .map(StoredPkmBytes::Pk6);
        }
        bytes
            .as_array()
            .ok_or(Error::buffer_size_with_source(
                "Pk6::OhpkmConvert::bytes_to_stored",
                Pk6::PARTY_SIZE,
                bytes.len(),
            ))
            .copied()
            .map(Box::new)
            .map(StoredPkmBytes::Pk6)
    }
}
