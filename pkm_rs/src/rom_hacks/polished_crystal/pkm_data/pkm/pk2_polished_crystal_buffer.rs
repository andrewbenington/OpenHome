#![allow(unused_variables)]
#![allow(non_upper_case_globals)]

use crate::bytes::{AsBytes, AsBytesMut};
#[cfg(feature = "wasm")]
use crate::checksum::{Checksum, ChecksumU16Le, RefreshChecksum};
use crate::result::Result;
use crate::rom_hacks::polished_crystal::items::polished_item_index::PolishedItemIndex;
use crate::rom_hacks::polished_crystal::pkm_data::moves::polished_crystal_move_slot::{
  MovesWithOnlyPPUp, PolishedCrystalMoveSlot,
};
use crate::rom_hacks::polished_crystal::trainer_data::PolishedCrystalPlayerName;
use crate::rom_hacks::polished_crystal::{convert_to_polished_species_and_form, PK2PolishedCrystal, PolishedCrystalMonNicknameString, BOX_SIZE, PARTY_SIZE};
use crate::util;
use array_concat::concat_arrays;
use intbits::Bits;
use pkm_rs_resources::moves::{MoveDataOffsets, MoveSlot, PpUpStorage};
use pkm_rs_resources::natures::NatureIndex;
use pkm_rs_resources::polished_crystal::form::polished_form_index::PolishedFormIndex;
use pkm_rs_resources::polished_crystal::form::polished_pkm_species_and_form::PolishedPkmSpeciesAndForm;
use pkm_rs_resources::polished_crystal::polished_pkm_species::PolishedPkmSpecies;
use pkm_rs_resources::species::{GenderRatio, SpeciesForm};
use pkm_rs_types::polished_crystal_ivs::PolishedCrystalIvs;
use pkm_rs_types::strings::SizedUtf16String;
use pkm_rs_types::Gender::Female;
use pkm_rs_types::{read_u16_le, read_u24_be, read_u32_le, BoundedU8, Dvs, Stats};
use pkm_rs_types::{AbilityNumber, Gender, HyperTraining, PokeDate, Pokerus, Stats8};
use valued_enums::rust_enum;
use Gender::{Genderless, Male};
use pkm_rs_types::strings::gameboy_byte_to_char_bi_mapping::parse_gb_string;
use crate::rom_hacks::polished_crystal::location::polished_location::PolishedLocation;
use crate::rom_hacks::polished_crystal::pkm_data::ball::polished_ball::PolishedBall;

const CHECKSUM_OFFSET: usize = 6;
const MOVE_DATA_OFFSETS: MoveDataOffsets = MoveDataOffsets {
  moves: 2,
  pp: 22,
  pp_ups: 22,
};

rust_enum! {

  #[derive(Copy, Clone)]
pub enum PolishedCrystalMonDataOffset(u16) {
  Species = 0,
  HeldItem = 1,
  Move1 = 2,
  Move2 = 3,
  Move3 = 4,
  Move4 = 5,
  TrainerId = 6,
  Exp = 8,
  Evs = 11,
  Ivs = 17,
  ShininessAbilityNature = 20,
  GenderEggForm = 21,

  // Offsets for Pokémon data are different between party mons and box mons.
  PcMonPpUps = 22,
  PcMonFriendship = 23,
  PcMonPokerus = 24,
  PcMonTimeOfDayCaught = 25,
  PcMonBallCaught = 25,
  PcMonLevelCaught = 26,
  PcMonLocationCaught = 27,
  PcMonLevel = 28,
  PcMonHyperTraining = 29,
  PcMonNickname = 32,
  PcMonOTNickname = 42,

  PartyMonPowerPoints = 22,
  PartyMonHappiness = 26,
  PartyMonPokerus = 27,
  PartyMonTimeOfDayIndexCaught=28,
  PartyMonBallCaught = 28,
  PartyMonLevelCaught = 29,
  PartyMonLocationCaught = 30,
  PartyMonLevel = 31,
  PartyMonStatus = 32,
  PartyMonCurrentHP = 34,
  PartyMonStats = 36,
}
}

