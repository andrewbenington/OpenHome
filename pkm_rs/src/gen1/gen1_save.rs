use std::mem::offset_of;

use super::{BOX_COUNT_INTL_U8, BoxIndexIntl, BoxSlotIntl, PK1_BOXDATA_SIZE_INTL};
use crate::gen1::gen1_pokemon_index::SpeciesGen1;
use crate::gen1::pk1_buffer::{Pk1IntlBoxBuffer, Pk1IntlFile};
use crate::gen1::{BOX_COUNT_INTL, BOX_SLOTS_INTL, Pk1Intl, STRING_LENGTH_INTL};
use crate::result::{Error, Result};
use crate::strings::Gen1StringIntl;
use crate::util;

use arrayref::{array_mut_ref, array_ref};
use pkm_rs_types::{BinaryGender, Language, NationalDex, OriginGame, read_u16_le};
use static_assertions::const_assert_eq;
use zerocopy::{
    FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned, transmute_mut, transmute_ref,
};

const SAVE_SIZE_BYTES: usize = 0x8000;
const BOX_DATA_SIZE_INTL: usize = (((11 * 2) + PK1_BOXDATA_SIZE_INTL + 1) * BOX_SLOTS_INTL) + 2; // 0x462

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u32)]
enum Offsets {
    TrainerName = 0x2598,
    //DexCaught = 0x25A3,
    //DexSeen = 0x25B6,
    Items = 0x25C9,
    Money = 0x25F3,
    //Rival = 0x25F6,
    //Options = 0x2601,
    //Badges = 0x2602,
    TID16 = 0x2605,
    PikaFriendship = 0x271C,
    //PikaBeachScore = 0x2741,
    //PrinterBrightness = 0x2744,
    PCItems = 0x27E6,
    CurrentBoxIndex = 0x284C,
    //HallOfFameCount = 0x284E,
    //Coin = 0x2850,
    //ObjectSpawnFlags = 0x2852,
    //EventWork = 0x289C,
    Starter = 0x29C3,
    //EventFlag = 0x29F3,
    //PlayTime = 0x2CED,
    //Daycare = 0x2CF4,
    //Party = 0x2F2C,
    CurrentBox = 0x30C0,
    Checksum = 0x3523,
}

const STORED_PKM_SIZE_INTL: usize = 69;

const SIZE_BOX_LIST: usize =
    ((STRING_LENGTH_INTL * 2) + PK1_BOXDATA_SIZE_INTL + 1) * BOX_COUNT_INTL + 2;

const BOX_COUNT_HALVED: u8 = BOX_COUNT_INTL_U8 / 2;
#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = Gen1SaveIntlRust))]
#[derive(Debug, Clone)]
pub struct Gen1SaveIntl {
    bytes: Vec<u8>,
    game: Option<OriginGame>,
    language: Language,
}

impl Gen1SaveIntl {
    pub fn from_bytes(bytes: &[u8], game: Option<OriginGame>, language: Language) -> Result<Self> {
        let byte_length = bytes.len();

        if byte_length != SAVE_SIZE_BYTES {
            return Err(Error::buffer_size_with_source(
                "gen 1 save file",
                SAVE_SIZE_BYTES,
                byte_length,
            ));
        }

        let mut save = Self {
            bytes: bytes.to_vec(),
            game,
            language,
        };
        if save.game.is_none() && save.has_yellow_data() {
            save.game = Some(OriginGame::Yellow)
        }

        Ok(save)
    }

    pub fn get_bytes_copied(&self) -> Vec<u8> {
        self.bytes.clone()
    }

    pub const fn game(&self) -> Option<OriginGame> {
        self.game
    }

    pub const fn language(&self) -> Language {
        self.language
    }

    pub fn current_box_index_raw(&self) -> u8 {
        self.bytes[Offsets::CurrentBoxIndex as usize] & 0x7F
    }

    fn current_box_bytes(&self) -> &[u8; BOX_DATA_SIZE_INTL] {
        array_ref![
            &self.bytes,
            Offsets::CurrentBox as usize,
            BOX_DATA_SIZE_INTL
        ]
    }

    fn current_box_bytes_mut(&mut self) -> &mut [u8; BOX_DATA_SIZE_INTL] {
        array_mut_ref![
            &mut self.bytes,
            Offsets::CurrentBox as usize,
            BOX_DATA_SIZE_INTL
        ]
    }

