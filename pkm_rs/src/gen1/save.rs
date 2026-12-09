use super::{
    BOX_COLS_INTL, BOX_COUNT_INTL, BOX_ROWS_INTL, BOX_SIZE_INTL, BOX_SLOTS_INTL, BoxIndexIntl,
    BoxSlotIntl, Pk1Intl,
};
use crate::encryption;
use crate::log;
use crate::result::{Error, Result};
use crate::traits::{PkmBytes, SaveData};
use crate::util;

use arrayref::array_ref;
use pkm_rs_types::BinaryGender;
use pkm_rs_types::OriginGame;
use pkm_rs_types::read_u16_le;

use serde::Serialize;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

const SAVE_SIZE_BYTES: usize = 0x8000;
const BOX_DATA_SIZE_INTL: usize = (((11 * 2) + 33 + 1) * BOX_SLOTS_INTL as usize) + 2; // 0x462

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u32)]
enum IntlOffsets {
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

const OT_OFFSET: usize = 0x2598;

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = Gen1SaveIntlRust))]
#[derive(Serialize, Debug)]
pub struct Gen1SaveIntl {
    #[serde(skip_serializing)]
    bytes: [u8; SAVE_SIZE_BYTES],
    byte_length: usize,
}

impl Gen1SaveIntl {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        let byte_length = bytes.len();

        if byte_length != SAVE_SIZE_BYTES {
            return Err(Error::buffer_size_with_source(
                "gen 1 save file",
                SAVE_SIZE_BYTES,
                byte_length,
            ));
        }

        let copied_bytes = array_ref![bytes, 0, SAVE_SIZE_BYTES].clone();

        Ok(Self {
            bytes: copied_bytes,
            byte_length,
        })
    }

    fn get_pc_data(&self) -> Vec<Gen1BoxIntl> {
        Gen1BoxIntl::from_bytes(self.bytes.as_array::<SAVE_SIZE_BYTES>().unwrap())
    }

    fn get_box(&self, box_index: BoxIndexIntl) -> Gen1BoxIntl {
        self.get_pc_data()[box_index.to_usize()].clone()
    }

    fn copy_mon_bytes_raw(
        &self,
        box_index: BoxIndexIntl,
        box_slot: BoxSlotIntl,
    ) -> [u8; BOX_SIZE_INTL] {
        self.get_box(box_index).mon_bytes_copied(box_slot)
    }

    //fn get_mon_at(
    //    &self,
    //    box_index: BoxIndexIntl,
    //    box_slot: BoxSlotIntl,
    //) -> Result<Option<Pk1Intl>> {
    //    let pc_data = self.get_pc_data();
    //}

    //pub fn trainer_name(&self) {}

    pub fn trainer_id(&self) -> u16 {
        read_u16_le!(self.bytes, IntlOffsets::TID16 as usize)
    }

    pub const fn trainer_gender(&self) -> BinaryGender {
        BinaryGender::Male
    }

    pub fn is_yellow(&self) -> bool {
        let starter = self.bytes[IntlOffsets::Starter as usize];
        if starter != 0 {
            return starter == 0x54; // Pikachu
        }
        self.bytes[IntlOffsets::PikaFriendship as usize] != 0 // initial Pikachu friendship is nonzero
    }

    fn current_pc_box_idx(&self) -> usize {
        if self.bytes[IntlOffsets::CurrentBoxIndex as usize] >= super::BOX_COUNT_INTL {
            0
        } else {
            self.bytes[IntlOffsets::CurrentBoxIndex as usize].into()
        }
    }

    const fn is_save(bytes: &[u8]) -> bool {
        bytes.len() == SAVE_SIZE_BYTES
    }

    fn display_tid(&self) -> String {
        util::five_digit_trainer_id_padded(self.trainer_id())
    }

    const fn includes_origin(origin: OriginGame) -> bool {
        matches!(
            origin,
            OriginGame::Red | OriginGame::BlueGreen | OriginGame::Yellow
        )
    }
}

#[cfg(feature = "wasm")]
#[cfg_attr(feature = "wasm", wasm_bindgen(js_class = Gen1SaveIntlRust))]
impl Gen1SaveIntl {
    #[wasm_bindgen(js_name = fromBytes)]
    pub fn from_bytes_wasm(bytes: Box<[u8]>) -> Result<Self> {
        Self::from_bytes(&bytes)
    }

