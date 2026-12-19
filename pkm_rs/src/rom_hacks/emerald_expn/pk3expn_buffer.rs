//use crate::checksum::{Checksum, ChecksumU16Le, RefreshChecksum};
use crate::result::Result;
use crate::rom_hacks::emerald_expn::conversion::species::pokemon_index::SpeciesEmeraldExpn;
use crate::rom_hacks::emerald_expn::pk3expn_zerocopy::{
    ContestZcpy, Pk3ExpnData0x1BZcpy, Pk3ExpnData0x1EZcpy, Pk3ExpnData0x2AZcpy,
    Pk3ExpnData0x2CZcpy, Pk3ExpnData0x4CZcpy, Pk3ExpnData0x12Zcpy, Pk3ExpnData0x13Zcpy,
    Pk3ExpnData0x20Zcpy, Pk3ExpnData0x24Zcpy, Pk3ExpnData0x34Zcpy, Pk3ExpnData0x46Zcpy,
    Pk3ExpnData0x48Zcpy, StatsU8Zcpy, TeraTypeEmeraldExpn,
};
use crate::strings::{Gen3Encoding, Gen3NicknameString, Gen3TrainerString};

use super::pk3expn_zerocopy::{LittleEndianU16, LittleEndianU32};

use pkm_rs_resources::ball::Ball;
use pkm_rs_resources::natures::NatureIndex;
use pkm_rs_types::{
    AbilityNumber, BinaryGender, ContestStats, HyperTraining, Ivs, Language, MarkingsFourShapes,
    OriginGame, Pokerus, Stats8,
};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

#[derive(Debug, Clone, Copy, Default, FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned)]
#[repr(C, packed)]
pub struct Pk3ExpnBoxRaw {
    // BoxPokemon
    pub(crate) personality_value: LittleEndianU32,
    pub(crate) trainer_id: LittleEndianU16,
    pub(crate) secret_id: LittleEndianU16,
    pub(crate) nickname_first_10_raw: [u8; 10],
    pub(crate) data_0x12: Pk3ExpnData0x12Zcpy,
    pub(crate) data_0x13: Pk3ExpnData0x13Zcpy,
    pub(crate) trainer_name: [u8; 7],
    pub(crate) data_0x1b: Pk3ExpnData0x1BZcpy,
    pub(crate) checksum: LittleEndianU16,
    pub(crate) data_0x1e: Pk3ExpnData0x1EZcpy,
    // PokemonSubstruct0
    pub(crate) data_0x20: Pk3ExpnData0x20Zcpy,
    pub(crate) data_0x24: Pk3ExpnData0x24Zcpy,
    pub(crate) pp_ups: u8,
    pub(crate) friendship: u8,
    pub(crate) data_0x2a: Pk3ExpnData0x2AZcpy,
    // PokemonSubstruct1
    pub(crate) data_0x2c: Pk3ExpnData0x2CZcpy,
    pub(crate) data_0x34: Pk3ExpnData0x34Zcpy,
    // PokemonSubstruct2
    pub(crate) evs: StatsU8Zcpy,
    pub(crate) contest: ContestZcpy,
    // PokemonSubstruct3
    pub(crate) pokerus: u8,
    pub(crate) met_location_index: u8,
    pub(crate) data_0x46: Pk3ExpnData0x46Zcpy,
    pub(crate) data_0x48: Pk3ExpnData0x48Zcpy,
    pub(crate) data_0x4c: Pk3ExpnData0x4CZcpy,
}

impl Pk3ExpnBoxRaw {
    pub fn nickname(&self, encoding: Gen3Encoding) -> Gen3NicknameString<12> {
        let mut array = [0u8; 12];
        array[..10].copy_from_slice(&self.nickname_first_10_raw);
        array[10] = self.data_0x24.parse().nickname_char_11();
        array[11] = self.data_0x2a.parse().nickname_char_12();
        Gen3NicknameString::<12>::from_raw(array, encoding)
    }
    pub fn set_nickname(&mut self, v: &Gen3NicknameString<12>) {
        let bytes = v.bytes();
        self.nickname_first_10_raw.copy_from_slice(&bytes[..10]);
        self.data_0x24.parse().set_nickname_char_11(bytes[10]);
        self.data_0x2a.parse().set_nickname_char_12(bytes[11]);
    }

    pub fn language(&self) -> Result<Language> {
        Ok(Language::try_from(self.data_0x12.parse().language())?)
    }
    pub const fn set_language(&mut self, v: Language) {
        self.data_0x12.parse().set_language(v as u8);
    }

