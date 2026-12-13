use std::mem::offset_of;

use super::{BoxIndexIntl, BoxSlotIntl};
use crate::gen1::gen1_pokemon_index::SpeciesGen1;
use crate::gen1::pk1_buffer::{Pk1IntlBoxBuffer, Pk1IntlFile, Pk1IntlPartyData};
use crate::gen1::{
    BOX_COUNT_INTL, BOX_DATA_SIZE_INTL, BOX_SLOTS_INTL, PK1_SIZE_INTL, Pk1Intl, STRING_LENGTH_INTL,
};
use crate::strings::Gen1StringIntl;

use pkm_rs_types::{Language, NationalDex, OriginGame};
use static_assertions::const_assert_eq;
use zerocopy::{
    FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned, transmute_mut, transmute_ref,
};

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

    pub fn from_index(idx: SpeciesGen1) -> Self {
        Self(idx.to_u8())
    }

    pub fn from_optional_index(optional: Option<SpeciesGen1>) -> Self {
        match optional {
            Some(idx) => Self::from_index(idx),
            None => Self(EMPTY_BOX_INDEX),
        }
    }
}

const HEADER_END: u8 = 0xFF;

#[derive(Debug, Clone, Copy, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct Pk1BoxList<const SLOTS: usize, const PKM_SIZE: usize> {
    count: u8,
    species_indexes: [BoxSpeciesIndex; SLOTS],
    _header_end: u8, // seems to always be 0xff
    pub pkm_box_data: [Pk1IntlBoxBuffer; SLOTS],
    pub trainer_names: [Gen1StringIntl; SLOTS],
    pub nicknames: [Gen1StringIntl; SLOTS],
}

pub type Gen1BoxIntl = Pk1BoxList<BOX_SLOTS_INTL, { PK1_SIZE_INTL }>;

impl<const SLOTS: usize, const PKM_SIZE: usize> Pk1BoxList<SLOTS, PKM_SIZE> {
    const HEADER_SIZE: usize = SLOTS + 2;
    const BOX_DATA_SIZE: usize = ((STRING_LENGTH_INTL + PKM_SIZE + 1) * SLOTS) + 2;

    pub(crate) const fn new(bytes: &[u8; BOX_DATA_SIZE_INTL]) -> &Self {
        transmute_ref!(bytes)
    }

    pub(crate) fn new_mut(bytes: &mut [u8; BOX_DATA_SIZE_INTL]) -> &mut Self {
        transmute_mut!(bytes)
    }

    pub(crate) fn get_pk1_at(&self, box_slot: BoxSlotIntl) -> Option<Pk1IntlFile> {
        let box_data: Pk1IntlBoxBuffer = self.pkm_box_data[box_slot.to_usize()];
        let trainer_name = self.trainer_names[box_slot.to_usize()];
        let nickname = self.nicknames[box_slot.to_usize()];
        Pk1IntlFile::from_box_data(box_data, trainer_name, nickname)
    }

    pub(crate) const fn set_pk1_at(&mut self, box_slot: BoxSlotIntl, mon: &Pk1IntlFile) {
        self.pkm_box_data[box_slot.to_usize()] = mon.box_data[0];
        self.trainer_names[box_slot.to_usize()] = mon.trainer_names[0];
        self.nicknames[box_slot.to_usize()] = mon.nicknames[0];
    }
}

const BOX_PKM_DATA_OFFSET: usize = 0x16;
const BOX_TRAINER_NAME_OFFSET: usize = 0x2aa;
const BOX_NICKNAME_OFFSET: usize = 0x386;

const_assert_eq!(size_of::<Gen1BoxIntl>(), BOX_DATA_SIZE_INTL);
const_assert_eq!(offset_of!(Gen1BoxIntl, pkm_box_data), BOX_PKM_DATA_OFFSET);
const_assert_eq!(
    offset_of!(Gen1BoxIntl, trainer_names),
    BOX_TRAINER_NAME_OFFSET
);
const_assert_eq!(offset_of!(Gen1BoxIntl, nicknames), BOX_NICKNAME_OFFSET);

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::LazyLock;

    use pkm_rs_resources::lookup;
    use pkm_rs_types::Language;

    use super::*;
    use crate::gen1::Pk1Intl;
    use crate::gen1::gen1_save::Gen1SaveIntl;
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
