use pkm_rs_resources::items::ItemGen1;
use pkm_rs_resources::lookup;
use pkm_rs_resources::metadata_source::MetadataSource;
use pkm_rs_resources::natures::NatureIndex;
use pkm_rs_resources::species::metadata_table::metadata_reader_for;
use pkm_rs_resources::stats::calculate_stats_gen1;
use pkm_rs_types::{AbilityNumber, BinaryGender, Language, NationalDex, OriginGame, PokeDate};

use super::OhpkmConvert;
use crate::convert_strategy::{
    ConvertStrategy, PidGenerationParameters, PidInitialization, PidModificationStrategy,
    PkmConverter, generate_pk3_compatible_pid,
};
use crate::gen1::{
    Gen1StringIntl, Gen1StringJp, PK1_FILE_SIZE_INTL, PK1_FILE_SIZE_JP,
    PK1_FILE_SIZE_NO_HEADER_INTL, PK1_FILE_SIZE_NO_HEADER_JP,
};
use crate::gen1::{Pk1Complete, Pk1RegionalData};
use crate::ohpkm;
use crate::ohpkm::OhpkmV2;
use crate::ohpkm::data_sections::GameboyData;
use crate::ohpkm::data_sections::pkm_bytes::{
    StoredPkmBytes, copy_to_sized_array_pk1_intl, copy_to_sized_array_pk1_jp,
};
use crate::result::{Error, Result};
use crate::traits::IsShiny;
use crate::{format::PkmFormat, traits::HasSpeciesAndForm};

