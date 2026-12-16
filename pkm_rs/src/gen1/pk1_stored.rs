use std::mem::offset_of;

use arrayref::array_ref;
use static_assertions::const_assert_eq;
use zerocopy::{FromBytes, IntoBytes, transmute, transmute_ref};

use crate::gen1::PK1_FILE_SIZE_INTL;
use crate::gen1::gen1_pokemon_index::Pk1StoredSpeciesRaw;
use crate::gen1::pk1_buffer::{Pk1BoxRaw, Pk1PartyRaw};
use crate::gen1::pk1_list::{LIST_HEADER_END, Pk1PartyListRaw};
use crate::result::{Error, Result};
use crate::strings::Gen1StringIntl;
use crate::traits::PkmBytes;

const HEADER_SIZE: usize = 3;

const PK1_FILE_SIZE_NO_HEADER: usize = PK1_FILE_SIZE_INTL - HEADER_SIZE;

/// Pk1StoredRaw is an alias for a single-length pk1 list with party data. This is how PKHeX saves .pk1 files, and is equivalent
/// to how the game would store party data if the maximum party size was only 1
pub type Pk1StoredRaw = Pk1PartyListRaw<1, { PK1_FILE_SIZE_INTL }>;

impl Pk1StoredRaw {
    pub fn from_box_data(
        box_data: Pk1BoxRaw,
        trainer_name: Gen1StringIntl,
        nickname: Gen1StringIntl,
    ) -> Self {
        Self {
            count: 1,
            species_indexes: [Pk1StoredSpeciesRaw::from(box_data.species_raw)],
            _header_end: LIST_HEADER_END,
            box_data: [box_data],
            party_data: [Pk1PartyRaw::from_box_data(&box_data).unwrap_or_default()],
            trainer_names: [trainer_name],
            nicknames: [nickname],
        }
    }

    pub fn ref_from_bytes(buf: &[u8]) -> Result<&Self> {
        FromBytes::ref_from_bytes(buf).or(Err(Error::buffer_size(PK1_FILE_SIZE_INTL, buf.len())))
    }

    pub const fn box_data(&self) -> Pk1BoxRaw {
        self.box_data[0]
    }

    pub const fn party_data(&self) -> Pk1PartyRaw {
        self.party_data[0]
    }

    pub const fn trainer_name(&self) -> Gen1StringIntl {
        self.trainer_names[0]
    }

    pub const fn nickname(&self) -> Gen1StringIntl {
        self.nicknames[0]
    }

    pub const fn into_bytes(self) -> [u8; PK1_FILE_SIZE_INTL] {
        transmute!(self)
    }

    pub const fn empty_slot() -> Self {
        transmute!([0u8; PK1_FILE_SIZE_INTL])
    }

    pub fn from_bytes_no_header(bytes: &[u8; PK1_FILE_SIZE_NO_HEADER]) -> Self {
        let mut bytes_with_header = [0u8; PK1_FILE_SIZE_INTL];
        bytes_with_header[HEADER_SIZE..].copy_from_slice(bytes);

        let mut pk1_file: Pk1StoredRaw = transmute!(bytes_with_header);
        pk1_file.refresh_header();

        pk1_file
    }

    pub fn from_bytes_possible_header(bytes: &[u8; PK1_FILE_SIZE_INTL]) -> Self {
        let pk1_file: &Pk1StoredRaw = transmute_ref!(bytes);
        if pk1_file.header_is_valid() {
            *pk1_file
        } else {
            Self::from_bytes_no_header(array_ref!(bytes, 0, PK1_FILE_SIZE_NO_HEADER))
        }
    }

    pub const fn is_empty_slot(&self) -> bool {
        self.box_data().species_raw.is_empty()
    }
}

impl PkmBytes for Pk1StoredRaw {
    const BOX_SIZE: usize = PK1_FILE_SIZE_INTL;

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if let Some(no_header_array) = bytes.as_array::<PK1_FILE_SIZE_NO_HEADER>() {
            Ok(Pk1StoredRaw::from_bytes_no_header(no_header_array))
        } else if let Some(possible_header_array) = bytes.as_array::<PK1_FILE_SIZE_INTL>() {
            Ok(Self::from_bytes_possible_header(possible_header_array))
        } else {
            Err(Error::buffer_size_with_source(
                "Pk1FileIntl",
                PK1_FILE_SIZE_INTL,
                bytes.len(),
            ))
        }
    }

    fn write_box_bytes(&self, bytes: &mut [u8]) {
        let _ = self.write_to(bytes); // TODO: make this trait method fallible?
    }
}

const_assert_eq!(offset_of!(Pk1StoredRaw, box_data), HEADER_SIZE);
const_assert_eq!(offset_of!(Pk1StoredRaw, party_data), 0x21 + HEADER_SIZE);
const_assert_eq!(offset_of!(Pk1StoredRaw, trainer_names), 0x2f);
const_assert_eq!(offset_of!(Pk1StoredRaw, nicknames), 0x3a);

const_assert_eq!(size_of::<Pk1StoredRaw>(), PK1_FILE_SIZE_INTL);