impl From<PolishedCrystalMonDataOffset> for usize {
  fn from(offset: PolishedCrystalMonDataOffset) -> usize {
    offset.1 as usize
  }
}

// ---------------------------------------------------------------------------
// PK2PolishedCrystalBuffer<S> — generic over the byte storage so that a single impl block
// covers all getters, and a second (narrower) block covers setters.
//
//   PK2PolishedCrystalBufferRef<'a>  = PK2PolishedCrystalBuffer<&'a [u8]>       — read-only
//   PK2PolishedCrystalBufferMut<'a>  = PK2PolishedCrystalBuffer<&'a mut [u8]>   — read + write
// ---------------------------------------------------------------------------

pub type PK2PolishedCrystalBufferMut<'a> = PK2PolishedCrystalBuffer<&'a mut [u8]>;

#[derive(Default, Clone, Copy)]
pub struct PK2PolishedCrystalBuffer<S: AsRef<[u8]>>(S);

impl<S: AsRef<[u8]> + AsMut<[u8]>> PK2PolishedCrystalBuffer<S> {

}

impl<S: AsRef<[u8]>> PK2PolishedCrystalBuffer<S> {
  pub(crate) fn convert_to_dvs(&self, p0: PolishedCrystalIvs) -> Dvs {
    Dvs::from_all(
      p0.get_atk(),
      p0.get_def(),
      p0.get_spe(),
      (p0.get_spa() + p0.get_spd()) / 2u16,
    )
  }
}

// ------------------------------------------------------------------
// Constructors — immutable
// ------------------------------------------------------------------
impl<'a> PK2PolishedCrystalBuffer<&'a [u8]> {
  pub fn box_span(span: &'a [u8]) -> Self {
    debug_assert_eq!(span.len(), BOX_SIZE);
    Self(span)
  }

  pub fn party_span(span: &'a [u8]) -> Self {
    debug_assert_eq!(span.len(), PARTY_SIZE);
    Self(span)
  }

  pub fn box_or_party_span(span: &'a [u8]) -> Self {
    debug_assert!(span.len() == PARTY_SIZE || span.len() == BOX_SIZE);
    Self(span)
  }
}

// ------------------------------------------------------------------
// Constructors — mutable
// ------------------------------------------------------------------

impl<'a> PK2PolishedCrystalBuffer<&'a mut [u8]> {
  pub fn box_span_mut(span: &'a mut [u8]) -> Self {
    assert_eq!(span.len(), BOX_SIZE);
    Self(span)
  }

  pub fn party_span_mut(span: &'a mut [u8]) -> Self {
    assert_eq!(span.len(), PARTY_SIZE);
    Self(span)
  }

  pub fn box_or_party_span_mut(span: &'a mut [u8]) -> Self {
    debug_assert!(span.len() == PARTY_SIZE || span.len() == BOX_SIZE);
    Self(span)
  }
}
// ------------------------------------------------------------------
// Accessors
// ------------------------------------------------------------------

#[cfg(feature = "wasm")]
impl<S: AsRef<[u8]>> PK2PolishedCrystalBuffer<S> {
  fn get_u8(&self, offset: PolishedCrystalMonDataOffset) -> u8 {
    let offset = offset.1 as usize;
    self.bytes()[offset]
  }

  fn get_u16_le(&self, offset: PolishedCrystalMonDataOffset) -> u16 {
    let offset = offset.1 as usize;
    read_u16_le!(self.bytes(), offset)
  }

  fn get_u32_le(&self, offset: PolishedCrystalMonDataOffset) -> u32 {
    let offset = offset.1 as usize;
    read_u32_le!(self.bytes(), offset)
  }