    fn box_bytes(&self, index: BoxIndexIntl) -> &[u8; BOX_DATA_SIZE_INTL] {
        let offset = Self::box_data_offset(index);
        array_ref![self.bytes, offset, BOX_DATA_SIZE_INTL]
    }

    fn box_bytes_mut(&mut self, index: BoxIndexIntl) -> &mut [u8; BOX_DATA_SIZE_INTL] {
        let offset = Self::box_data_offset(index);
        array_mut_ref![self.bytes, offset, BOX_DATA_SIZE_INTL]
    }

    fn box_data_offset(index: BoxIndexIntl) -> usize {
        if index < BOX_COUNT_HALVED {
            Self::box_offset_first_half(index)
        } else {
            Self::box_offset_second_half(index)
        }
    }

    fn box_offset_first_half(index: BoxIndexIntl) -> usize {
        0x4000 + (index * BOX_DATA_SIZE_INTL)
    }

    const fn box_offset_second_half(index: BoxIndexIntl) -> usize {
        0x6000 + ((index.get() - BOX_COUNT_HALVED) as usize * BOX_DATA_SIZE_INTL)
    }

    fn current_box_is_flushed(&self) -> bool {
        (self.bytes[Offsets::CurrentBoxIndex as usize] & 0x80) != 0
    }

    fn get_box(&self, box_index: BoxIndexIntl) -> Gen1BoxIntl {
        let box_bytes = if box_index.get() == self.current_box_index_raw() {
            self.current_box_bytes()
        } else {
            self.box_bytes(box_index)
        };

        *Gen1BoxIntl::new(box_bytes)
    }

    pub fn get_box_name(&self, box_index: BoxIndexIntl) -> String {
        format!("BOX{:2}", box_index.get())
    }

    fn get_box_mut(&mut self, box_index: BoxIndexIntl) -> &mut Gen1BoxIntl {
        let box_bytes = if box_index.get() == self.current_box_index_raw() {
            self.current_box_bytes_mut()
        } else {
            self.box_bytes_mut(box_index)
        };

        Gen1BoxIntl::new_mut(box_bytes)
    }

    pub fn get_mon_at(
        &self,
        box_index: BoxIndexIntl,
        box_slot: BoxSlotIntl,
    ) -> Option<Result<Pk1Intl>> {
        let pc_box = self.get_box(box_index);
        let Some(mon_buffer) = pc_box.get_pk1_at(box_slot) else {
            return None;
        };

        Pk1Intl::try_from_file_and_save(&mon_buffer, Some(self)).map(Ok)
    }

    pub fn set_mon_at(
        &mut self,
        box_index: BoxIndexIntl,
        box_slot: BoxSlotIntl,
        mon: Option<Pk1Intl>,
    ) {
        let pk1_file: Pk1IntlFile = if let Some(mon) = mon.as_ref() {
            mon.try_into().unwrap()
        } else {
            Pk1IntlFile::empty_slot()
        };

        // write bytes to box slot
        self.get_box_mut(box_index).set_pk1_at(box_slot, &pk1_file);
    }

    pub fn trainer_name(&self) -> &Gen1StringIntl {
        transmute_ref!(array_ref![
            self.bytes,
            Offsets::TrainerName as usize,
            STRING_LENGTH_INTL
        ])
    }

    pub fn trainer_id(&self) -> u16 {
        read_u16_le!(self.bytes, Offsets::TID16 as usize)
    }

    pub const fn trainer_gender(&self) -> BinaryGender {
        BinaryGender::Male
    }

    pub fn pikachu_friendship(&self) -> u8 {
        self.bytes[Offsets::PikaFriendship as usize]
    }

    pub fn starter(&self) -> Option<NationalDex> {
        let starter_raw = self.bytes[Offsets::Starter as usize];
        let species = SpeciesGen1::from_byte(starter_raw)?;
        Some(species.into_ndex())
    }

    pub fn has_yellow_data(&self) -> bool {
        self.starter() == Some(NationalDex::Pikachu) || self.pikachu_friendship() > 0
    }

