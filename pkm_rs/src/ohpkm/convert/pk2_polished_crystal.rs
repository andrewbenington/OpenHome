use crate::convert_strategy::PkmConverter;
use crate::convert_strategy::{default_convert_strategy, ConvertStrategy};
use crate::format::PkmFormat;
use crate::ohpkm::v2_sections::pkm_bytes::StoredPkmBytes;
use crate::result::{Error, Result};
use crate::rom_hacks::polished_crystal::{BOX_SIZE, PARTY_SIZE};
use crate::{convert_strategy, ohpkm::OhpkmV2, traits::HasSpeciesAndForm};
use pkm_rs_resources::abilities::AbilityIndexBounded;
use pkm_rs_resources::ball::Ball;
use pkm_rs_resources::metadata_source::MetadataSource;
use pkm_rs_resources::species::FormMetadata;
use pkm_rs_types::polished_crystal_ivs::{PolishedCrystalIv, PolishedCrystalIvs};
use pkm_rs_types::{Geolocations, Stats16Le, Stats8, TsResult};

use super::OhpkmConvert;
use crate::ohpkm;
use crate::rom_hacks::polished_crystal::pkm_data::abilities::PolishedCrystalAbility;
use crate::rom_hacks::polished_crystal::PK2PolishedCrystal;


#[cfg(feature = "wasm")]
impl OhpkmConvert for PK2PolishedCrystal {

    fn to_main_data(&self) -> ohpkm::v2_sections::MainDataV2 {
        ohpkm::v2_sections::MainDataV2 {
            personality_value: adjust_personality_value(&self, default_convert_strategy()),
            encryption_constant: self.encryption_constant as u32,
            species_and_form: self.species_and_form.into_inner(),
            held_item_index: self.held_item_index,
            trainer_id: self.trainer_id,
            secret_id: self.secret_id,
            exp: self.exp,
            ability_index: self.as_main_ability(),
            nature: self.nature,
            gender: self.gender,
            evs: self.evs,
            pokerus: self.pc_mon_pokerus,
            moves: self.pc_move_info.to_ohpkm_form(),
            nickname: self.pc_mon_nickname,
            is_egg: self.is_egg,
            handler_friendship: self.pc_mon_handler_friendship,
            game_of_origin: self.game_of_origin,
            language: self.language,
            trainer_friendship: self.trainer_friendship,
            egg_date: self.egg_date,
            met_date: self.met_date,
            ball: self.pc_mon_ball_caught,
            egg_location_index: if self.egg_location_index == 0 {
                None
            } else {
                Some(self.egg_location_index)
            },
            met_location_index: self.pc_mon_location_index_caught,
            met_level: self.pc_mon_level_caught,
            hyper_training: self.pc_mon_hyper_training,
            trainer_gender: self.trainer_gender,
            ..Default::default()
        }
    }