  fn get_flag(&self, offset: PolishedCrystalMonDataOffset, bit_index: usize) -> bool {
    util::get_flag(self.bytes(), offset.1 as usize, bit_index)
  }

  fn get_array<const N: usize>(&self, offset: PolishedCrystalMonDataOffset) -> [u8; N] {
    let offset = offset.1 as usize;
    self.bytes()[offset..offset + N].try_into().unwrap()
  }
}

#[cfg(feature = "wasm")]
impl<S: AsRef<[u8]> + AsMut<[u8]>> PK2PolishedCrystalBuffer<S> {
  fn set_u8(&mut self, offset: PolishedCrystalMonDataOffset, v: u8) {
    let offset = offset.1 as usize;
    self.bytes_mut()[offset] = v;
  }

  fn set_u16_le(&mut self, offset: PolishedCrystalMonDataOffset, v: u16) {
    let offset = offset.1 as usize;
    self.bytes_mut()[offset..offset + 2].copy_from_slice(&v.to_le_bytes());
  }

  fn set_u32_le(&mut self, offset: PolishedCrystalMonDataOffset, v: u32) {
    let offset = offset.1 as usize;
    self.bytes_mut()[offset..offset + 4].copy_from_slice(&v.to_le_bytes());
  }

  fn set_flag(&mut self, offset: PolishedCrystalMonDataOffset, bit_index: usize, v: bool) {
    let offset = offset.1 as usize;
    util::set_flag(self.bytes_mut(), offset, bit_index, v);
  }

  fn set_array<const N: usize>(&mut self, offset: PolishedCrystalMonDataOffset, v: &[u8; N]) {
    let offset = offset.1 as usize;
    self.bytes_mut()[offset..offset + N].copy_from_slice(v);
  }
}

// ------------------------------------------------------------------
// Shared methods
// ------------------------------------------------------------------

#[cfg(feature = "wasm")]
impl<S: AsRef<[u8]>> PK2PolishedCrystalBuffer<S> {
  pub(crate) fn set_trainer_friendship(&self, p0: u8) {

    // We only keep track of the current trainer's friendship, not the OT's friendship.
    // As such, this is just a blank placeholder.
  }

  pub(crate) fn met_level(&self) -> u8 {
    self.get_u8(PolishedCrystalMonDataOffset::PcMonLevelCaught)
  }

  pub(crate) fn pc_mon_ot_nickname(&self) -> PolishedCrystalPlayerName {
    PolishedCrystalPlayerName::from(parse_gb_string::<7>(&self.ot_nickname_raw()))
  }

  pub(crate) fn pc_mon_level_current(&self) -> u8 {
    self.get_u8(PolishedCrystalMonDataOffset::PcMonLevel)
  }

  pub(crate) fn pc_mon_handler_friendship(&self) -> u8 {
    self.get_u8(PolishedCrystalMonDataOffset::PartyMonHappiness)
  }

  pub(crate) fn shininess(&self) -> bool {
    self.shininess_ability_nature_byte() >> 7 == 1
  }

  pub(crate) fn shininess_ability_nature_byte(&self) -> u8 {
    self.get_u8(PolishedCrystalMonDataOffset::ShininessAbilityNature)
  }

  pub fn bytes(&self) -> &[u8] {
    self.0.as_ref()
  }

  pub fn is_party(&self) -> bool {
    self.bytes().len() == PARTY_SIZE
  }

  pub fn polished_index_number(&self) -> u16 {
    let base_number = self.get_u8(PolishedCrystalMonDataOffset::Species);
    let dex_bits = (self.get_u8(PolishedCrystalMonDataOffset::GenderEggForm) as u16) << 3;
    let ret_val = base_number as u16 | (dex_bits & 0x100u16);
    ret_val
  }

  /**
   * Trivial; no such thing for Polished mons.
   */
  pub fn encrypt(&self) {}

