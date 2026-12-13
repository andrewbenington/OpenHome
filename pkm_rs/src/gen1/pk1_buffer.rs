use crate::gen1::PK1_SIZE_INTL;
use crate::gen1::gen1_pokemon_index::OptionalSpeciesGen1;
use crate::gen1::gen1_zerocopy::MoveSlotZcpy;
use crate::gen1::pk1_box_list::{BoxSpeciesIndex, Pk1BoxList};
use crate::gen1::{gen1_pokemon_index::SpeciesGen1, gen1_zerocopy::MovePpData};
use crate::result::{Error, Result};
use crate::strings::Gen1StringIntl;
use crate::traits::PkmBytes;

use super::gen1_zerocopy::{BigEndianU16, BigEndianU24, StatsU16Zcpy, TypeGen1};
use arrayref::array_ref;
use pkm_rs_resources::moves::MoveSlots;
use pkm_rs_resources::species::GetSpeciesMetadata;
use pkm_rs_resources::stats::calculate_stats_gen1;
use pkm_rs_types::{Dvs, StatsPreSplit};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned, transmute, transmute_ref};

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct Pk1IntlBoxBuffer {
    pub(crate) species_index: OptionalSpeciesGen1,
    pub(crate) current_hp: BigEndianU16,
    pub(crate) level_stored: u8,
    pub(crate) status_condition: u8,
    pub(crate) type1: TypeGen1,
    pub(crate) type2: TypeGen1,
    pub(crate) held_item: Option<NonZeroU8>,
    pub(crate) moves: [MoveSlotZcpy; 4],
    pub(crate) trainer_id: BigEndianU16,
    pub(crate) exp: BigEndianU24,
    pub(crate) evs: StatsU16Zcpy,
    pub(crate) dv_16: BigEndianU16,
    pub(crate) move_pp_data: [MovePpData; 4],
}

impl Pk1IntlBoxBuffer {
    pub const fn exp(&self) -> u32 {
        self.exp.as_u32()
    }

    pub const fn set_exp(&mut self, v: u32) {
        self.exp = BigEndianU24::from_u32_truncated(v)
    }

    pub fn evs(&self) -> StatsPreSplit {
        self.evs.into()
    }

    pub fn set_evs(&mut self, v: StatsPreSplit) {
        self.evs = v.into()
    }

    pub const fn dvs(&self) -> Dvs {
        Dvs::from_stored_u16(self.dv_16.get())
    }

    pub const fn set_dvs(&mut self, v: Dvs) {
        self.dv_16 = BigEndianU16::new(v.into_stored_u16())
    }

    pub const fn move_slots(&self) -> MoveSlots {
        MoveSlots::new(
            self.moves[0].with_pp(self.move_pp_data[0]),
            self.moves[1].with_pp(self.move_pp_data[1]),
            self.moves[2].with_pp(self.move_pp_data[2]),
            self.moves[3].with_pp(self.move_pp_data[3]),
        )
    }

    pub const fn is_empty_slot(&self) -> bool {
        self.species_index.get().is_none()
    }
}

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct Pk1IntlPartyData {
    pub level: u8,
    pub stats_stored: StatsU16Zcpy,
}

impl Pk1IntlPartyData {
    pub fn from_box_data(box_data: Pk1IntlBoxBuffer) -> Option<Self> {
        let national_dex = box_data.species_index.get()?.into_ndex();
        let level = national_dex
            .get_species_metadata()
            .calculate_level(box_data.exp());
        Some(Self {
            level,
            stats_stored: calculate_stats_gen1(
                national_dex,
                box_data.dvs(),
                &box_data.evs(),
                level as u16,
            )
            .unwrap_or_default()
            .into(),
        })
    }
}

pub const PK1_FILE_SIZE: usize = 69;
pub const PK1_HEADER_SIZE: usize = 3;
pub const PK1_FILE_SIZE_NO_HEADER: usize = PK1_FILE_SIZE - PK1_HEADER_SIZE;

use static_assertions::const_assert_eq;
use std::{mem::offset_of, num::NonZeroU8};

const HEADER_END: u8 = 0xFF;

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct Pk1IntlFileHeader {
    // HEADER - present only in .pk1 files, seems to mimic the header used in the game's party buffer
    count: u8,      // always 1
    species: u8,    // should mirror species in box_data
    header_end: u8, // seems to always be 0xff. this byte can be used to detect whether a file is a Pk1File (as opposed to just box data)
}

impl Pk1IntlFileHeader {
    pub const fn for_species(species_index: SpeciesGen1) -> Self {
        Self {
            count: 1,
            species: species_index.to_u8(),
            header_end: HEADER_END,
        }
    }

    pub fn is_valid(&self) -> bool {
        dbg!(self.header_end);
        self.header_end == HEADER_END
    }
}

const_assert_eq!(size_of::<Pk1IntlFileHeader>(), PK1_HEADER_SIZE);

// #[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
// #[repr(C, packed)]
// pub struct Pk1IntlFile {
//     _header: Pk1IntlFileHeader,

//     // DATA
//     pub box_data: Pk1IntlBoxBuffer,
//     pub party_data: Pk1IntlPartyData,
//     pub trainer_name: Gen1StringIntl,
//     pub nickname: Gen1StringIntl,
// }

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
    use std::fs::File;
    use std::io::Read;
    use std::path::Path;

    use super::*;
    use crate::result::Error;
    use crate::tests::TestResult;

    #[test]
    fn read_exp() -> TestResult<()> {
        let path = Path::new("test-files")
            .join("pkm-files")
            .join("pk1")
            .join("mewtwo.pk1");

        let mut file = File::open(path).map_err(|e| Error::other(&e.to_string()))?;

        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)
            .map_err(|e| e.to_string())
            .unwrap();

        let mon = Pk1IntlFile::ref_from_bytes(&bytes).or(Err(Error::BufferSize {
            received: bytes.len(),
            expected: std::mem::size_of::<Pk1IntlFile>(),
            requirement_source: Some("Pk1File".to_owned()),
        }))?;

        assert!(mon.box_data().exp() == 428750);

        Ok(())
    }
}
