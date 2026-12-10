use pkm_rs_resources::metadata_source::MetadataSource;
use pkm_rs_resources::natures::NatureIndex;
use pkm_rs_resources::{items::ItemGen1, lookup};
use pkm_rs_types::{
    AbilityNumber, BinaryGender, Generation, Ivs, PokeDate, SimpleAbilityNumber, Stats8, Stats16Le,
};

use super::OhpkmConvert;
use crate::convert_strategy::{
    ConvertStrategy, PidGenerationParameters, PidInitialization, PidModificationStrategy,
    PkmConverter, ShinyOdds, generate_pk3_compatible_pid,
};
use crate::gen1::Pk1Intl;
use crate::ohpkm::OhpkmV2;
use crate::ohpkm::data_sections::GameboyData;
use crate::ohpkm::data_sections::pkm_bytes::StoredPkmBytes;
use crate::result::{Error, Result};
use crate::strings::Gen1StringIntl;
use crate::traits::IsShiny;
use crate::{format::PkmFormat, traits::HasSpeciesAndForm};
use crate::{gen1, ohpkm, util::personality_value};

impl OhpkmConvert for Pk1Intl {
    fn to_main_data(&self) -> ohpkm::data_sections::MainDataV2 {
        let form_metadata = self.get_form_metadata();

        let pid_seed: u32 = ((self.trainer_id as u32) << 16) | self.dvs.into_stored_u16() as u32;

        let nature = NatureIndex::new_from_modulo(self.exp);
        let gender = form_metadata.gender_from_atk_dv(self.dvs.get_atk() as u8);

        let pid_parameters = PidGenerationParameters {
            species_form: self.species_form(),
            nature: Some(nature),
            gender: Some(gender),
            is_shiny: self.is_shiny(),
            unown_letter: None,
            trainer_id: self.trainer_id,
            secret_id: 0,
            initialization: PidInitialization::Seed(self.seed_u32()),
        };

        let personality_value =
            generate_pk3_compatible_pid(pid_parameters, PidModificationStrategy::default());

        let species_name = lookup::species_name(self.national_dex, self.language);

        let stored_nickname = self.nickname.to_string_lossy();
        let is_nicknamed = !species_name.eq_ignore_ascii_case(&stored_nickname);

        // If the pokémon is not nicknamed, use species name to avoid ALL CAPS NAME
        let adjusted_nickname: String = if is_nicknamed {
            stored_nickname
        } else {
            species_name.to_owned()
        };

        ohpkm::data_sections::MainDataV2 {
            personality_value,
            encryption_constant: personality_value, // Mirror Poké Transporter's behavior of using the personality value as the encryption constant
            species_form: self.species_form(),
            held_item_index: self
                .held_item_index
                .and_then(|item_g1| item_g1.to_modern())
                .map(|item| item.get())
                .unwrap_or(0),
            trainer_id: self.trainer_id,
            secret_id: 0,
            exp: self.exp,
            ability_index: form_metadata.get_ability(AbilityNumber::Hidden),
            ability_num: AbilityNumber::Hidden,
            nature,
            is_fateful_encounter: self.get_form_metadata().is_mythical,
            gender,
            moves: self
                .moves
                .to_pp_adjusted(MetadataSource::Yellow, ohpkm::MOVE_METADATA_SOURCE),
            nickname: adjusted_nickname.into(),
            ivs: self.dvs.to_ivs(),
            is_nicknamed,
            game_of_origin: self.origin_game,
            language: self.language,
            trainer_name: self.trainer_name.to_string().into(),
            trainer_friendship: self.pikachu_friendship,
            met_date: PokeDate::today(),
            trainer_gender: BinaryGender::Male,
            ..Default::default()
        }
    }

    fn to_gameboy_data(&self) -> Option<GameboyData> {
        Some(GameboyData {
            dvs: self.dvs,
            met_time_of_day: 0,
            evs_g12: self.evs,
        })
    }

