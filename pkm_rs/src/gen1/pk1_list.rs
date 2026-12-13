use std::mem::offset_of;

use super::{BoxIndexIntl, BoxSlotIntl};
use crate::gen1::gen1_pokemon_index::SpeciesGen1;
use crate::gen1::pk1_buffer::{Pk1IntlBoxBuffer, Pk1IntlPartyData};
use crate::gen1::{
    BOX_COUNT_INTL, BOX_DATA_SIZE_INTL, BOX_SLOTS_INTL, PK1_FILE_SIZE, PK1_FILE_SIZE_NO_HEADER,
    PK1_SIZE_INTL, Pk1Intl, STRING_LENGTH_INTL,
};
use crate::result::{Error, Result};
use crate::strings::Gen1StringIntl;
use crate::traits::PkmBytes;

use arrayref::array_ref;
use pkm_rs_types::{Language, NationalDex, OriginGame};
use static_assertions::const_assert_eq;
use zerocopy::{
    FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned, transmute, transmute_mut,
    transmute_ref,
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

#[derive(Debug, Clone, Copy, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct Pk1PartyList<const SLOTS: usize, const PKM_SIZE: usize> {
    count: u8,
    species_indexes: [BoxSpeciesIndex; SLOTS],
    _header_end: u8, // seems to always be 0xff
    pub box_data: [Pk1IntlBoxBuffer; SLOTS],
    pub party_data: [Pk1IntlPartyData; SLOTS],
    pub trainer_names: [Gen1StringIntl; SLOTS],
    pub nicknames: [Gen1StringIntl; SLOTS],
}

pub type Gen1PartyIntl = Pk1PartyList<1, { PK1_SIZE_INTL }>;
pub type Pk1IntlFile = Pk1PartyList<1, { PK1_SIZE_INTL }>;

impl<const SLOTS: usize, const PKM_SIZE: usize> Pk1PartyList<SLOTS, PKM_SIZE> {
    pub fn refresh_header(&mut self) {
        self.count = 0;
        for slot in 0..SLOTS {
            let box_data = self.box_data[slot];
            if !box_data.is_empty_slot() {
                self.count += 1;
            }
            self.species_indexes[slot] =
                BoxSpeciesIndex::from_optional_index(box_data.species_index.get())
        }
    }

    pub fn header_is_valid(&self) -> bool {
        self._header_end == HEADER_END
    }
}

impl Pk1IntlFile {
    pub fn from_box_data(
        box_data: Pk1IntlBoxBuffer,
        trainer_name: Gen1StringIntl,
        nickname: Gen1StringIntl,
    ) -> Option<Self> {
        Some(Self {
            count: 1,
            species_indexes: [BoxSpeciesIndex::from_optional_index(
                box_data.species_index.get(),
            )],
            _header_end: HEADER_END,
            box_data: [box_data],
            party_data: [Pk1IntlPartyData::from_box_data(box_data).unwrap_or_default()],
            trainer_names: [trainer_name],
            nicknames: [nickname],
        })
    }

    pub const fn box_data(&self) -> Pk1IntlBoxBuffer {
        self.box_data[0]
    }

    pub const fn party_data(&self) -> Pk1IntlPartyData {
        self.party_data[0]
    }

    pub const fn trainer_name(&self) -> Gen1StringIntl {
        self.trainer_names[0]
    }

    pub const fn nickname(&self) -> Gen1StringIntl {
        self.nicknames[0]
    }

    // const fn refresh_header(&mut self) {
    //     if let Some(species_index) = self.box_data[0].species_index.get() {
    //         self.species_indexes[0] = BoxSpeciesIndex::from_index(species_index)
    //     }
    // }

    pub const fn into_bytes(self) -> [u8; PK1_FILE_SIZE] {
        transmute!(self)
    }

    pub const fn empty_slot() -> Self {
        transmute!([0u8; PK1_FILE_SIZE])
    }

    pub fn from_bytes_no_header(bytes: &[u8; PK1_FILE_SIZE_NO_HEADER]) -> Self {
        let mut bytes_with_header = [0u8; PK1_FILE_SIZE];
        bytes_with_header[HEADER_SIZE..].copy_from_slice(bytes);

        let mut pk1_file: Pk1IntlFile = transmute!(bytes_with_header);
        pk1_file.refresh_header();

        pk1_file
    }

    pub fn from_bytes_possible_header(bytes: &[u8; PK1_FILE_SIZE]) -> Self {
        let pk1_file: &Pk1IntlFile = transmute_ref!(bytes);
        if pk1_file.header_is_valid() {
            *pk1_file
        } else {
            Self::from_bytes_no_header(array_ref!(bytes, 0, PK1_FILE_SIZE_NO_HEADER))
        }
    }

    pub const fn is_empty_slot(&self) -> bool {
        self.box_data().species_index.get().is_none()
    }
}

impl PkmBytes for Pk1IntlFile {
    const BOX_SIZE: usize = PK1_FILE_SIZE;

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if let Some(no_header_array) = bytes.as_array::<PK1_FILE_SIZE_NO_HEADER>() {
            Ok(Pk1IntlFile::from_bytes_no_header(no_header_array))
        } else if let Some(possible_header_array) = bytes.as_array::<PK1_FILE_SIZE>() {
            Ok(Self::from_bytes_possible_header(possible_header_array))
        } else {
            Err(Error::buffer_size_with_source(
                "Pk1IntlFile",
                PK1_FILE_SIZE,
                bytes.len(),
            ))
        }
    }

    fn write_box_bytes(&self, bytes: &mut [u8]) {
        let _ = self.write_to(bytes); // TODO: make this trait method fallible?
    }
}

const SINGLE_SIZE: usize = size_of::<Gen1PartyIntl>();
const_assert_eq!(size_of::<Gen1PartyIntl>(), PK1_FILE_SIZE);

const_assert_eq!(size_of::<Pk1IntlFile>(), PK1_FILE_SIZE);
const_assert_eq!(offset_of!(Pk1IntlBoxBuffer, evs), 0x11);

const HEADER_SIZE: usize = 3;

const_assert_eq!(offset_of!(Pk1IntlFile, box_data), HEADER_SIZE);
const_assert_eq!(offset_of!(Pk1IntlFile, party_data), 0x21 + HEADER_SIZE);
const_assert_eq!(offset_of!(Pk1IntlFile, trainer_names), 0x2f);
const_assert_eq!(offset_of!(Pk1IntlFile, nicknames), 0x3a);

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