    pub fn is_trainers_starter_pikachu(&self, mon: &Pk1IntlFile) -> bool {
        let national_dex = mon.box_data.species_index.get().map(|idx| idx.into_ndex());

        matches!(
            national_dex,
            Some(NationalDex::Pikachu | NationalDex::Raichu)
        ) && matches!(self.game(), Some(OriginGame::Yellow))
            && mon.box_data.trainer_id.get() == self.trainer_id()
    }

    pub fn current_pc_box_idx(&self) -> Option<BoxIndexIntl> {
        BoxIndexIntl::check_bound(self.current_box_index_raw()).ok()
    }

    pub const fn is_save(bytes: &[u8]) -> bool {
        bytes.len() == SAVE_SIZE_BYTES
    }

    pub fn display_tid(&self) -> String {
        util::five_digit_trainer_id_padded(self.trainer_id())
    }

    pub const fn includes_origin(origin: OriginGame) -> bool {
        matches!(
            origin,
            OriginGame::Red | OriginGame::BlueGreen | OriginGame::Yellow
        )
    }

    pub fn box_mon_count(&self, box_index: BoxIndexIntl) -> usize {
        let pc_box = self.get_box(box_index);
        BoxSlotIntl::all()
            .filter(|&box_slot| !pc_box.get_pk1_at(box_slot).is_none())
            .count()
    }

    pub fn pc_mon_count(&self) -> usize {
        BoxIndexIntl::all()
            .map(|box_index| self.box_mon_count(box_index))
            .sum()
    }

    pub fn convert_ohpkm(
        &self,
        ohpkm: crate::ohpkm::OhpkmV2,
        strategy: crate::convert_strategy::ConvertStrategy,
    ) -> Result<Pk1Intl> {
        use crate::ohpkm::OhpkmConvert;
        Pk1Intl::from_ohpkm(&ohpkm, strategy)
    }
}

const TOTAL_PC_MON_COUNT: usize = BOX_SLOTS_INTL * BOX_COUNT_INTL;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct BoxSpeciesIndex(u8);

const EMPTY_BOX_INDEX: u8 = 0xff;