    #[wasm_bindgen(js_name = isValidSave)]
    pub fn is_valid_save_wasm(bytes: &[u8]) -> bool {
        Self::is_save(bytes)
    }

    #[wasm_bindgen(getter = displayId)]
    pub fn display_tid_wasm(&self) -> String {
        self.display_tid()
    }

    //pub fn trainer_name_wasm(&self) -> String

    #[wasm_bindgen(getter = trainerId)]
    pub fn trainer_id_wasm(&self) -> u16 {
        self.trainer_id()
    }

    #[wasm_bindgen(getter = trainerGender)]
    pub fn trainer_gender_wasm(&self) -> u16 {
        self.trainer_gender() as u16
    }

    #[wasm_bindgen(getter = MAX_BOX_COUNT)]
    pub fn max_box_count_wasm() -> u8 {
        BOX_COUNT_INTL
    }

    #[wasm_bindgen(getter = BOX_ROWS)]
    pub fn box_rows_wasm() -> u8 {
        BOX_ROWS_INTL
    }

    #[wasm_bindgen(getter = BOX_COLS)]
    pub fn box_cols_wasm() -> u8 {
        BOX_COLS_INTL
    }

    #[wasm_bindgen(getter = SLOTS_PER_BOX)]
    pub fn box_size() -> u8 {
        BOX_SLOTS_INTL
    }

    #[wasm_bindgen(getter = currentPcBoxIdx)]
    pub fn current_pc_box_idx_wasm(&self) -> usize {
        self.current_pc_box_idx()
    }

    #[wasm_bindgen(getter = isYellow)]
    pub fn is_yellow_wasm(&self) -> bool {
        self.is_yellow()
    }

    #[wasm_bindgen(js_name = includesOrigin)]
    pub fn includes_origin_wasm(origin: OriginGame) -> bool {
        Self::includes_origin(origin)
    }

    #[wasm_bindgen(js_name = fileIsSave)]
    pub fn file_is_save_wasm(bytes: &[u8]) -> bool {
        Self::is_save(bytes)
    }
}

#[derive(Clone)]
pub struct Gen1BoxIntl {
    pub box_index: BoxIndexIntl,
    pub bytes: Vec<u8>,
}

impl Gen1BoxIntl {
    pub fn from_bytes(bytes: &[u8; SAVE_SIZE_BYTES]) -> Vec<Self> {
        let mut vec: Vec<Self> = vec![];

        let current_box_index_raw = bytes[IntlOffsets::CurrentBoxIndex as usize];
        let current_box_index = current_box_index_raw & 0x7F;
        if (current_box_index_raw & 0x80) != 0 {
            // current box has flushed to storage at least once; box contents are trustworthy
            for i in 0..BOX_COUNT_INTL {
                if i == current_box_index_raw {
                    continue; // current box data is loaded outside of the loop
                }
                let offset = Self::get_raw_box_data_offset(i);
                vec.push(Self {
                    box_index: BoxIndexIntl::check_bound(i).expect("index is bounded"),
                    bytes: array_ref![bytes, offset, BOX_DATA_SIZE_INTL].to_vec(),
                });
            }
            if current_box_index < BOX_COUNT_INTL {
                let current_index = current_box_index as usize;
                vec.push(Self {
                    box_index: BoxIndexIntl::check_bound(current_box_index)
                        .expect("index is bounded"),
                    bytes: array_ref![bytes, current_index, BOX_DATA_SIZE_INTL].to_vec(),
                });
            }
        }

        vec
    }

    const fn get_raw_box_data_offset(index: u8) -> usize {
        if index < BOX_COUNT_INTL / 2 {
            return 0x4000 + (index * BOX_DATA_SIZE_INTL as u8) as usize;
        }
        0x6000 + ((index - (BOX_COUNT_INTL / 2)) * BOX_DATA_SIZE_INTL as u8) as usize
    }

    fn get_mon_bytes_raw(&self, box_slot: BoxSlotIntl) -> &[u8; BOX_SIZE_INTL] {
        let byte_offset = box_slot.to_usize();

        array_ref![self.bytes, byte_offset, BOX_SIZE_INTL]
    }

    fn mon_bytes_copied(&self, box_slot: BoxSlotIntl) -> [u8; BOX_SIZE_INTL] {
        self.get_mon_bytes_raw(box_slot).clone()
    }
}