  /**
   * Trivial; no such thing for Polished mons.
   */
  pub fn decrypt(&self) {}

  pub fn decrypted(&mut self) -> &mut Self {
    self.decrypt();
    self
  }

  pub fn species_and_form(&self) -> Result<PolishedPkmSpeciesAndForm> {
    let polished_index_number = self.polished_index_number();
    let form_index = self.get_form_index();
    let polished_species = PolishedPkmSpecies::from(polished_index_number);
    Ok(PolishedPkmSpeciesAndForm::new(polished_species, form_index))
  }

  fn get_form_index(&self) -> PolishedFormIndex {
    let form_byte = self.get_u8(PolishedCrystalMonDataOffset::GenderEggForm) & 0x1f;
    PolishedFormIndex::from(if form_byte == 0 { 1 } else { form_byte })
  }

  pub fn held_item_index(&self) -> PolishedItemIndex {
    PolishedItemIndex::from(self.get_u8(PolishedCrystalMonDataOffset::HeldItem) as u16)
  }

  pub fn trainer_id(&self) -> u16 {
    self.get_u16_le(PolishedCrystalMonDataOffset::TrainerId)
  }

  pub fn secret_id(&self) -> u16 {
    // A placeholder value, due to the lack of secret ID's in Pokémon Polished Crystal.
    0u16
  }

  pub fn exp(&self) -> u32 {
    u32::from(self.get_u24_le(PolishedCrystalMonDataOffset::Exp))
  }

  pub fn ability_index_raw(&self) -> u8 {
    (((self.get_u8(PolishedCrystalMonDataOffset::ShininessAbilityNature) >> 5) & 0x3u8) + 2) % 3
  }

  pub fn nature_raw(&self) -> u8 {
    self.get_u8(PolishedCrystalMonDataOffset::ShininessAbilityNature) & 0x1f
  }

  pub fn nature(&self) -> Result<NatureIndex> {
    Ok(NatureIndex::try_from(self.nature_raw())?)
  }

  pub fn gender(&self) -> Gender {
    let species_and_form = self.species_and_form().unwrap();
    let form_metadata = species_and_form.get_form_metadata();

    if form_metadata.gender_ratio == GenderRatio::Genderless {
      Genderless
    } else if form_metadata.gender_ratio == GenderRatio::AllMale {
      Male
    } else if form_metadata.gender_ratio == GenderRatio::AllFemale {
      Female
    } else {
      if (self.get_u8(PolishedCrystalMonDataOffset::GenderEggForm) >> 7) == 1 {
        Female
      } else {
        Male
      }
    }
  }

  pub fn evs(&self) -> Stats8 {
    Stats8::from_bytes(self.get_array(PolishedCrystalMonDataOffset::Evs))
  }

  pub fn pc_mon_pokerus(&self) -> Pokerus {
    Pokerus::from_byte(self.get_u8(PolishedCrystalMonDataOffset::PcMonPokerus))
  }

  pub fn nickname_raw(&self) -> [u8; 10] {
    let raw_nickname = self.get_array::<10>(PolishedCrystalMonDataOffset::PcMonNickname);
    raw_nickname
  }

  pub fn ot_nickname_raw(&self) -> [u8; 7] {
    self.get_array::<7>(PolishedCrystalMonDataOffset::PcMonOTNickname)
  }

  pub fn pc_mon_nickname(&self) -> PolishedCrystalMonNicknameString {
    PolishedCrystalMonNicknameString::from_bytes(self.nickname_raw())
  }