impl OhpkmConvert for Pk1Complete {
    fn to_main_data(&self) -> ohpkm::data_sections::MainDataV2 {
        let form_metadata = self.get_form_metadata();

        let nature = NatureIndex::new_from_modulo(self.exp);
        let gender = self.gen2_gender_from_dvs();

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

        let species_name = lookup::species_name(self.national_dex, self.language());

        let stored_nickname = self.nickname_lossy();
        let is_nicknamed = !species_name.eq_ignore_ascii_case(&stored_nickname);

        // If the pokémon is not nicknamed, use species name to avoid ALL CAPS NAME
        let adjusted_nickname: String = if is_nicknamed {
            stored_nickname
        } else {
            species_name.to_uppercase()
        };

        ohpkm::data_sections::MainDataV2 {
            personality_value,
            encryption_constant: personality_value, // Mirror Poké Transporter's behavior of using the personality value as the encryption constant
            species_form: self.species_form(),
            held_item_index: self.modern_held_item().map(|item| item.get()).unwrap_or(0),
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
            language: self.language(),
            trainer_name: self.trainer_name_lossy().into(),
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

        let national_dex = ohpkm.species_and_form().get_ndex();

        // metadata_reader_for(MetadataSource::Yellow, national_dex as u16, 0);
        let form_metadata = metadata_reader_for(MetadataSource::Yellow, national_dex as u16, 0)
            .ok_or(Error::Other(format!(
                "Pokémon Yellow metadata missing for national dex {national_dex}"
            )))?;

        let (type1, type2) = form_metadata.types();

        // Gen 1/2 can't support level 1 mons with medium slow growth rate
        let level = ohpkm.calculate_level().max(2);
        let exp = ohpkm.exp().max(
            ohpkm
                .species_metadata()
                .experience_growth
                .get_min_exp_for_level(level),
        );

        let dvs = ohpkm.dvs();
        let evs = ohpkm.evs_g12().unwrap_or_default();
        let current_hp = match calculate_stats_gen1(national_dex, dvs, &evs, level as u16) {
            Some(stats) => stats.hp,
            None => 0,
        };

        let language = if ohpkm.language().translation_exists_for(OriginGame::Yellow) {
            ohpkm.language()
        } else {
            Language::None
        };

        let origin_game = met_data.origin;
        let pikachu_friendship = match (national_dex, origin_game) {
            (NationalDex::Pikachu | NationalDex::Raichu, OriginGame::Yellow) => {
                ohpkm.trainer_friendship()
            }
            _ => 0,
        };

        // if the mon didnt originate from the gameboy games, give it a generated trainer id
        // to use as a tracker (derived from personality value)
        let trainer_id = if ohpkm.game_of_origin().is_gameboy() {
            ohpkm.trainer_id()
        } else {
            ohpkm.personality_value() as u16
        };

        let original_pk1_data = if let Some(StoredPkmBytes::Pk1Intl(original_bytes)) =
            ohpkm.original_data_bytes()
            && let Ok(original_pk1) =
                Pk1Complete::from_stored_bytes_and_save_nonempty(original_bytes.as_ref(), ohpkm)
        {
            Some(original_pk1)
        } else if let Some(StoredPkmBytes::Pk1Jp(original_bytes)) = ohpkm.original_data_bytes()
            && let Ok(original_pk1) =
                Pk1Complete::from_stored_bytes_and_save_nonempty(original_bytes.as_ref(), ohpkm)
        {
            Some(original_pk1)
        } else {
            None
        };

        // if the current nickname is identical to a lossy conversion of the original nickname, use a copy of the original data's nickname to preserve trash bytes
        let regional_data = match ohpkm.language() {
            Language::Japanese => Pk1RegionalData::Japan {
                nickname: if let Some(original) = original_pk1_data
                    && converter.nickname(ohpkm) == original.nickname_lossy()
                    && let Pk1RegionalData::Japan { nickname, .. } = original.regional_data
                {
                    nickname
                } else {
                    Gen1StringJp::from_string(converter.nickname(ohpkm))
                },
                trainer_name: Gen1StringJp::from_string(ohpkm.trainer_name()),
            },
            _ => Pk1RegionalData::Intl {
                nickname: if let Some(original) = original_pk1_data
                    && converter.nickname(ohpkm) == original.nickname_lossy()
                    && let Pk1RegionalData::Intl { nickname, .. } = original.regional_data
                {
                    nickname
                } else {
                    Gen1StringIntl::from_string(converter.nickname(ohpkm))
                },
                trainer_name: Gen1StringIntl::from_string(ohpkm.trainer_name()),
                language,
            },
        };

        let mut mon = Self {
            national_dex: ohpkm.species_and_form().get_ndex(),
            current_hp,
            level_stored: level,
            status_condition: 0,
            type1,
            type2: type2.unwrap_or(type1),
            held_item_index: ItemGen1::from_modern_index(ohpkm.held_item_index()),
            moves: ohpkm
                .moves()
                .to_pp_adjusted(ohpkm::MOVE_METADATA_SOURCE, MetadataSource::Yellow),
            trainer_id,
            exp,
            evs,
            dvs,
            regional_data,
            origin_game,
            pikachu_friendship,
        };

        mon.current_hp = mon.calculate_stats().hp;

        Ok(mon)
    }

    fn bytes_to_stored(bytes: &[u8]) -> Result<StoredPkmBytes> {
        match bytes.len() {
            PK1_FILE_SIZE_INTL | PK1_FILE_SIZE_NO_HEADER_INTL => Ok(StoredPkmBytes::Pk1Intl(
                Box::new(copy_to_sized_array_pk1_intl(bytes)?),
            )),
            PK1_FILE_SIZE_JP | PK1_FILE_SIZE_NO_HEADER_JP => Ok(StoredPkmBytes::Pk1Jp(Box::new(
                copy_to_sized_array_pk1_jp(bytes)?,
            ))),
            invalid_len => Err(Error::buffer_size_with_source(
                "pk1 stored bytes",
                PK1_FILE_SIZE_INTL,
                invalid_len,
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::convert_strategy::{ConvertStrategy, NicknameCapitalization};
    use crate::gen1::{Pk1Complete, Pk1SingleListIntl};
    use crate::ohpkm::OhpkmV2;
    use crate::ohpkm::convert::OhpkmConvert;
    use crate::tests::{self, TestResult};

    #[test]
    fn same_species_and_trainer_generate_different_pids() -> TestResult<()> {
        let clef1_file =
            tests::pkm_from_file::<Pk1SingleListIntl>(&PathBuf::from("pk1").join("CLEFAIRY1.pk1"))?
                .0;
        let clef2_file =
            tests::pkm_from_file::<Pk1SingleListIntl>(&PathBuf::from("pk1").join("CLEFAIRY2.pk1"))?
                .0;

        let clef1_pk1 =
            Pk1Complete::from_stored_unknown_save_intl_nonempty(&clef1_file.drop_party_data())
                .expect("file is valid pk1");
        let clef2_pk1 =
            Pk1Complete::from_stored_unknown_save_intl_nonempty(&clef2_file.drop_party_data())
                .expect("file is valid pk1");

        assert_ne!(
            clef1_pk1.dvs, clef2_pk1.dvs,
            "the clefairy files should have different DVs, which will cause different PIDs to be generated"
        );

        assert_ne!(
            clef1_pk1.to_main_data().personality_value,
            clef2_pk1.to_main_data().personality_value
        );

        Ok(())
    }

    #[test]
    fn pk1_from_ohpkm_nickname_all_caps_if_unnicknamed() -> TestResult<()> {
        let path = PathBuf::from("ohpkm").join("slowbro.ohpkm");
        let ohpkm = tests::pkm_from_file::<OhpkmV2>(&path)?.0;

        let pk1 = Pk1Complete::from_ohpkm(
            &ohpkm,
            ConvertStrategy {
                nickname_capitalization: NicknameCapitalization::GameDefault,
                ..Default::default()
            },
        )?;

        assert_eq!(pk1.nickname_lossy(), "SLOWBRO");

        Ok(())
    }
}
