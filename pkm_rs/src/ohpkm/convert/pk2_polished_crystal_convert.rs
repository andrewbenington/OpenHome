use crate::convert_strategy::ConvertStrategy;
use crate::convert_strategy::PkmConverter;
use crate::format::PkmFormat;
use crate::ohpkm::data_sections::pkm_bytes::StoredPkmBytes;
use crate::result::{Error, Result};
use crate::rom_hacks::polished_crystal::{BOX_SIZE, PARTY_SIZE};
use crate::{ohpkm::OhpkmV2, traits::HasSpeciesAndForm};
use pkm_rs_resources::abilities::AbilityIndexBounded;
use pkm_rs_resources::ball::Ball;
use pkm_rs_resources::moves::{get_move, MoveSlotWithPp, POLISHED_CRYSTAL_TO_GLOBAL_MOVE_BIMAPPING};
use pkm_rs_resources::natures::NatureIndex;
use pkm_rs_resources::polished_crystal_moves::PolishedCrystalMove;
use pkm_rs_resources::species::FormMetadata;
use pkm_rs_resources::species::SpeciesForm as NationalSpeciesForm;
use pkm_rs_types::polished_crystal_ivs::{PolishedCrystalIv, PolishedCrystalIvs};
use pkm_rs_types::{AbilityNumber, BoundedU8, Ivs, Stats, Stats16Le};
use strum::EnumProperty;

use super::OhpkmConvert;
use crate::ohpkm;
use crate::rom_hacks::polished_crystal::pkm_data::abilities::global_abilities::GlobalAbility;
use crate::rom_hacks::polished_crystal::pkm_data::abilities::polished_abilities::PolishedAbility;
use crate::rom_hacks::polished_crystal::pkm_data::abilities::polished_pkm_form_to_abilities_mapping::POLISHED_PKM_FORM_TO_ABILITIES_MAPPING;
use crate::rom_hacks::polished_crystal::pkm_data::abilities::polished_to_global_abilities_bimapping::POLISHED_TO_GLOBAL_ABILITIES_BIMAPPING;
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_pkm_form::PolishedPkmForm;
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_pkm_species::PolishedPkmSpecies;
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_species_to_form_mapping::POLISHED_SPECIES_TO_FORM_MAPPING;
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_to_global_dex_bimapping::POLISHED_TO_GLOBAL_DEX_BIMAPPING;
use crate::rom_hacks::polished_crystal::PK2PolishedCrystal;
use crate::rom_hacks::polished_crystal::pkm_data::moves::moves_without_used_pp::PolishedCrystalMoveSlots;
use crate::rom_hacks::polished_crystal::polished_form_index::{NationalFormIndex, PolishedFormIndex};
use crate::rom_hacks::polished_crystal::polished_pkm_species_and_form::{convert_to_polished_form_index, PolishedPkmSpeciesAndForm};

#[cfg(feature = "wasm")]
impl OhpkmConvert for PK2PolishedCrystal {
  fn to_main_data(&self) -> ohpkm::data_sections::MainDataV2 {
    ohpkm::data_sections::MainDataV2 {
      personality_value: self.personality_value,
      encryption_constant: self.encryption_constant as u32,
      species_form: self.species_and_form,
      held_item_index: self.held_item_index,
      trainer_id: self.trainer_id,
      secret_id: self.secret_id,
      exp: self.exp,
      ability_index: self.as_global_ability(),
      nature: self.nature,
      gender: self.gender,
      evs: self.evs,
      pokerus: self.pokerus,
      moves: self.moves.to_ohpkm_form(),
      nickname: self.nickname,
      is_egg: self.is_egg,
      handler_friendship: self.handler_friendship,
      game_of_origin: self.game_of_origin,
      language: self.language,
      trainer_friendship: self.trainer_friendship,
      egg_date: self.egg_date,
      met_date: self.met_date,
      ball: self.ball,
      egg_location_index: if self.egg_location_index == 0 {
        None
      } else {
        Some(self.egg_location_index)
      },
      met_location_index: self.location_index_caught,
      met_level: self.level_caught,
      hyper_training: self.hyper_training,
      trainer_gender: self.trainer_gender,
      ..Default::default()
    }
  }