    pub fn mint_nature(&self) -> Result<NatureIndex> {
        Ok(NatureIndex::try_from(self.data_0x12.parse().mint_nature())?)
    }
    pub const fn set_mint_nature(&mut self, v: NatureIndex) {
        self.data_0x12.parse().set_mint_nature(v.to_byte());
    }

    pub const fn is_bad_egg(&self) -> bool {
        self.data_0x13.parse().is_bad_egg()
    }
    pub const fn set_is_bad_egg(&mut self, v: bool) {
        self.data_0x13.parse().set_is_bad_egg(v);
    }

    pub const fn has_species(&self) -> bool {
        self.data_0x13.parse().has_species()
    }
    pub const fn set_has_species(&mut self, v: bool) {
        self.data_0x13.parse().set_has_species(v);
    }

    pub const fn is_egg_flag_1(&self) -> bool {
        self.data_0x13.parse().is_egg()
    }
    pub const fn set_is_egg_flag_1(&mut self, v: bool) {
        self.data_0x13.parse().set_is_egg(v);
    }

    pub const fn is_egg_flag_2(&self) -> bool {
        self.data_0x48.parse().is_egg()
    }
    pub const fn set_is_egg_flag_2(&mut self, v: bool) {
        self.data_0x48.parse().set_is_egg(v);
    }

    pub const fn block_box_rs(&self) -> bool {
        self.data_0x13.parse().block_box_rs()
    }
    pub const fn set_block_box_rs(&mut self, v: bool) {
        self.data_0x13.parse().set_block_box_rs(v);
    }

    pub const fn days_since_form_change(&self) -> u8 {
        self.data_0x13.parse().days_since_form_change()
    }
    pub const fn set_days_since_form_change(&mut self, v: u8) {
        self.data_0x13.parse().set_days_since_form_change(v);
    }

    pub const fn trainer_name(&self, encoding: Gen3Encoding) -> Gen3TrainerString<7> {
        Gen3TrainerString::<7>::from_raw(self.trainer_name, encoding)
    }

    pub const fn markings(&self) -> MarkingsFourShapes {
        MarkingsFourShapes::from_byte(self.data_0x1b.parse().markings())
    }
    pub fn set_markings(&mut self, v: MarkingsFourShapes) {
        self.data_0x1b.parse().set_markings(v.to_byte());
    }

    pub const fn compressed_status_raw(&self) -> u8 {
        self.data_0x1b.parse().compressed_status()
    }
    pub const fn set_compressed_status_raw(&mut self, v: u8) {
        self.data_0x1b.parse().set_compressed_status(v);
    }

    pub const fn hp_lost(&self) -> u16 {
        self.data_0x1e.parse().hp_lost()
    }
    pub const fn set_hp_lost(&mut self, v: u16) {
        self.data_0x1e.parse().set_hp_lost(v);
    }

    pub const fn is_shiny(&self) -> bool {
        self.data_0x1e.parse().is_shiny()
    }
    pub const fn set_is_shiny(&mut self, v: bool) {
        self.data_0x1e.parse().set_is_shiny(v);
    }

    pub fn species(&self) -> Result<SpeciesEmeraldExpn> {
        Ok(SpeciesEmeraldExpn::new(
            self.data_0x20.parse().species_index(),
        )?)
    }
    pub fn set_species(&mut self, v: SpeciesEmeraldExpn) {
        self.data_0x20.parse().set_species_index(v.into());
    }

    pub const fn tera_type(&self) -> TeraTypeEmeraldExpn {
        TeraTypeEmeraldExpn(self.data_0x20.parse().tera_type())
    }
    pub const fn set_tera_type(&mut self, v: TeraTypeEmeraldExpn) {
        self.data_0x20.parse().set_tera_type(v.get());
    }

    pub const fn held_item_index(&self) -> u16 {
        self.data_0x20.parse().held_item_index()
    }
    pub const fn set_held_item_index(&mut self, v: u16) {
        self.data_0x20.parse().set_held_item_index(v);
    }

    pub const fn exp(&self) -> u32 {
        self.data_0x24.parse().experience()
    }
    pub const fn set_exp(&mut self, v: u32) {
        self.data_0x24.parse().set_experience(v);
    }