impl BoxSpeciesIndex {
    pub const fn parse(self) -> Option<SpeciesGen1> {
        match self.0 {
            EMPTY_BOX_INDEX => None,
            other_byte => SpeciesGen1::from_byte(other_byte),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct Gen1BoxIntl {
    _padding: u8,
    species_indexes: [BoxSpeciesIndex; BOX_SLOTS_INTL],
    _gap: u8,
    pub pkm_box_data: [Pk1IntlBoxBuffer; BOX_SLOTS_INTL],
    pub trainer_names: [Gen1StringIntl; BOX_SLOTS_INTL],
    pub nicknames: [Gen1StringIntl; BOX_SLOTS_INTL],
}

impl Gen1BoxIntl {
    const fn new(bytes: &[u8; BOX_DATA_SIZE_INTL]) -> &Self {
        transmute_ref!(bytes)
    }

    fn new_mut(bytes: &mut [u8; BOX_DATA_SIZE_INTL]) -> &mut Self {
        transmute_mut!(bytes)
    }

    fn get_pk1_at(&self, box_slot: BoxSlotIntl) -> Option<Pk1IntlFile> {
        let box_data: Pk1IntlBoxBuffer = self.pkm_box_data[box_slot.to_usize()];
        let trainer_name = self.trainer_names[box_slot.to_usize()];
        let nickname = self.nicknames[box_slot.to_usize()];
        Pk1IntlFile::from_box_data(box_data, trainer_name, nickname)
    }

    const fn set_pk1_at(&mut self, box_slot: BoxSlotIntl, mon: &Pk1IntlFile) {
        self.pkm_box_data[box_slot.to_usize()] = mon.box_data;
        self.trainer_names[box_slot.to_usize()] = mon.trainer_name;
        self.nicknames[box_slot.to_usize()] = mon.nickname;
    }
}

const_assert_eq!(size_of::<Gen1BoxIntl>(), BOX_DATA_SIZE_INTL);
const_assert_eq!(offset_of!(Gen1BoxIntl, pkm_box_data), BOX_PKM_DATA_OFFSET);
const_assert_eq!(
    offset_of!(Gen1BoxIntl, trainer_names),
    BOX_TRAINER_NAME_OFFSET
);
const_assert_eq!(offset_of!(Gen1BoxIntl, nicknames), BOX_NICKNAME_OFFSET);

const BOX_PKM_DATA_OFFSET: usize = 0x16;
const BOX_TRAINER_NAME_OFFSET: usize = 0x2aa;
const BOX_NICKNAME_OFFSET: usize = 0x386;

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::LazyLock;

    use pkm_rs_resources::lookup;
    use pkm_rs_types::Language;

    use super::*;
    use crate::gen1::Pk1Intl;
    use crate::tests;
    use crate::tests::TestResult;

    static BLUE_SAVE: LazyLock<Gen1SaveIntl> = LazyLock::new(|| {
        let path = Path::new("gen1").join("blue.sav");
        let bytes = tests::save_bytes_from_file(&path).expect("blue.sav exists");
        Gen1SaveIntl::from_bytes(&bytes, Some(OriginGame::BlueGreen), Language::English)
            .expect("blue.sav loads successfully")
    });

    #[test]
    fn all_mons() -> TestResult<()> {
        for box_index in BoxIndexIntl::all() {
            let pc_box = BLUE_SAVE.get_box(box_index);
            for box_slot in BoxSlotIntl::all() {
                let Some(pk1_file) = pc_box.get_pk1_at(box_slot) else {
                    println!("box {box_index}, slot {box_slot}: EMPTY");
                    continue;
                };

                let Some(mon) =
                    Pk1Intl::try_from_file_and_save(&pk1_file, Some::<&Gen1SaveIntl>(&BLUE_SAVE))
                else {
                    continue;
                };

                println!(
                    "box {box_index}, slot {box_slot}: {}",
                    lookup::species_name(mon.national_dex, Language::English)
                );
                println!("{:#?}", mon);
            }
        }

        Ok(())
    }

    #[derive(Debug, Clone, Copy)]
    struct ExpectedMonData {
        index: u8,
        slot: u8,
        national_dex: NationalDex,
        nickname: &'static str,
        trainer_name: &'static str,
    }

    impl ExpectedMonData {
        const fn new(
            index: u8,
            slot: u8,
            national_dex: NationalDex,
            nickname: &'static str,
            trainer_name: &'static str,
        ) -> Self {
            Self {
                index,
                slot,
                national_dex,
                nickname,
                trainer_name,
            }
        }
    }

    const EXPECTED_MONS: &[ExpectedMonData] = &[
        ExpectedMonData::new(0, 8, NationalDex::Blastoise, "BLASTOISE", "RoC"),
        ExpectedMonData::new(6, 19, NationalDex::Kabuto, "KABUTO", "RoC"),
        ExpectedMonData::new(8, 6, NationalDex::Tangela, "CRINKLES", "Trainer"),
    ];

    #[test]
    fn mon_data_is_expected() -> TestResult<()> {
        for ExpectedMonData {
            index,
            slot,
            national_dex,
            nickname,
            trainer_name,
        } in EXPECTED_MONS.iter().copied()
        {
            let box_index = BoxIndexIntl::check_bound(index).unwrap();
            let box_slot = BoxSlotIntl::check_bound(slot).unwrap();
            let mon = BLUE_SAVE.get_mon_at(box_index, box_slot).unwrap()?;

            assert_eq!(mon.national_dex, national_dex);
            assert_eq!(mon.nickname.to_string_lossy(), nickname);
            assert_eq!(mon.trainer_name.to_string_lossy(), trainer_name);
        }

        Ok(())
    }

    #[test]
    fn mon_updates_correctly() -> TestResult<()> {
        let mut save: Gen1SaveIntl = BLUE_SAVE.clone();

        let box_index = BoxIndexIntl::check_bound(8).unwrap();
        let box_slot = BoxSlotIntl::check_bound(6).unwrap();
        let tangela = save.get_mon_at(box_index, box_slot).unwrap()?;

        let box_index = BoxIndexIntl::check_bound(0).unwrap();
        let box_slot = BoxSlotIntl::check_bound(8).unwrap();
        save.set_mon_at(box_index, box_slot, Some(tangela));

        let updated_mon = save.get_mon_at(box_index, box_slot).unwrap()?;

        assert_eq!(updated_mon.national_dex, NationalDex::Tangela);
        assert_eq!(updated_mon.nickname.to_string_lossy(), "CRINKLES");
        assert_eq!(updated_mon.trainer_name.to_string_lossy(), "Trainer");

        Ok(())
    }
}