  pub fn pc_mon_move_info(&self) -> MovesWithOnlyPPUp {
    let move_1_index = self.get_u8(PolishedCrystalMonDataOffset::Move1);
    let move_2_index = self.get_u8(PolishedCrystalMonDataOffset::Move2);
    let move_3_index = self.get_u8(PolishedCrystalMonDataOffset::Move3);
    let move_4_index = self.get_u8(PolishedCrystalMonDataOffset::Move4);

    let pp_up_1_index = (self.get_u8(PolishedCrystalMonDataOffset::PcMonPpUps)) & 3;
    let pp_up_2_index = ((self.get_u8(PolishedCrystalMonDataOffset::PcMonPpUps)) >> 2) & 3;
    let pp_up_3_index = ((self.get_u8(PolishedCrystalMonDataOffset::PcMonPpUps)) >> 4) & 3;
    let pp_up_4_index = ((self.get_u8(PolishedCrystalMonDataOffset::PcMonPpUps)) >> 6) & 3;

    // We store the move indices as being relative to Polished Crystal's move system.
    MovesWithOnlyPPUp::new([
      PolishedCrystalMoveSlot::new(MoveSlot::from_u16(move_1_index as u16), pp_up_1_index),
      PolishedCrystalMoveSlot::new(MoveSlot::from_u16(move_2_index as u16), pp_up_2_index),
      PolishedCrystalMoveSlot::new(MoveSlot::from_u16(move_3_index as u16), pp_up_3_index),
      PolishedCrystalMoveSlot::new(MoveSlot::from_u16(move_4_index as u16), pp_up_4_index),
    ])
  }

  pub fn ivs(&self) -> PolishedCrystalIvs {
    PolishedCrystalIvs::from_bytes(&self.get_array::<3>(PolishedCrystalMonDataOffset::Ivs))
  }

  pub fn is_egg(&self) -> bool {
    ((self.get_u8(PolishedCrystalMonDataOffset::GenderEggForm) >> 6) & 0x1) > 0
  }

  pub fn is_nicknamed(&self) -> bool {
    let padded_nickname = concat_arrays!([0u8; 16], self.nickname_raw());
    !SizedUtf16String::<26>::from_bytes(padded_nickname).is_empty()
  }

  pub fn met_date(&self) -> PokeDate {
    PokeDate::new(0, 0, 0)
  }



  pub fn
  polished_location_caught(&self) -> PolishedLocation {
    PolishedLocation::from(self.get_u8(PolishedCrystalMonDataOffset::PcMonLocationCaught) as u16)
  }

  fn polished_ball_raw(&self) -> u8 {
    self.get_u8(PolishedCrystalMonDataOffset::PcMonBallCaught)
  }

  pub fn polished_ball_caught(&self) -> PolishedBall {
    PolishedBall::from(self.polished_ball_raw())
  }

  fn met_level_raw(&self) -> u8 {
    self.get_u8(PolishedCrystalMonDataOffset::PcMonLevelCaught)
  }

  pub fn level_caught(&self) -> u8 {
    self.met_level_raw()
  }

  pub fn time_of_day_caught(&self) -> u8 {
    (self.get_u8(PolishedCrystalMonDataOffset::PcMonTimeOfDayCaught) >> 5 ) & 0x3
  }

  fn hyper_training_raw(&self) -> u8 {
    self.get_u8(PolishedCrystalMonDataOffset::PcMonHyperTraining)
  }

  pub fn pc_mon_hyper_training(&self) -> HyperTraining {
    HyperTraining::from_byte(self.hyper_training_raw())
  }

  // ------------------------------------------------------------------
  // Party-only fields  (offsets 232 – 259)
  // ------------------------------------------------------------------



  // ------------------------------------------------------------------
  // Encryption
  // ------------------------------------------------------------------

  fn get_u24_le(&self, offset: PolishedCrystalMonDataOffset) -> u32 {
    let offset_as_usize = offset.1 as usize;
    read_u24_be!(self.bytes(), offset_as_usize)
  }
}

// ==================================================================
// Setters  (available only on PK2PolishedCrystalBufferMut)
// ==================================================================

#[cfg(feature = "wasm")]
impl<S: AsRef<[u8]> + AsMut<[u8]>> PK2PolishedCrystalBuffer<S> {
  fn bytes_mut(&mut self) -> &mut [u8] {
    self.0.as_mut()
  }