  fn from_ohpkm(ohpkm: &OhpkmV2, strategy: ConvertStrategy) -> Result<Self> {
    let form_metadata = ohpkm.get_form_metadata();
    let converter = PkmConverter::new(PkmFormat::PK2PolishedCrystal, strategy);
    let met_data = converter.met_data(ohpkm);

    let mut moves = ohpkm.moves();
    let target_ability = Self::convert_to_polished_crystal_ability(ohpkm, form_metadata);
    let mut mon = Self {
      encryption_constant: ohpkm.encryption_constant(),
      sanity: 0,
      checksum: 0,

      // Should be stored relative to Polished Crystal's dex.
      species_and_form: ohpkm.species_and_form(),
      held_item_index: ohpkm.held_item_index(),
      trainer_id: ohpkm.trainer_id(),
      secret_id: ohpkm.secret_id(),
      exp: ohpkm.exp(),
      ability: target_ability,
      ability_number: convert_to_polished_crystal_ability_number(get_polished_form(ohpkm), target_ability),
      markings: ohpkm.markings(),
      personality_value: ohpkm.personality_value(),
      nature: ohpkm.nature(),
      gender: ohpkm.gender(),
      evs: ohpkm.evs(),
      pokerus: ohpkm.pokerus(),
      nickname: ohpkm.nickname(),
      moves: PolishedCrystalMoveSlots::from(moves),
      is_egg: ohpkm.is_egg(),
      handler_friendship: ohpkm.handler_friendship(),
      trainer_friendship: ohpkm.trainer_friendship(),
      egg_date: ohpkm.egg_date(),
      met_date: ohpkm.met_date(),
      egg_location_index: ohpkm.egg_location_index().unwrap_or(0),
      location_index_caught: met_data.location_index,
      level_current: 0,
      ball: if ohpkm.ball() <= Ball::Dream {
        ohpkm.ball()
      } else {
        Ball::Poke
      },
      level_caught: ohpkm.met_level(),
      hyper_training: ohpkm.hyper_training(),
      game_of_origin: met_data.origin,
      language: ohpkm.language(),
      status_condition: 0,
      stat_level: 0,
      stats: Stats16Le::default(),
      ivs: convert_to_polished_crystal_ivs(ohpkm.ivs()),
      dvs: ohpkm.dvs(),
      time_of_day_index_caught: 0,
      shininess: ohpkm.is_shiny(),
      ot_nickname: Default::default(),
      trainer_gender: Default::default(),
      met_level: ohpkm.met_level(),

      // Set to 0 as a placeholder before setting it for real.
      current_hp: 0,

      // NOTE! This is the global location index, NOT the Polished Crystal index.
      met_location_index: ohpkm.met_location_index(),

      shininess_ability_nature_byte: generate_shininess_ability_nature_byte(ohpkm.is_shiny(),
                                                                            ohpkm.ability_num(), ohpkm.nature()),
    };

    mon.stat_level = mon.calculate_level();
    mon.stats = mon.calculate_stats();
    mon.current_hp = mon.stats.hp;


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

fn convert_to_polished_crystal_ability_number(polished_pkm_form: PolishedPkmForm, polished_ability: PolishedAbility) -> AbilityNumber {
  let ability_list : [PolishedAbility; 3] = POLISHED_PKM_FORM_TO_ABILITIES_MAPPING[&polished_pkm_form];
  let ability_position = ability_list.iter().position(|ability| ability == &polished_ability).unwrap();
  AbilityNumber::from(ability_position as u8 * 2u8)
}



fn get_move_pp(m: &&mut MoveSlotWithPp) -> u8 {
  let global_move_id = &m.move_index.get_metadata().unwrap().id;
  let metadata = (get_move(global_move_id));
  let mapping = POLISHED_CRYSTAL_TO_GLOBAL_MOVE_BIMAPPING;
  let option: Option<&PolishedCrystalMove> = mapping.get_by_right(&metadata);
  option.unwrap().get_int("polishedPP").unwrap() as u8
}

fn generate_shininess_ability_nature_byte(is_shiny: bool, ability_number: AbilityNumber,
                                          nature_index: NatureIndex) -> u8 {

  // We must craft a byte that encodes information about the given parameters.
  let mut ret_val = 0;

  // Shiny:
  // byte >> 7 == 1 for shiny
  // byte >> 7 == 0 for non-shiny
  // I.e. first big-endian bit is shininess X000 0000
  if (is_shiny) {
    ret_val = ret_val | 128;
  }

  // Nature:
  // byte & 0x1f = nature_index (values: 0 - 24)
  // I.e. last 5 bits dictate nature, so we encode that information too
  ret_val = ret_val | nature_index.index();

  // Ability
  // The 2nd the 3rd most significant bit encode the ability number.
  match ability_number {
    AbilityNumber::First => { ret_val = ret_val | (1 << 5) }
    AbilityNumber::Second => { ret_val = ret_val | (2 << 5) }
    AbilityNumber::Hidden => { ret_val = ret_val | (3 << 5) }
  }

  ret_val
}

#[allow(unused_variables)]
fn convert_to_polished_crystal_ivs(ivs: Ivs) -> PolishedCrystalIvs {

  // Polished Crystal IVs cap out at 15 instead of 31, so we divide modern IV's by 2.
  PolishedCrystalIvs::new(
    PolishedCrystalIv::new(BoundedU8::try_from((ivs.get_hp() / 2) as u8).unwrap()),
    PolishedCrystalIv::new(BoundedU8::try_from((ivs.get_atk() / 2) as u8).unwrap()),
     PolishedCrystalIv::new(BoundedU8::try_from((ivs.get_def() / 2) as u8).unwrap()),
    PolishedCrystalIv::new(BoundedU8::try_from((ivs.get_spa() / 2) as u8).unwrap()),
     PolishedCrystalIv::new(BoundedU8::try_from((ivs.get_spd() / 2) as u8).unwrap()),
    PolishedCrystalIv::new(BoundedU8::try_from((ivs.get_spe() / 2) as u8).unwrap()),
  )
}

impl PK2PolishedCrystal {
  fn as_global_ability(&self) -> AbilityIndexBounded {

    // Map this Pokémon's Polished ability to the global indexed ability.
    self.ability.to_global_ability_index()
  }

  /**
  * Convert the provided Pokémon's ability to an ability in Polished Crystal.
  */
  #[allow(unused_variables)]
  fn convert_to_polished_crystal_ability(ohpkm: &OhpkmV2, form_metadata: &FormMetadata) -> PolishedAbility {
    let ability_index : u16 = ohpkm.ability_index().to_u16();
    let global_ability = GlobalAbility::from(ability_index);
    let polished_ability = PolishedAbility::from(global_ability);

    // Map to the corresponding ability if the ability doesn't exist in Polished Crystal.
    if (polished_ability == PolishedAbility::None) {
      let pkm_form: PolishedPkmForm = get_polished_form(ohpkm);
      let ability_index: u8 = convert_to_polished_ability_index(ohpkm.ability_index());
      POLISHED_PKM_FORM_TO_ABILITIES_MAPPING[&pkm_form][ability_index as usize]
    } else {
      polished_ability
    }


    // ohpkm.ability_index().get_metadata()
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

fn convert_to_polished_ability_index(global_ability: AbilityIndexBounded) -> u8 {
  let global_ability_struct: GlobalAbility = global_ability.to_u16().into();

  let mapping = POLISHED_TO_GLOBAL_ABILITIES_BIMAPPING;
  let option: Option<&PolishedAbility> = mapping.get_by_right(&global_ability_struct);
  let x: PolishedAbility = *option.unwrap();
  x.into()
}

fn get_polished_form(ohpkm: &OhpkmV2) -> PolishedPkmForm {

  let polished_species_index: &PolishedPkmSpecies = get_polished_species_dex(ohpkm);
  let polished_form_index: PolishedFormIndex = get_polished_form_index(polished_species_index, NationalFormIndex::from(ohpkm.get_form_metadata().form_index));
  POLISHED_SPECIES_TO_FORM_MAPPING[polished_species_index][polished_form_index.0 as usize]
}

fn get_polished_form_index(dex_number: &PolishedPkmSpecies, national_form_index: NationalFormIndex) -> PolishedFormIndex {

  convert_to_polished_form_index(dex_number, national_form_index)
}

fn get_polished_species_dex(ohpkm: &OhpkmV2) -> &PolishedPkmSpecies {
  let nat_dex = ohpkm.species_and_form().get_species_metadata().national_dex;
  POLISHED_TO_GLOBAL_DEX_BIMAPPING.get_by_right(&nat_dex).unwrap()
}

