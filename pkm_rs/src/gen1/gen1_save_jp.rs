use crate::gen1::gen1_boxes::{BoxReaderJp, BoxWriterJp};
use crate::gen1::gen1_save::{
    BOX_COUNT_HALVED, CHECKSUM_OFFSET_JP, CHECKSUM_RANGE_END_JP, CHECKSUM_RANGE_START_JP,
    Gen1SaveBytes, SaveOffsets, crystal_jp_checksums_valid, gen1_checksum,
    gen2_jp_goldsilver_checksums_valid,
};
use crate::gen1::gen1_string::Gen1StringIntl;
use crate::gen1::pk1_list::Pk1BoxListJp;
use crate::gen1::{
    BOX_DATA_SIZE_JP, BoxIndexJp, BoxSlotJp, Pk1Complete, SAVE_SIZE_BYTES, STRING_LENGTH_INTL,
};
use crate::result::{Error, Result};
use crate::util;

use arrayref::{array_mut_ref, array_ref};
use pkm_rs_types::{BinaryGender, Language, NationalDex, OriginGame};
use zerocopy::transmute_ref;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = Gen1SaveJpRust))]
#[derive(Debug, Clone)]
pub struct Gen1SaveJp {
    bytes: Gen1SaveBytes,
    game: Option<OriginGame>,
    language: Language,
}

impl Gen1SaveJp {
    pub fn from_bytes(bytes: &[u8], game: Option<OriginGame>, language: Language) -> Result<Self> {
        let bytes = Gen1SaveBytes::from_bytes(bytes)?;
        let has_yellow_data = bytes.has_yellow_data();

        // use game if specified, then yellow if yellow data present, otherwise no game
        Ok(Self {
            bytes,
            game: game.or(has_yellow_data.then_some(OriginGame::Yellow)),
            language,
        })
    }

    pub fn get_bytes_copied(&self) -> Vec<u8> {
        self.bytes.get_bytes_copied()
    }

    pub const fn game(&self) -> Option<OriginGame> {
        self.game
    }

    pub const fn language(&self) -> Language {
        self.language
    }

    pub fn current_box_index_raw(&self) -> usize {
        self.bytes.current_box_index_raw()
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

    fn trainer_name_raw(&self) -> &[u8; STRING_LENGTH_INTL] {
        transmute_ref!(array_ref![
            self.bytes,
            SaveOffsets::TrainerName as usize,
            STRING_LENGTH_INTL
        ])
    }

    pub fn trainer_name(&self) -> Gen1StringIntl {
        Gen1StringIntl::new(*self.trainer_name_raw())
    }

    pub fn trainer_id(&self) -> u16 {
        self.bytes.trainer_id()
    }

    pub const fn trainer_gender(&self) -> BinaryGender {
        BinaryGender::Male
    }

    pub fn pikachu_friendship(&self) -> u8 {
        self.bytes.pikachu_friendship()
    }

    pub fn starter(&self) -> Option<NationalDex> {
        self.bytes.starter()
    }

    pub fn has_yellow_data(&self) -> bool {
        self.bytes.has_yellow_data()
    }

    pub fn is_trainers_starter_pikachu(&self, mon: &Pk1Complete) -> bool {
        matches!(mon.national_dex, NationalDex::Pikachu | NationalDex::Raichu)
            && matches!(self.game(), Some(OriginGame::Yellow))
            && mon.trainer_id == self.trainer_id()
    }

    pub fn current_pc_box_idx(&self) -> Option<BoxIndexJp> {
        self.bytes.current_pc_box_idx()
    }

    pub fn is_save(bytes: &[u8]) -> bool {
        bytes.len() == SAVE_SIZE_BYTES
            && Self::from_bytes(bytes, None, Language::None).is_ok_and(|b| b.checksum_is_valid())
            && !gen2_jp_goldsilver_checksums_valid(bytes)
            && !crystal_jp_checksums_valid(bytes)
    }

    pub fn display_tid(&self) -> String {
        self.bytes.display_tid()
    }

    pub const fn includes_origin(origin: OriginGame) -> bool {
        matches!(
            origin,
            OriginGame::Red | OriginGame::BlueGreen | OriginGame::Yellow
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