  pub fn set_checksum(&mut self, v: u16) {
    // Nonexistent for Polisher Crystal
  }

  pub fn set_species_form_gender_egg_status(&mut self, species_and_form: &SpeciesForm) {

    // The species byte is stored in two bytes: one at the start of the byte buffer, and the
    // second that also stores Pokémon form and egg information.
    let species_form = convert_to_polished_species_and_form(species_and_form);
    let species_byte: u16 = species_form.species.into();
    self.set_u8(
      PolishedCrystalMonDataOffset::Species,
      (species_byte & 0xffu16) as u8,
    );

    // Set remaining species info, form, egg and gender
    self.set_flag(
      PolishedCrystalMonDataOffset::GenderEggForm,
      7,
      self.gender() != Female,
    );
    self.set_flag(
      PolishedCrystalMonDataOffset::GenderEggForm,
      6,
      self.is_egg(),
    );
    self.set_flag(
      PolishedCrystalMonDataOffset::GenderEggForm,
      5,
      species_byte > 255,
    );
    self.set_flags_from_unsigned_int(
      PolishedCrystalMonDataOffset::GenderEggForm,
      BoundedU8::try_from(0u8).unwrap(),
      BoundedU8::try_from(5u8).unwrap(),
      species_and_form.get_form_index() & 32,
    );
  }

  pub fn set_held_item_index(&mut self, v: PolishedItemIndex) {
    self.set_u16_le(PolishedCrystalMonDataOffset::HeldItem, v.get());
  }

  pub fn set_trainer_id(&mut self, v: u16) {
    self.set_u16_le(PolishedCrystalMonDataOffset::TrainerId, v);
  }

  pub fn set_secret_id(&mut self, v: u16) {
    return;
  }

  pub fn set_exp(&mut self, v: u32) {
    self.set_u32_le(PolishedCrystalMonDataOffset::Exp, v);
  }




  fn set_evs_raw(&mut self, v: &[u8; 6]) {
    self.set_array(PolishedCrystalMonDataOffset::Evs, v);
  }

  pub fn set_evs(&mut self, v: Stats8) {
    self.set_evs_raw(&v.to_bytes());
  }

  pub fn set_pokerus(&mut self, v: Pokerus) {
    self.set_u8(PolishedCrystalMonDataOffset::PcMonPokerus, v.to_byte());
  }

  fn set_nickname_raw(&mut self, v: &[u8; 10]) {
    self.set_array(PolishedCrystalMonDataOffset::PcMonNickname, v);
  }

  pub fn set_nickname(&mut self, v: &PolishedCrystalMonNicknameString) {
    self.set_nickname_raw(&v.bytes());
  }

  pub fn set_move_slots(&mut self, v: &MovesWithOnlyPPUp) {
    v.write_spans(self.bytes_mut(), MOVE_DATA_OFFSETS, PpUpStorage::FourBytes);
  }

  pub fn set_ivs(&mut self, v: &PolishedCrystalIvs) {
    // todo!("Set Iv's for Polished Crystal mons")
  }

  pub(crate) fn set_shininess_ability_nature(&mut self, p0: &PK2PolishedCrystal) {
    let ability_number = AbilityNumber::from(self.ability_index_raw() * 2);
    let nature = self.nature().unwrap();

    let byte_to_set = generate_shininess_ability_nature_byte(
      self.shininess(),
      ability_number, nature);

    PK2PolishedCrystalBuffer::set_u8(self, PolishedCrystalMonDataOffset::ShininessAbilityNature,
                                     byte_to_set);
  }


  pub fn set_is_nicknamed(&mut self, v: bool) {
    self.set_flag(PolishedCrystalMonDataOffset::PcMonNickname, 31, v);
  }


  pub fn set_handler_friendship(&mut self, v: u8) {
    self.set_u8(PolishedCrystalMonDataOffset::PcMonFriendship, v);
  }