    fn from_ohpkm(ohpkm: &OhpkmV2, strategy: ConvertStrategy) -> Result<Self> {
        let form_metadata = ohpkm.get_form_metadata();
        let converter = PkmConverter::new(PkmFormat::PK2PolishedCrystal, strategy);
        let met_data = converter.met_data(ohpkm);

        let mut mon = Self {
            encryption_constant: 0,
            sanity: 0,
            checksum: 0,
            species_and_form: ohpkm.species_and_form().try_into()?,
            held_item_index: ohpkm.held_item_index(),
            trainer_id: ohpkm.trainer_id(),
            secret_id: ohpkm.secret_id(),
            exp: ohpkm.exp(),
            ability: Self::convert_to_polished_crystal_ability(ohpkm, form_metadata),
            ability_number: ohpkm.ability_num(),
            markings: ohpkm.markings(),
            personality_value: ohpkm.personality_value(),
            nature: ohpkm.nature(),
            gender: ohpkm.gender(),
            evs: ohpkm.evs(),
            pc_mon_pokerus: ohpkm.pokerus(),
            pc_mon_nickname: ohpkm.nickname(),
            moves: ohpkm.moves().to_pp_adjusted(
                ohpkm::MOVE_METADATA_SOURCE,
                MetadataSource::Crystal,
            ),
            is_egg: ohpkm.is_egg(),
            pc_mon_handler_friendship: ohpkm.handler_friendship(),
            trainer_friendship: ohpkm.trainer_friendship(),
            egg_date: ohpkm.egg_date(),
            met_date: ohpkm.met_date(),
            egg_location_index: ohpkm.egg_location_index().unwrap_or(0),
            pc_mon_location_index_caught: met_data.location_index,
            pc_mon_level_current: 0,
            pc_mon_ball_caught: if ohpkm.ball() <= Ball::Beast {
                ohpkm.ball()
            } else {
                Ball::Poke
            },
            pc_mon_level_caught: ohpkm.met_level(),
            pc_mon_hyper_training: ohpkm.hyper_training(),
            game_of_origin: met_data.origin,
            language: ohpkm.language(),
            status_condition: 0,
            stat_level: 0,
            party_mon_current_hp: 0,
            stats: Stats16Le::default(),
            ivs: to_polished_crystal_ivs(ohpkm.ivs()),
            pc_mon_time_of_day_index_caught: 0,
            pc_move_info: Default::default(),
            shininess: false,
            pc_mon_ot_nickname: Default::default(),
            trainer_gender: Default::default(),
            party_mon_move_info: Default::default(),
        };

        mon.stat_level = mon.calculate_level();
        mon.stats = mon.calculate_stats();
        mon.party_mon_current_hp = mon.stats.hp;


        Ok(mon)
    }

    fn bytes_to_stored(bytes: &[u8]) -> Result<StoredPkmBytes> {
        if bytes.len() == BOX_SIZE {
            let mut extended = bytes.to_vec();
            extended.resize(PARTY_SIZE, 0);
            let extended_len = extended.len();

            return extended
                .try_into()
                .map_err(|_| {
                    Error::buffer_size_with_source(
                        "PK2PolishedCrystal::OhpkmConvert::bytes_to_stored",
                        PARTY_SIZE,
                        extended_len,
                    )
                })
                .map(StoredPkmBytes::PK2PolishedCrystal);
        }
        bytes
            .as_array()
            .ok_or(Error::buffer_size_with_source(
                "PK2PolishedCrystal::OhpkmConvert::bytes_to_stored",
                PARTY_SIZE,
                bytes.len(),
            ))
            .copied()
            .map(Box::new)
            .map(StoredPkmBytes::PK2PolishedCrystal)
    }
}

fn adjust_personality_value(p0: &&PK2PolishedCrystal, p1: TsResult<ConvertStrategy>) -> u32 {
    todo!()
}

#[allow(unused_variables)]
fn to_polished_crystal_ivs(ivs: Stats8) -> PolishedCrystalIvs {

    // Polished Crystal IVs cap out at 15 instead of 31, so we divide modern IV's by 2.
    PolishedCrystalIvs {
        hp: PolishedCrystalIv::new((ivs.hp / 2).into()),
        atk: PolishedCrystalIv::new((ivs.atk / 2).into()),
        def: PolishedCrystalIv::new((ivs.def / 2).into()),
        spa: PolishedCrystalIv::new((ivs.spa / 2).into()),
        spd: PolishedCrystalIv::new((ivs.spd / 2).into()),
        spe: PolishedCrystalIv::new((ivs.spe / 2).into())
    }
}

impl PK2PolishedCrystal {
    fn as_main_ability(&self) -> AbilityIndexBounded {

        todo!()
        // self
        //   .ability
        //   .change_bound()
        //   .expect("PK2PolishedCrystal max ability <= overall max ability")
    }

    fn convert_to_polished_crystal_ability(ohpkm: &OhpkmV2, form_metadata: &FormMetadata) -> PolishedCrystalAbility {

        todo!()
        //
        // Ok(ohpkm.ability_index().change_bound().unwrap_or(
        //     form_metadata
        //       .ability_bounded(ohpkm.ability_num())
        //       .unwrap_or(form_metadata.ability_bounded(AbilityNumber::First).ok_or(
        //           Error::AbilityIndex(
        //               form_metadata.get_ability(AbilityNumber::First).to_u16(),
        //           ),
        //       )?),
        // ))
    }
}
