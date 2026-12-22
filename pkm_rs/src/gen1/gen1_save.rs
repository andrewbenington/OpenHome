use std::ops::{Deref, DerefMut};

use super::BoxIndexIntl;
use crate::checksum::checksum_u8;
use crate::gen1::gen1_pokemon_index::Gen1SpeciesIdx;
use crate::gen1::{BOX_COUNT_INTL, Pk1Complete, SAVE_SIZE_BYTES};
use crate::result::{Error, Result};
use crate::util;

use pkm_rs_types::{NationalDex, read_u16_le};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u32)]
pub enum SaveOffsets {
    TrainerName = 0x2598,
    //DexCaught = 0x25A3,
    //DexSeen = 0x25B6,
    // Items = 0x25C9,
    // Money = 0x25F3,
    //Rival = 0x25F6,
    //Options = 0x2601,
    //Badges = 0x2602,
    TID16 = 0x2605,
    PikaFriendship = 0x271C,
    //PikaBeachScore = 0x2741,
    //PrinterBrightness = 0x2744,
    // PCItems = 0x27E6,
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
    CurrentBoxWorkingCopy = 0x30C0,
    Checksum = 0x3523,
}

pub const BOX_COUNT_HALVED: usize = BOX_COUNT_INTL / 2;

pub const CHECKSUM_OFFSET_INTL: usize = SaveOffsets::Checksum as usize;
pub const CHECKSUM_RANGE_START_INTL: usize = SaveOffsets::TrainerName as usize;
pub const CHECKSUM_RANGE_END_INTL: usize = CHECKSUM_OFFSET_INTL;

pub const CHECKSUM_OFFSET_JP: usize = 0x3594;
pub const CHECKSUM_RANGE_START_JP: usize = 0x2598;
pub const CHECKSUM_RANGE_END_JP: usize = 0x3594;

#[derive(Debug, Clone)]
pub struct Gen1SaveBytes {
    inner: Vec<u8>,
}

impl Gen1SaveBytes {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let byte_length = bytes.len();

        if byte_length != SAVE_SIZE_BYTES {
            return Err(Error::buffer_size_with_source(
                "gen 1 save file",
                SAVE_SIZE_BYTES,
                byte_length,
            ));
        }

        let inner = bytes.to_vec();
        Ok(Self { inner })
    }

    pub fn get_bytes_copied(&self) -> Vec<u8> {
        self.inner.clone()
    }

    pub fn current_box_index_raw(&self) -> usize {
        (self.inner[SaveOffsets::CurrentBoxIndex as usize] & 0x7F) as usize
    }

    pub fn trainer_id(&self) -> u16 {
        read_u16_le!(self.inner, SaveOffsets::TID16 as usize)
    }

    pub fn pikachu_friendship(&self) -> u8 {
        self.inner[SaveOffsets::PikaFriendship as usize]
    }

    pub fn starter(&self) -> Option<NationalDex> {
        let starter_raw = self.inner[SaveOffsets::Starter as usize];
        let species = Gen1SpeciesIdx::from_byte(starter_raw)?;
        Some(species.into_ndex())
    }

    pub fn has_yellow_data(&self) -> bool {
        self.starter() == Some(NationalDex::Pikachu) || self.pikachu_friendship() > 0
    }

    pub fn current_pc_box_idx(&self) -> Option<BoxIndexIntl> {
        BoxIndexIntl::check_bound(self.current_box_index_raw()).ok()
    }

    pub fn display_tid(&self) -> String {
        util::five_digit_trainer_id_padded(self.trainer_id())
    }

    #[cfg(feature = "wasm")]
    pub fn convert_ohpkm(
        &self,
        ohpkm: crate::ohpkm::OhpkmV2,
        strategy: crate::convert_strategy::ConvertStrategy,
    ) -> Result<Pk1Complete> {
        use crate::ohpkm::OhpkmConvert;
        Pk1Complete::from_ohpkm(&ohpkm, strategy)
    }
}

