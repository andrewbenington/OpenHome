use crate::gen1::gen1_boxes::{BoxReaderJp, BoxWriterJp};
use crate::gen1::gen1_save::{
    Gen1SaveBytes, crystal_intl_checksums_valid, crystal_jp_checksums_valid, gen1_checksum,
    goldsilver_intl_checksums_valid, goldsilver_jp_checksums_valid, resembles_jp_gen1_save,
};
use crate::gen1::pk1_list::Pk1BoxListJp;
use crate::gen1::{
    BOX_COUNT_JP, BOX_DATA_SIZE_JP, BoxIndexJp, BoxSlotJp, Gen1StringJp, Pk1Complete,
    SAVE_SIZE_BYTES, STRING_LENGTH_JP,
};
use crate::result::{Error, Result};
use crate::util;

use arrayref::{array_mut_ref, array_ref};
use pkm_rs_types::{BinaryGender, NationalDex, OriginGame};
use zerocopy::transmute_ref;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(u32)]
enum SaveOffsets {
    TrainerName = 0x2598,
    //DexCaught = 0x25A3,
    //DexSeen = 0x25B6,
    // Items = 0x25C9,
    // Money = 0x25F3,
    //Rival = 0x25F6,
    //Options = 0x2601,
    //Badges = 0x2602,
    TrainerId = 0x25fb,
    PikaFriendship = 0x2712,
    //PikaBeachScore = 0x2741,
    //PrinterBrightness = 0x2744,
    // PCItems = 0x27E6,
    CurrentBoxIndex = 0x2842,
    //HallOfFameCount = 0x284E,
    //Coin = 0x2850,
    //ObjectSpawnFlags = 0x2852,
    //EventWork = 0x289C,
    Starter = 0x29C3,
    //EventFlag = 0x29F3,
    //PlayTime = 0x2CED,
    //Daycare = 0x2CF4,
    //Party = 0x2F2C,
    CurrentBoxWorkingCopy = 0x302d,
    Checksum = 0x3594,
}

impl From<SaveOffsets> for usize {
    fn from(value: SaveOffsets) -> Self {
        value as usize
    }
}

pub const CHECKSUM_OFFSET_JP: usize = SaveOffsets::Checksum as usize;
pub const CHECKSUM_RANGE_START_JP: usize = 0x2598;
pub const CHECKSUM_RANGE_END_JP: usize = 0x3594;

const BOX_COUNT_HALVED: usize = BOX_COUNT_JP / 2;

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = Gen1SaveJpRust))]
#[derive(Debug, Clone)]
pub struct Gen1SaveJp {
    bytes: Gen1SaveBytes,
    pub(crate) game: Option<OriginGame>,
}

impl Gen1SaveJp {
    pub fn from_bytes(bytes: &[u8], game: Option<OriginGame>) -> Result<Self> {
        let bytes = Gen1SaveBytes::from_bytes(bytes)?;
        let has_yellow_data =
            bytes.has_yellow_data(SaveOffsets::Starter, SaveOffsets::PikaFriendship);

        // use game if specified, then yellow if yellow data present, otherwise no game
        Ok(Self {
            bytes,
            game: game.or(has_yellow_data.then_some(OriginGame::Yellow)),
        })
    }

    pub fn get_bytes_copied(&self) -> Vec<u8> {
        self.bytes.get_bytes_copied()
    }

    pub const fn game(&self) -> Option<OriginGame> {
        self.game
    }

    pub fn current_box_index_raw(&self) -> usize {
        self.bytes
            .current_box_index_raw(SaveOffsets::CurrentBoxIndex)
    }

    fn current_box_bytes(&self) -> &[u8; BOX_DATA_SIZE_JP] {
        array_ref![
            self.bytes,
            SaveOffsets::CurrentBoxWorkingCopy as usize,
            BOX_DATA_SIZE_JP
        ]
    }

