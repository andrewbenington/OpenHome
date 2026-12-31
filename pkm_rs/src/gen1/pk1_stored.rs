use std::mem::offset_of;

use arrayref::array_ref;
use static_assertions::const_assert_eq;
use zerocopy::{FromBytes, IntoBytes, transmute, transmute_ref};

use crate::gen1::gen1_pokemon_index::Pk1StoredSpeciesRaw;
use crate::gen1::gen1_string::Gen1StringRaw;
use crate::gen1::pk1_buffer::{Pk1BoxRaw, Pk1PartyRaw};
use crate::gen1::pk1_list::{LIST_HEADER_END, StoredPkmBoxList, StoredPkmPartyList};
use crate::gen1::{
    PK1_FILE_SIZE_INTL, PK1_FILE_SIZE_JP, PK1_FILE_SIZE_NO_HEADER_INTL, PK1_FILE_SIZE_NO_HEADER_JP,
    PK1_HEADER_SIZE, STRING_LENGTH_INTL, STRING_LENGTH_JP,
};
use crate::result::{Error, Result};
use crate::traits::PkmBytes;

pub type SingleStoredPkm<const STR_LEN: usize> = StoredPkmBoxList<1, STR_LEN>;

#[cfg(feature = "wasm")]
pub type SingleStoredPkmIntl = SingleStoredPkm<STRING_LENGTH_INTL>;
#[cfg(feature = "wasm")]
pub type SingleStoredPkmJp = SingleStoredPkm<STRING_LENGTH_JP>;

impl<const STR_LEN: usize> SingleStoredPkm<STR_LEN> {
    pub fn from_box_data(
        box_data: Pk1BoxRaw,
        trainer_name: Gen1StringRaw<STR_LEN>,
        nickname: Gen1StringRaw<STR_LEN>,
    ) -> Self {
        Self {
            count: 1,
            species_indexes: [Pk1StoredSpeciesRaw::from(box_data.species_raw)],
            _header_end: LIST_HEADER_END,
            box_data: [box_data],
            trainer_names: [trainer_name],
            nicknames: [nickname],
        }
    }

    pub fn empty() -> Self {
        Self {
            count: 0,
            species_indexes: [Pk1StoredSpeciesRaw::from_optional_index(None)],
            _header_end: LIST_HEADER_END,
            box_data: [Pk1BoxRaw::default()],
            trainer_names: [Gen1StringRaw::from_bytes(&[0u8; STR_LEN])],
            nicknames: [Gen1StringRaw::from_bytes(&[0u8; STR_LEN])],
        }
    }

    pub const fn box_data(&self) -> Pk1BoxRaw {
        self.box_data[0]
    }

    pub const fn trainer_name(&self) -> Gen1StringRaw<STR_LEN> {
        self.trainer_names[0]
    }

    pub const fn nickname(&self) -> Gen1StringRaw<STR_LEN> {
        self.nicknames[0]
    }

    pub fn is_empty_slot(&self) -> bool {
        self.box_data().species_raw.is_empty()
    }
}

/// Pk1File is an alias for a single-length pk1 list with party data. This is how PKHeX saves .pk1 files, and is equivalent
/// to how the game would store party data if the maximum party size was only 1
pub type Pk1File<const STR_LEN: usize> = StoredPkmPartyList<1, STR_LEN>;

impl<const STR_LEN: usize> Pk1File<STR_LEN> {
    pub fn from_box_data(
        box_data: Pk1BoxRaw,
        trainer_name: Gen1StringRaw<STR_LEN>,
        nickname: Gen1StringRaw<STR_LEN>,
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

    pub fn empty() -> Self {
        Self {
            count: 0,
            species_indexes: [Pk1StoredSpeciesRaw::from_optional_index(None)],
            _header_end: 0,
            box_data: [Pk1BoxRaw::default()],
            party_data: [Pk1PartyRaw::default()],
            trainer_names: [Gen1StringRaw::from_bytes(&[0u8; STR_LEN])],
            nicknames: [Gen1StringRaw::from_bytes(&[0u8; STR_LEN])],
        }
    }

    pub fn ref_from_bytes(buf: &[u8]) -> Result<&Self> {
        FromBytes::ref_from_bytes(buf).or(Err(Error::buffer_size(
            match STR_LEN {
                STRING_LENGTH_JP => PK1_FILE_SIZE_JP,
                _ => PK1_FILE_SIZE_INTL,
            },
            buf.len(),
        )))
    }

    pub const fn box_data(&self) -> Pk1BoxRaw {
        self.box_data[0]
    }

    pub const fn party_data(&self) -> Pk1PartyRaw {
        self.party_data[0]
    }

    pub const fn trainer_name(&self) -> Gen1StringRaw<STR_LEN> {
        self.trainer_names[0]
    }

    pub const fn nickname(&self) -> Gen1StringRaw<STR_LEN> {
        self.nicknames[0]
    }

    pub fn is_empty_slot(&self) -> bool {
        self.box_data().species_raw.is_empty()
    }

    pub const fn drop_party_data(&self) -> SingleStoredPkm<STR_LEN> {
        SingleStoredPkm {
            count: self.count,
            species_indexes: self.species_indexes,
            _header_end: self._header_end,
            box_data: self.box_data,
            trainer_names: self.trainer_names,
            nicknames: self.nicknames,
        }
    }
}

pub type Pk1SingleListIntl = Pk1File<STRING_LENGTH_INTL>;

impl Pk1SingleListIntl {
    pub const fn into_bytes(self) -> [u8; PK1_FILE_SIZE_INTL] {
        transmute!(self)
    }

