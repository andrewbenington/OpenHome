use std::ops::{Deref, DerefMut};

use super::BoxIndexIntl;
use crate::checksum::checksum_u8;
use crate::gen1::gen1_pokemon_index::Gen1SpeciesIdx;
use crate::gen1::{BOX_COUNT_INTL, Pk1Complete, SAVE_SIZE_BYTES};
use crate::result::{Error, Result};
use crate::util;

use pkm_rs_types::{NationalDex, read_u16_le};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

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

pub const CHECKSUM_OFFSET: usize = SaveOffsets::Checksum as usize;
pub const CHECKSUM_RANGE_START: usize = SaveOffsets::TrainerName as usize;
pub const CHECKSUM_RANGE_END: usize = CHECKSUM_OFFSET;

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = Gen1SaveIntlRust))]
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

    // fn current_box_is_flushed(&self) -> bool {
    //     (self.bytes[Offsets::CurrentBoxIndex as usize] & 0x80) != 0
    // }

    pub fn get_box_name(&self, box_index: BoxIndexIntl) -> String {
        format!("BOX{:2}", box_index.get() + 1)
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

    pub const fn is_save(bytes: &[u8]) -> bool {
        bytes.len() == SAVE_SIZE_BYTES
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

    fn calculate_checksum(&self) -> u8 {
        gen1_checksum(&self.inner[CHECKSUM_RANGE_START..CHECKSUM_RANGE_END])
    }

    pub fn refresh_checksum(&mut self) {
        self.inner[CHECKSUM_OFFSET] = self.calculate_checksum();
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