    fn current_box_bytes_mut(&mut self) -> &mut [u8; BOX_DATA_SIZE_JP] {
        array_mut_ref![
            self.bytes,
            SaveOffsets::CurrentBoxWorkingCopy as usize,
            BOX_DATA_SIZE_JP
        ]
    }

    fn box_bytes(&self, index: BoxIndexJp) -> &[u8; BOX_DATA_SIZE_JP] {
        let offset = Self::box_data_offset(index);
        array_ref![self.bytes, offset, BOX_DATA_SIZE_JP]
    }

    fn box_bytes_mut(&mut self, index: BoxIndexJp) -> &mut [u8; BOX_DATA_SIZE_JP] {
        let offset = Self::box_data_offset(index);
        array_mut_ref![self.bytes, offset, BOX_DATA_SIZE_JP]
    }

    fn box_data_offset(index: BoxIndexJp) -> usize {
        if index < BOX_COUNT_HALVED {
            Self::box_offset_first_half(index)
        } else {
            Self::box_offset_second_half(index)
        }
    }

    fn box_offset_first_half(index: BoxIndexJp) -> usize {
        0x4000 + (index * BOX_DATA_SIZE_JP)
    }

    const fn box_offset_second_half(index: BoxIndexJp) -> usize {
        0x6000 + ((index.get() - BOX_COUNT_HALVED) * BOX_DATA_SIZE_JP)
    }

    fn flush_current_box(&mut self) {
        if let Some(box_index) = self.current_pc_box_idx() {
            let working_copy_offset = SaveOffsets::CurrentBoxWorkingCopy as usize;
            let saved_copy_offset = Self::box_data_offset(box_index);
            self.bytes.copy_within(
                working_copy_offset..working_copy_offset + BOX_DATA_SIZE_JP,
                saved_copy_offset,
            );
            self.set_current_box_flushed(true);
        }
    }

    // fn current_box_is_flushed(&self) -> bool {
    //     (self.bytes[Offsets::CurrentBoxIndex as usize] & 0x80) != 0
    // }

    fn set_current_box_flushed(&mut self, value: bool) {
        util::set_flag(
            &mut self.bytes,
            SaveOffsets::CurrentBoxIndex as usize,
            7,
            value,
        );
    }

    pub(crate) fn get_box(&self, box_index: BoxIndexJp) -> BoxReaderJp<'_> {
        let box_bytes = if box_index.get() == self.current_box_index_raw() {
            self.current_box_bytes()
        } else {
            self.box_bytes(box_index)
        };