    pub const fn empty_slot() -> Self {
        transmute!([0u8; PK1_FILE_SIZE_INTL])
    }

    pub fn from_bytes_no_header(bytes: &[u8; PK1_FILE_SIZE_NO_HEADER_INTL]) -> Self {
        let mut bytes_with_header = [0u8; PK1_FILE_SIZE_INTL];
        bytes_with_header[PK1_HEADER_SIZE..].copy_from_slice(bytes);

        let mut pk1_file: Self = transmute!(bytes_with_header);
        pk1_file.refresh_header();

        pk1_file
    }

    pub fn from_bytes_possible_header(bytes: &[u8; PK1_FILE_SIZE_INTL]) -> Self {
        let pk1_file: &Self = transmute_ref!(bytes);
        if pk1_file.header_is_valid() {
            *pk1_file
        } else {
            Self::from_bytes_no_header(array_ref!(bytes, 0, PK1_FILE_SIZE_NO_HEADER_INTL))
        }
    }
}

impl PkmBytes for Pk1SingleListIntl {
    const BOX_SIZE: usize = PK1_FILE_SIZE_INTL;

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if let Some(no_header_array) = bytes.as_array::<PK1_FILE_SIZE_NO_HEADER_INTL>() {
            Ok(Self::from_bytes_no_header(no_header_array))
        } else if let Some(possible_header_array) = bytes.as_array::<PK1_FILE_SIZE_INTL>() {
            Ok(Self::from_bytes_possible_header(possible_header_array))
        } else {
            Err(Error::buffer_size_with_source(
                "Pk1SingleListIntl",
                PK1_FILE_SIZE_INTL,
                bytes.len(),
            ))
        }
    }

    fn write_box_bytes(&self, bytes: &mut [u8]) {
        let _ = self.write_to(bytes); // TODO: make this trait method fallible?
    }
}

const_assert_eq!(offset_of!(Pk1SingleListIntl, box_data), PK1_HEADER_SIZE);
const_assert_eq!(
    offset_of!(Pk1SingleListIntl, party_data),
    0x21 + PK1_HEADER_SIZE
);
const_assert_eq!(offset_of!(Pk1SingleListIntl, trainer_names), 0x2f);
const_assert_eq!(offset_of!(Pk1SingleListIntl, nicknames), 0x3a);

const_assert_eq!(size_of::<Pk1SingleListIntl>(), PK1_FILE_SIZE_INTL);

pub type Pk1SingleListJp = Pk1File<STRING_LENGTH_JP>;

impl Pk1SingleListJp {
    pub const fn into_bytes(self) -> [u8; PK1_FILE_SIZE_JP] {
        transmute!(self)
    }

    pub const fn empty_slot() -> Self {
        transmute!([0u8; PK1_FILE_SIZE_JP])
    }

    pub fn from_bytes_no_header(bytes: &[u8; PK1_FILE_SIZE_NO_HEADER_JP]) -> Self {
        let mut bytes_with_header = [0u8; PK1_FILE_SIZE_JP];
        bytes_with_header[PK1_HEADER_SIZE..].copy_from_slice(bytes);

        let mut pk1_file: Self = transmute!(bytes_with_header);
        pk1_file.refresh_header();

        pk1_file
    }

    pub fn from_bytes_possible_header(bytes: &[u8; PK1_FILE_SIZE_JP]) -> Self {
        let pk1_file: &Self = transmute_ref!(bytes);
        if pk1_file.header_is_valid() {
            *pk1_file
        } else {
            Self::from_bytes_no_header(array_ref!(bytes, 0, PK1_FILE_SIZE_NO_HEADER_JP))
        }
    }
}

impl PkmBytes for Pk1SingleListJp {
    const BOX_SIZE: usize = PK1_FILE_SIZE_JP;

    fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if let Some(no_header_array) = bytes.as_array::<PK1_FILE_SIZE_NO_HEADER_JP>() {
            Ok(Self::from_bytes_no_header(no_header_array))
        } else if let Some(possible_header_array) = bytes.as_array::<PK1_FILE_SIZE_JP>() {
            Ok(Self::from_bytes_possible_header(possible_header_array))
        } else {
            Err(Error::buffer_size_with_source(
                "Pk1SingleListJp",
                PK1_FILE_SIZE_JP,
                bytes.len(),
            ))
        }
    }

    fn write_box_bytes(&self, bytes: &mut [u8]) {
        let _ = self.write_to(bytes); // TODO: make this trait method fallible?
    }
}

const_assert_eq!(size_of::<Pk1SingleListJp>(), PK1_FILE_SIZE_JP);