    pub fn ball(&self) -> Ball {
        self.data_0x2a.parse().ball().into()
    }
    pub const fn set_ball(&mut self, v: Ball) {
        self.data_0x2a.parse().set_ball(v as u8);
    }

    // TODO: moves, evolution trackers

    pub const fn hyper_training(&self) -> HyperTraining {
        let data_1 = self.data_0x2c.parse();
        let data_2 = self.data_0x34.parse();

        HyperTraining {
            hp: data_1.hyper_trained_hp(),
            atk: data_1.hyper_trained_atk(),
            def: data_2.hyper_trained_def(),
            spa: data_2.hyper_trained_spa(),
            spd: data_2.hyper_trained_spd(),
            spe: data_2.hyper_trained_spe(),
        }
    }
    pub const fn set_hyper_training(&mut self, v: HyperTraining) {
        let mut data_1 = self.data_0x2c.parse();
        let mut data_2 = self.data_0x34.parse();

        data_1.set_hyper_trained_hp(v.hp);
        data_1.set_hyper_trained_atk(v.atk);
        data_2.set_hyper_trained_def(v.def);
        data_2.set_hyper_trained_spa(v.spa);
        data_2.set_hyper_trained_spd(v.spd);
        data_2.set_hyper_trained_spe(v.spe);
    }

    pub const fn met_level(&self) -> u8 {
        self.data_0x46.parse().met_level()
    }
    pub const fn set_met_level(&mut self, v: u8) {
        self.data_0x46.parse().set_met_level(v);
    }

    pub fn game_of_origin(&self) -> OriginGame {
        OriginGame::from(self.data_0x46.parse().game_of_origin())
    }
    pub const fn set_game_of_origin(&mut self, v: OriginGame) {
        self.data_0x46.parse().set_game_of_origin(v as u8);
    }

    pub const fn dynamax_level(&self) -> u8 {
        self.data_0x46.parse().dynamax_level()
    }
    pub const fn set_dynamax_level(&mut self, v: u8) {
        self.data_0x46.parse().set_dynamax_level(v);
    }

    pub fn trainer_gender(&self) -> BinaryGender {
        self.data_0x46.parse().trainer_gender().into()
    }
    pub fn set_trainer_gender(&mut self, v: BinaryGender) {
        self.data_0x46.parse().set_trainer_gender(v.into());
    }

    pub fn evs(&self) -> Stats8 {
        self.evs.into()
    }
    pub fn set_evs(&mut self, v: Stats8) {
        self.evs = v.into();
    }

    pub fn contest(&self) -> ContestStats {
        self.contest.into()
    }
    pub fn set_contest(&mut self, v: ContestStats) {
        self.contest = v.into();
    }

    pub const fn pokerus(&self) -> Pokerus {
        Pokerus::from_byte(self.pokerus)
    }
    pub const fn set_pokerus(&mut self, v: Pokerus) {
        self.pokerus = v.to_byte();
    }

    pub fn ivs(&self) -> Ivs {
        Ivs::from_u30(arbitrary_int::u30::extract_u32(
            self.data_0x48.parse().ivs(),
            0,
        ))
    }
    // TODO: ivs setter

    pub const fn can_gigantamax(&self) -> bool {
        self.data_0x48.parse().can_gigantamax()
    }
    pub const fn set_can_gigantamax(&mut self, v: bool) {
        self.data_0x48.parse().set_can_gigantamax(v);
    }

    // TODO: ribbons

    pub const fn is_shadow(&self) -> bool {
        self.data_0x4c.parse().is_shadow()
    }
    pub const fn set_is_shadow(&mut self, v: bool) {
        self.data_0x4c.parse().set_is_shadow(v);
    }

    pub fn ability_num(&self) -> Result<AbilityNumber> {
        Ok(arbitrary_int::u2::from_u8(self.data_0x4c.parse().ability_num() + 1).try_into()?)
    }
    pub const fn set_ability_num(&mut self, v: AbilityNumber) {
        let byte = match v.to_byte() {
            4 => 2,
            _ => v.to_byte() - 1,
        };
        self.data_0x4c.parse().set_ability_num(byte);
    }

    pub const fn is_fateful_encounter(&self) -> bool {
        self.data_0x4c.parse().is_fateful_encounter()
    }
    pub const fn set_is_fateful_encounter(&mut self, v: bool) {
        self.data_0x4c.parse().set_is_fateful_encounter(v);
    }

    pub const fn is_empty_slot(&self) -> bool {
        self.data_0x20.parse().species_index() == 0
    }
}