        BoxReaderJp::new(
            Pk1BoxListJp::from_bytes(box_bytes),
            self.game,
            self.pikachu_friendship(),
            self.trainer_id(),
        )
    }

    pub fn get_box_name(&self, box_index: BoxIndexJp) -> String {
        format!("BOX{:2}", box_index.get() + 1)
    }

    fn get_box_mut(&mut self, box_index: BoxIndexJp) -> BoxWriterJp<'_> {
        let (game, pikachu_friendship, trainer_id) =
            (self.game, self.pikachu_friendship(), self.trainer_id());

        let box_bytes = if box_index.get() == self.current_box_index_raw() {
            self.current_box_bytes_mut()
        } else {
            self.box_bytes_mut(box_index)
        };

        BoxWriterJp::new(
            Pk1BoxListJp::from_bytes_mut(box_bytes),
            game,
            pikachu_friendship,
            trainer_id,
        )
    }

    pub fn get_mon_at(
        &self,
        box_index: BoxIndexJp,
        box_slot: BoxSlotJp,
    ) -> Result<Option<Pk1Complete>> {
        let pc_box = self.get_box(box_index);
        pc_box.try_load_pk1_at(box_slot)
    }

    pub fn get_mon_at_checked(&self, box_index: u8, box_slot: u8) -> Result<Option<Pk1Complete>> {
        let pc_box = self.get_box(
            BoxIndexJp::check_bound(box_index as usize).map_err(|_| Error::BoxIndex(box_index))?,
        );
        pc_box.try_load_pk1_at(
            BoxSlotJp::check_bound(box_slot as usize).map_err(|_| Error::BoxSlot(box_slot))?,
        )
    }

    pub fn try_insert_mon_at(
        &mut self,
        box_index: BoxIndexJp,
        box_slot: BoxSlotJp,
        mon: Pk1Complete,
    ) -> Result<()> {
        self.get_box_mut(box_index).insert_pk1_at(box_slot, &mon)
    }

    pub fn try_insert_mon_at_checked(
        &mut self,
        box_index: u8,
        box_slot: u8,
        mon: Pk1Complete,
    ) -> Result<()> {
        self.try_insert_mon_at(
            BoxIndexJp::check_bound(box_index as usize).map_err(|_| Error::BoxIndex(box_index))?,
            BoxSlotJp::check_bound(box_slot as usize).map_err(|_| Error::BoxSlot(box_slot))?,
            mon,
        )
    }

    pub fn try_replace_mon_at(
        &mut self,
        box_index: BoxIndexJp,
        box_slot: BoxSlotJp,
        mon: Pk1Complete,
    ) -> Result<Option<Pk1Complete>> {
        self.get_box_mut(box_index).replace_pk1_at(box_slot, &mon)
    }

    pub fn try_replace_mon_at_checked(
        &mut self,
        box_index: u8,
        box_slot: u8,
        mon: Pk1Complete,
    ) -> Result<Option<Pk1Complete>> {
        self.try_replace_mon_at(
            BoxIndexJp::check_bound(box_index as usize).map_err(|_| Error::BoxIndex(box_index))?,
            BoxSlotJp::check_bound(box_slot as usize).map_err(|_| Error::BoxIndex(box_index))?,
            mon,
        )
    }

    pub fn remove_mon_at(&mut self, box_index: BoxIndexJp, box_slot: BoxSlotJp) {
        self.get_box_mut(box_index).remove_pk1_at(box_slot)
    }

    pub fn remove_mon_at_checked(&mut self, box_index: u8, box_slot: u8) -> Result<()> {
        self.remove_mon_at(
            BoxIndexJp::check_bound(box_index as usize).map_err(|_| Error::BoxIndex(box_index))?,
            BoxSlotJp::check_bound(box_slot as usize).map_err(|_| Error::BoxIndex(box_index))?,
        );

        Ok(())
    }

    fn trainer_name_raw(&self) -> &[u8; STRING_LENGTH_JP] {
        transmute_ref!(array_ref![
            self.bytes,
            SaveOffsets::TrainerName as usize,
            STRING_LENGTH_JP
        ])
    }

    pub fn trainer_name(&self) -> Gen1StringJp {
        Gen1StringJp::new(*self.trainer_name_raw())
    }

    pub fn trainer_id(&self) -> u16 {
        self.bytes.trainer_id(SaveOffsets::TrainerId)
    }

    pub const fn trainer_gender(&self) -> BinaryGender {
        BinaryGender::Male
    }

    pub fn pikachu_friendship(&self) -> u8 {
        self.bytes.pikachu_friendship(SaveOffsets::PikaFriendship)
    }

    pub fn starter(&self) -> Option<NationalDex> {
        self.bytes.starter(SaveOffsets::Starter)
    }

    pub fn has_yellow_data(&self) -> bool {
        self.bytes
            .has_yellow_data(SaveOffsets::Starter, SaveOffsets::PikaFriendship)
    }

    pub fn is_trainers_starter_pikachu(&self, mon: &Pk1Complete) -> bool {
        matches!(mon.national_dex, NationalDex::Pikachu | NationalDex::Raichu)
            && matches!(self.game(), Some(OriginGame::Yellow))
            && mon.trainer_id == self.trainer_id()
    }

    pub fn current_pc_box_idx(&self) -> Option<BoxIndexJp> {
        BoxIndexJp::check_bound(self.current_box_index_raw()).ok()
    }

    pub fn is_save(bytes: &[u8]) -> bool {
        bytes.len() == SAVE_SIZE_BYTES
            && resembles_jp_gen1_save(bytes)
            && !goldsilver_jp_checksums_valid(bytes)
            && !crystal_jp_checksums_valid(bytes)
            && !goldsilver_intl_checksums_valid(bytes)
            && !crystal_intl_checksums_valid(bytes)
    }

    pub fn display_tid(&self) -> String {
        self.bytes.display_tid(SaveOffsets::TrainerId)
    }

    pub const fn includes_origin(origin: OriginGame) -> bool {
        matches!(
            origin,
            OriginGame::Red | OriginGame::BlueGreen | OriginGame::BlueJpn | OriginGame::Yellow
        )
    }

    pub fn box_mon_count(&self, box_index: BoxIndexJp) -> usize {
        let pc_box = self.get_box(box_index);
        BoxSlotJp::all()
            .filter(|&box_slot| !pc_box.slot_is_empty(box_slot))
            .count()
    }

    pub fn pc_mon_count(&self) -> usize {
        BoxIndexJp::all()
            .map(|box_index| self.box_mon_count(box_index))
            .sum()
    }

    #[cfg(feature = "wasm")]
    pub fn convert_ohpkm(
        &self,
        ohpkm: crate::ohpkm::OhpkmV2,
        strategy: crate::convert_strategy::ConvertStrategy,
    ) -> Result<Pk1Complete> {
        self.bytes.convert_ohpkm(ohpkm, strategy)
    }

    fn calculate_checksum(&self) -> u8 {
        gen1_checksum(&self.bytes[CHECKSUM_RANGE_START_JP..CHECKSUM_RANGE_END_JP])
    }

    pub fn refresh_checksum(&mut self) {
        self.bytes[CHECKSUM_OFFSET_JP] = self.calculate_checksum();
    }

    pub fn stored_checksum(&self) -> u8 {
        self.bytes[CHECKSUM_OFFSET_JP]
    }

    pub fn checksum_is_valid(&self) -> bool {
        self.calculate_checksum() == self.stored_checksum()
    }

    pub fn prepare_for_saving(&mut self) {
        self.flush_current_box();
        self.refresh_checksum();
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::gen1::gen1_save::{gen1_jp_checksum, gen1_jp_checksum_is_valid};
    use crate::tests::{self, TestResult};

    #[test]
    fn all_pkm_well_formed_blue() -> TestResult<()> {
        let path = Path::new("gen1").join("blue-jpn.SaveRAM");
        let bytes = tests::save_bytes_from_file(&path).expect("blue-jpn.SaveRAM exists");
        let save = Gen1SaveJp::from_bytes(&bytes, Some(OriginGame::BlueJpn))
            .expect("blue-jpn.SaveRAM is well formed");

        assert_eq!(gen1_jp_checksum(&bytes), bytes[CHECKSUM_OFFSET_JP]);
        assert!(gen1_jp_checksum_is_valid(&bytes));

        for box_index in BoxIndexJp::all() {
            for box_slot in BoxSlotJp::all() {
                save.get_mon_at(box_index, box_slot)?;
            }
        }

        Ok(())
    }

    #[test]
    fn all_pkm_well_formed_yellow() -> TestResult<()> {
        let path = Path::new("gen1").join("yellow-jpn.sav");
        let bytes = tests::save_bytes_from_file(&path).expect("yellow-jpn.sav exists");
        let save = Gen1SaveJp::from_bytes(&bytes, Some(OriginGame::BlueJpn))
            .expect("yellow-jpn.sav is well formed");

        assert_eq!(gen1_jp_checksum(&bytes), bytes[CHECKSUM_OFFSET_JP]);
        assert!(gen1_jp_checksum_is_valid(&bytes));

        for box_index in BoxIndexJp::all() {
            for box_slot in BoxSlotJp::all() {
                save.get_mon_at(box_index, box_slot).map_err(|e| {
                    Error::Other(format!(
                        "malformed mon at box {}/ slot {}: {e}",
                        box_index.get(),
                        box_slot.get()
                    ))
                })?;
            }
        }

        Ok(())
    }
}