    fn from_ohpkm(ohpkm: &OhpkmV2, strategy: ConvertStrategy) -> Result<Self> {
        let converter = PkmConverter::new(PkmFormat::PK1, strategy);
        let met_data = converter.met_data(ohpkm);

        let mut nickname_gen1 = Gen1StringIntl::from_string(converter.nickname(ohpkm));

        // if the nickname has been otherwise unchanged, use a copy of the original data's nickname
        // to preserve trash bytes
        if let Some(StoredPkmBytes::Pk1(original_bytes)) = ohpkm.original_data_bytes()
            && let Ok(original_pk1) = Pk1::try_from_bytes(original_bytes.as_ref())
            && original_pk1
                .nickname
                .identical_until_terminator(&nickname_gen1)
        {
            nickname_gen1 = original_pk1.nickname;
        }

        let personality_value = if ohpkm.game_of_origin().generation() != Generation::G3 {
            converter.personality_value(ohpkm, ShinyOdds::Odds8192)
        } else if ohpkm.pid_bit_flipped_for_shiny() {
            personality_value::flip_most_significant_bit(ohpkm.personality_value())
        } else {
            ohpkm.personality_value()
        };

        let form_metadata = ohpkm.get_form_metadata();

        let ability_index_unchecked = form_metadata.get_ability(ohpkm.ability_num());
        let ability_num = if ability_index_unchecked.to_u16() <= PK1_MAX_ABILITY {
            SimpleAbilityNumber::from(ohpkm.ability_num())
        } else {
            SimpleAbilityNumber::First
        };

        let type1 = form_metadata.type_1();

        let mut mon = Self {
            national_dex: ohpkm.species_and_form().get_ndex(),
            current_hp: todo!(),
            level_stored: ohpkm.calculate_level().max(2), // Gen 1/2 can't support level 1 mons with medium slow growth rate
            status_condition: 0,
            type1,
            type2: form_metadata.type_2().unwrap_or(type1),
            held_item_index: ItemGen1::from_modern_index(ohpkm.held_item_index()),
            moves: ohpkm
                .moves()
                .to_pp_adjusted(ohpkm::MOVE_METADATA_SOURCE, MetadataSource::Yellow),
            trainer_id: ohpkm.trainer_id(),
            exp: todo!(), // should match new level if adjusted from level 1
            evs: ohpkm.evs_g12().unwrap_or_default(),
            dvs: ohpkm.dvs(),
            nickname: Gen1StringIntl::from_string(ohpkm.nickname()),
            trainer_name: Gen1StringIntl::from_string(ohpkm.trainer_name()),
            language: todo!(),
            origin_game: todo!(),
            pikachu_friendship: todo!(),
        };

        mon.current_hp = mon.calculate_stats().hp;

        Ok(mon)
    }

    fn bytes_to_stored(bytes: &[u8]) -> Result<StoredPkmBytes> {
        if bytes.len() == gen1::BOX_SIZE {
            let mut extended = bytes.to_vec();
            extended.resize(gen1::PARTY_SIZE, 0);
            return extended
                .try_into()
                .map_err(|_| {
                    Error::buffer_size_with_source(
                        "Pk1::OhpkmConvert::bytes_to_stored",
                        gen1::PARTY_SIZE,
                        bytes.len(),
                    )
                })
                .map(StoredPkmBytes::Pk1);
        }
        bytes
            .as_array()
            .ok_or(Error::buffer_size_with_source(
                "Pk1::OhpkmConvert::bytes_to_stored",
                gen1::PARTY_SIZE,
                bytes.len(),
            ))
            .copied()
            .map(Box::new)
            .map(StoredPkmBytes::Pk1)
    }
}

#[cfg(test)]
mod tests {
    use crate::{gen1::Pk1, tests, traits::IsShiny};
    use std::path::PathBuf;

    #[test]
    fn xor_gt_8_lt_16_doesnt_make_shiny() -> tests::TestResult<()> {
        let path = PathBuf::from("pk1").join("z006 - Salamence.pkm");
        let pk1 = tests::pkm_from_file::<Pk1>(&path)?.0;

        let ohpkm = pk1.to_ohpkm()?;

        assert_eq!(pk1.is_shiny(), ohpkm.is_shiny());

        Ok(())
    }
}