  pub fn set_egg_date(&mut self, v: Option<PokeDate>) {
    // We don't keep track of egg date in Polished Crystal, so we basically do nothing.
  }

  pub fn set_met_date(&mut self, v: Option<PokeDate>) {
    // We don't keep track of met date in Polished Crystal, so we basically do nothing.
  }


  fn set_polished_ball_raw(&mut self, v: u8) {
    self.set_u8(PolishedCrystalMonDataOffset::PcMonBallCaught, v);
  }

  pub fn set_polished_ball(&mut self, v: PolishedBall) {
    self.set_polished_ball_raw(v as u8);
  }





  fn set_hyper_training_raw(&mut self, v: u8) {
    self.set_u8(PolishedCrystalMonDataOffset::PcMonHyperTraining, v);
  }

  pub fn set_hyper_training(&mut self, v: HyperTraining) {
    self.set_hyper_training_raw(v.to_byte());
  }





  // ------------------------------------------------------------------
  // Party-only fields  (offsets 232 – 259)
  // ------------------------------------------------------------------



  fn set_handler_name_raw(&mut self, handler_name: &[u8; 26]) {
    self.set_array(PolishedCrystalMonDataOffset::PcMonOTNickname, handler_name)
  }

  fn set_flags_from_unsigned_int(
    &mut self,
    offset: PolishedCrystalMonDataOffset,
    start: BoundedU8<7>,
    exclusive_end: BoundedU8<7>,
    num: u16,
  ) {
    for i in start.to_usize()..exclusive_end.to_usize() {
      self.set_flag(offset, i, num.bit(i as u16));
    }
  }
}

// ==================================================================
// Trait impls
// ==================================================================

#[cfg(feature = "wasm")]
impl<S: AsRef<[u8]>> AsBytes for PK2PolishedCrystalBuffer<S> {
  fn as_bytes(&self) -> &[u8] {
    self.0.as_ref()
  }
}

#[cfg(feature = "wasm")]
impl<S: AsRef<[u8]> + AsMut<[u8]>> AsBytesMut for PK2PolishedCrystalBuffer<S> {
  fn as_bytes_mut(&mut self) -> &mut [u8] {
    self.0.as_mut()
  }
}

#[cfg(feature = "wasm")]
impl<S: AsRef<[u8]>> Checksum for PK2PolishedCrystalBuffer<S> {
  type A = ChecksumU16Le;
  const SPAN_START: usize = 8;
  const SPAN_END: usize = BOX_SIZE;
}

#[cfg(feature = "wasm")]
impl<S: AsRef<[u8]> + AsMut<[u8]>> RefreshChecksum for PK2PolishedCrystalBuffer<S> {
  const STORED_OFFSET: usize = CHECKSUM_OFFSET;
}

pub fn generate_shininess_ability_nature_byte(is_shiny: bool, ability_number: AbilityNumber,
                                              nature_index: NatureIndex) -> u8 {

  // We must craft a byte that encodes information about the given parameters.
  let mut ret_val = 0;

  // Shiny:
  // byte >> 7 == 1 for shiny
  // byte >> 7 == 0 for non-shiny
  // I.e. first big-endian bit is shininess X000 0000
  if is_shiny {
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
    AbilityNumber::Hidden => { ret_val = ret_val | (4 << 5) }
  }

  ret_val
}

#[cfg(feature = "wasm")]
#[cfg(test)]
mod tests {
  use crate::rom_hacks::polished_crystal::PK2PolishedCrystal;
  use pkm_rs_resources::polished_crystal::polished_crystal_moves::PolishedCrystalMove;
  // todo!() A UI test case that verifies we can open up a save file, move a single mon within the
  // file, and then close and save it.


  fn set_first_move(pkm: PK2PolishedCrystal, pkm_move: PolishedCrystalMove) {
    todo!()
  }
}