impl Deref for Gen1SaveBytes {
    type Target = Vec<u8>;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl DerefMut for Gen1SaveBytes {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

pub fn gen1_checksum(bytes: &[u8]) -> u8 {
    !checksum_u8(bytes)
}

const G1_JP_CHECKSUM_START: usize = 0x2598;
const G1_JP_CHECKSUM_END: usize = 0x3594;
pub const G1_JP_CHECKSUM_OFFSET: usize = 0x3594;

pub fn gen1_jp_checksum(bytes: &[u8]) -> u8 {
    gen1_checksum(&bytes[G1_JP_CHECKSUM_START..G1_JP_CHECKSUM_END])
}

pub fn gen1_jp_checksum_is_valid(bytes: &[u8]) -> bool {
    gen1_jp_checksum(bytes) == bytes[G1_JP_CHECKSUM_OFFSET]
}

const G1_JP_PARTY_OFFSET: usize = 0x2ed5;

// A Japanese Gen 1 save must have a valid main checksum AND a plausible party
// list. The second condition guards against degenerate checksum collisions:
// an international save whose Japanese checksum region is mostly zeroes can
// accidentally "validate" (complement of a 0xFF sum against a 0x00 byte).
pub fn resembles_jp_gen1_save(bytes: &[u8]) -> bool {
    let party_count_valid = match bytes[G1_JP_PARTY_OFFSET] {
        0 | 7.. => false,
        6 => true,
        party_count => bytes[G1_JP_PARTY_OFFSET + 1 + party_count as usize] == 0xff,
    };
    party_count_valid && gen1_jp_checksum_is_valid(bytes)
}

// gen 2 checksums used for save detection. included in the gen1 module until gen 2 is ported to rust.
const G2_JP_CHECKSUM_START: usize = 0x2009;
const G2_JP_CHECKSUM_END_GS: usize = 0x2c8b; // inclusive
const G2_JP_CHECKSUM_END_CRYSTAL: usize = 0x2ae2; // inclusive
const G2_JP_CHECKSUM_OFFSET_1: usize = 0x2d0d;
const G2_JP_CHECKSUM_OFFSET_2: usize = 0x7f0d;

fn gen2_jp_checksum(bytes: &[u8], range_end_inclusive: usize) -> u16 {
    bytes[G2_JP_CHECKSUM_START..=range_end_inclusive]
        .iter()
        .fold(0u16, |sum, &b| sum.wrapping_add(u16::from(b)))
}

fn gen2_jp_checksums_valid(bytes: &[u8], range_end_inclusive: usize) -> bool {
    let checksum = gen2_jp_checksum(bytes, range_end_inclusive);

    let stored1 = read_u16_le!(bytes, G2_JP_CHECKSUM_OFFSET_1);
    let stored2 = read_u16_le!(bytes, G2_JP_CHECKSUM_OFFSET_2);

    checksum == stored1 && checksum == stored2
}

pub(crate) fn goldsilver_jp_checksums_valid(bytes: &[u8]) -> bool {
    gen2_jp_checksums_valid(bytes, G2_JP_CHECKSUM_END_GS)
}

pub(crate) fn crystal_jp_checksums_valid(bytes: &[u8]) -> bool {
    gen2_jp_checksums_valid(bytes, G2_JP_CHECKSUM_END_CRYSTAL)
}

const GS_INTL_CHECKSUM_1_START: usize = 0x2009;
const GS_INTL_CHECKSUM_1_END: usize = 0x2d68;
const GS_INTL_CHECKSUM_1_OFFSET: usize = 0x2d69;
const GS_INTL_CHECKSUM_2_OFFSET: usize = 0x7e6d;

pub fn goldsilver_intl_checksum_1(bytes: &[u8]) -> u8 {
    checksum_u8(&bytes[GS_INTL_CHECKSUM_1_START..=GS_INTL_CHECKSUM_1_END])
}

pub fn goldsilver_intl_checksum_2(bytes: &[u8]) -> u8 {
    checksum_u8(&bytes[0x15c7..=0x17ec])
        .wrapping_add(checksum_u8(&bytes[0x3d96..=0x3f3f]))
        .wrapping_add(checksum_u8(&bytes[0x0c6b..=0x10e7]))
        .wrapping_add(checksum_u8(&bytes[0x7e39..=0x7e6c]))
        .wrapping_add(checksum_u8(&bytes[0x10e8..=0x15c6]))
}

pub fn goldsilver_intl_checksums_valid(bytes: &[u8]) -> bool {
    goldsilver_intl_checksum_1(bytes) == bytes[GS_INTL_CHECKSUM_1_OFFSET]
        && goldsilver_intl_checksum_2(bytes) == bytes[GS_INTL_CHECKSUM_2_OFFSET]
}

const CRYSTAL_INTL_CHECKSUM_1_START: usize = 0x2009;
const CRYSTAL_INTL_CHECKSUM_1_END: usize = 0x2b82;
const CRYSTAL_INTL_CHECKSUM_1_OFFSET: usize = 0x2d0d;
const CRYSTAL_INTL_CHECKSUM_2_START: usize = 0x1209;
const CRYSTAL_INTL_CHECKSUM_2_END: usize = 0x1d82;
const CRYSTAL_INTL_CHECKSUM_2_OFFSET: usize = 0x1f0d;

pub fn crystal_intl_checksum_1(bytes: &[u8]) -> u8 {
    checksum_u8(&bytes[CRYSTAL_INTL_CHECKSUM_1_START..=CRYSTAL_INTL_CHECKSUM_1_END])
}

pub fn crystal_intl_checksum_2(bytes: &[u8]) -> u8 {
    checksum_u8(&bytes[CRYSTAL_INTL_CHECKSUM_2_START..=CRYSTAL_INTL_CHECKSUM_2_END])
}

pub fn crystal_intl_checksums_valid(bytes: &[u8]) -> bool {
    crystal_intl_checksum_1(bytes) == bytes[CRYSTAL_INTL_CHECKSUM_1_OFFSET]
        && crystal_intl_checksum_2(bytes) == bytes[CRYSTAL_INTL_CHECKSUM_2_OFFSET]
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::gen1::gen1_save::gen1_jp_checksum;
    use crate::tests;

    #[test]
    fn gen1_jp_checksum_valid() {
        let path = Path::new("gen1").join("jp-blue.sav");
        let bytes = tests::save_bytes_from_file(&path).expect("jp-blue.sav exists");

        assert_eq!(gen1_jp_checksum(&bytes), bytes[G1_JP_CHECKSUM_OFFSET]);
        assert!(gen1_jp_checksum_is_valid(&bytes))
    }

    #[test]
    fn intl_goldsilver_checksums_valid() {
        let path = Path::new("gen2").join("gold.sav");
        let bytes = tests::save_bytes_from_file(&path).expect("gold.sav from bytes");

        assert!(goldsilver_intl_checksums_valid(&bytes));
    }

    #[test]
    fn intl_crystal_checksums_valid() {
        let path = Path::new("gen2").join("crystal-shinies.sav");
        let bytes = tests::save_bytes_from_file(&path).expect("crystal-shinies.sav");

        assert!(crystal_intl_checksums_valid(&bytes));
    }

    #[test]
    fn jp_crystal_checksums_valid() {
        let path = Path::new("gen2").join("jp-crystal.sav");
        let bytes = tests::save_bytes_from_file(&path).expect("jp-crystal.sav");

        assert!(crystal_jp_checksums_valid(&bytes));
    }
}
