use super::{BoxIndexIntl, BoxSlotIntl};
use crate::gen1::gen1_boxes::{BoxReaderIntl, BoxWriterIntl};
use crate::gen1::gen1_save::{
    Gen1SaveBytes, crystal_intl_checksums_valid, crystal_jp_checksums_valid, gen1_checksum,
    goldsilver_intl_checksums_valid, goldsilver_jp_checksums_valid, resembles_jp_gen1_save,
};
use crate::gen1::gen1_string::Gen1StringIntl;
use crate::gen1::pk1_list::Pk1BoxListIntl;
use crate::gen1::{
    BOX_COUNT_INTL, BOX_DATA_SIZE_INTL, Pk1Complete, SAVE_SIZE_BYTES, STRING_LENGTH_INTL,
};
use crate::result::{Error, Result};
use crate::util;

use arrayref::{array_mut_ref, array_ref};
use pkm_rs_types::{BinaryGender, Language, NationalDex, OriginGame, read_u16_be};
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
    TrainerIdIntl = 0x2605,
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

impl From<SaveOffsets> for usize {
    fn from(value: SaveOffsets) -> Self {
        value as usize
    }
}

const CHECKSUM_OFFSET: usize = SaveOffsets::Checksum as usize;
const CHECKSUM_RANGE_START: usize = SaveOffsets::TrainerName as usize;
const CHECKSUM_RANGE_END: usize = CHECKSUM_OFFSET;

const BOX_COUNT_HALVED: usize = BOX_COUNT_INTL / 2;

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = Gen1SaveIntlRust))]
#[derive(Debug, Clone)]
pub struct Gen1SaveIntl {
    bytes: Gen1SaveBytes,
    pub(crate) game: Option<OriginGame>,
    language: Language,
}

impl Gen1SaveIntl {
    pub fn from_bytes(bytes: &[u8], game: Option<OriginGame>, language: Language) -> Result<Self> {
        let bytes = Gen1SaveBytes::from_bytes(bytes)?;
        let has_yellow_data =
            bytes.has_yellow_data(SaveOffsets::Starter, SaveOffsets::PikaFriendship);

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

    fn current_box_bytes(&self) -> &[u8; BOX_DATA_SIZE_INTL] {
        array_ref![
            self.bytes,
            SaveOffsets::CurrentBoxWorkingCopy as usize,
            BOX_DATA_SIZE_INTL
        ]
    }

    fn current_box_bytes_mut(&mut self) -> &mut [u8; BOX_DATA_SIZE_INTL] {
        array_mut_ref![
            self.bytes,
            SaveOffsets::CurrentBoxWorkingCopy as usize,
            BOX_DATA_SIZE_INTL
        ]
    }

    fn box_bytes(&self, index: BoxIndexIntl) -> &[u8; BOX_DATA_SIZE_INTL] {
        let offset = Self::box_data_offset(index);
        array_ref![self.bytes, offset, BOX_DATA_SIZE_INTL]
    }

    fn box_bytes_mut(&mut self, index: BoxIndexIntl) -> &mut [u8; BOX_DATA_SIZE_INTL] {
        let offset = Self::box_data_offset(index);
        array_mut_ref![self.bytes, offset, BOX_DATA_SIZE_INTL]
    }

    fn box_data_offset(index: BoxIndexIntl) -> usize {
        if index < BOX_COUNT_HALVED {
            Self::box_offset_first_half(index)
        } else {
            Self::box_offset_second_half(index)
        }
    }

    fn box_offset_first_half(index: BoxIndexIntl) -> usize {
        0x4000 + (index * BOX_DATA_SIZE_INTL)
    }

    const fn box_offset_second_half(index: BoxIndexIntl) -> usize {
        0x6000 + ((index.get() - BOX_COUNT_HALVED) * BOX_DATA_SIZE_INTL)
    }

    fn flush_current_box(&mut self) {
        if let Some(box_index) = self.current_pc_box_idx() {
            let working_copy_offset = SaveOffsets::CurrentBoxWorkingCopy as usize;
            let saved_copy_offset = Self::box_data_offset(box_index);
            self.bytes.copy_within(
                working_copy_offset..working_copy_offset + BOX_DATA_SIZE_INTL,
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

    pub(crate) fn get_box(&self, box_index: BoxIndexIntl) -> BoxReaderIntl<'_> {
        let box_bytes = if box_index.get() == self.current_box_index_raw() {
            self.current_box_bytes()
        } else {
            self.box_bytes(box_index)
        };

        BoxReaderIntl::new(
            Pk1BoxListIntl::from_bytes(box_bytes),
            self.game,
            self.language,
            self.pikachu_friendship(),
            self.trainer_id(),
        )
    }

    pub fn get_box_name(&self, box_index: BoxIndexIntl) -> String {
        format!("BOX{:2}", box_index.get() + 1)
    }

    fn get_box_mut(&mut self, box_index: BoxIndexIntl) -> BoxWriterIntl<'_> {
        let (game, language, pikachu_friendship, trainer_id) = (
            self.game,
            self.language,
            self.pikachu_friendship(),
            self.trainer_id(),
        );

        let box_bytes = if box_index.get() == self.current_box_index_raw() {
            self.current_box_bytes_mut()
        } else {
            self.box_bytes_mut(box_index)
        };

        BoxWriterIntl::new(
            Pk1BoxListIntl::from_bytes_mut(box_bytes),
            game,
            language,
            pikachu_friendship,
            trainer_id,
        )
    }

    pub fn get_mon_at(
        &self,
        box_index: BoxIndexIntl,
        box_slot: BoxSlotIntl,
    ) -> Result<Option<Pk1Complete>> {
        let pc_box = self.get_box(box_index);
        pc_box.try_load_pk1_at(box_slot)
    }

    pub fn get_mon_at_checked(&self, box_index: u8, box_slot: u8) -> Result<Option<Pk1Complete>> {
        let pc_box = self.get_box(
            BoxIndexIntl::check_bound(box_index as usize)
                .map_err(|_| Error::BoxIndex(box_index))?,
        );
        pc_box.try_load_pk1_at(
            BoxSlotIntl::check_bound(box_slot as usize).map_err(|_| Error::BoxSlot(box_slot))?,
        )
    }

    pub fn try_insert_mon_at(
        &mut self,
        box_index: BoxIndexIntl,
        box_slot: BoxSlotIntl,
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
            BoxIndexIntl::check_bound(box_index as usize)
                .map_err(|_| Error::BoxIndex(box_index))?,
            BoxSlotIntl::check_bound(box_slot as usize).map_err(|_| Error::BoxSlot(box_slot))?,
            mon,
        )
    }

    pub fn try_replace_mon_at(
        &mut self,
        box_index: BoxIndexIntl,
        box_slot: BoxSlotIntl,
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
            BoxIndexIntl::check_bound(box_index as usize)
                .map_err(|_| Error::BoxIndex(box_index))?,
            BoxSlotIntl::check_bound(box_slot as usize).map_err(|_| Error::BoxIndex(box_index))?,
            mon,
        )
    }

    pub fn remove_mon_at(&mut self, box_index: BoxIndexIntl, box_slot: BoxSlotIntl) {
        self.get_box_mut(box_index).remove_pk1_at(box_slot)
    }

    pub fn remove_mon_at_checked(&mut self, box_index: u8, box_slot: u8) -> Result<()> {
        self.remove_mon_at(
            BoxIndexIntl::check_bound(box_index as usize)
                .map_err(|_| Error::BoxIndex(box_index))?,
            BoxSlotIntl::check_bound(box_slot as usize).map_err(|_| Error::BoxIndex(box_index))?,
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

    pub const fn trainer_gender(&self) -> BinaryGender {
        BinaryGender::Male
    }

    pub fn current_box_index_raw(&self) -> usize {
        (self.bytes[SaveOffsets::CurrentBoxIndex as usize] & 0x7F) as usize
    }

    pub fn trainer_id(&self) -> u16 {
        read_u16_be!(self.bytes, SaveOffsets::TrainerIdIntl as usize)
    }

    pub fn pikachu_friendship(&self) -> u8 {
        self.bytes[SaveOffsets::PikaFriendship as usize]
    }

    pub fn starter(&self) -> Option<NationalDex> {
        self.bytes.starter(SaveOffsets::Starter)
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

    pub fn is_trainers_starter_pikachu(&self, mon: &Pk1Complete) -> bool {
        matches!(mon.national_dex, NationalDex::Pikachu | NationalDex::Raichu)
            && matches!(self.game(), Some(OriginGame::Yellow))
            && mon.trainer_id == self.trainer_id()
    }

    pub fn is_save(bytes: &[u8]) -> bool {
        bytes.len() == SAVE_SIZE_BYTES
            && !resembles_jp_gen1_save(bytes)
            && !goldsilver_jp_checksums_valid(bytes)
            && !crystal_jp_checksums_valid(bytes)
            && !goldsilver_intl_checksums_valid(bytes)
            && !crystal_intl_checksums_valid(bytes)
    }

    pub const fn includes_origin(origin: OriginGame) -> bool {
        matches!(
            origin,
            OriginGame::Red | OriginGame::BlueGreen | OriginGame::Yellow
        )
    }

    pub fn box_mon_count(&self, box_index: BoxIndexIntl) -> usize {
        let pc_box = self.get_box(box_index);
        BoxSlotIntl::all()
            .filter(|&box_slot| !pc_box.slot_is_empty(box_slot))
            .count()
    }

    pub fn pc_mon_count(&self) -> usize {
        BoxIndexIntl::all()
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
        gen1_checksum(&self.bytes[CHECKSUM_RANGE_START..CHECKSUM_RANGE_END])
    }

    pub fn refresh_checksum(&mut self) {
        self.bytes[CHECKSUM_OFFSET] = self.calculate_checksum();
    }

    pub fn stored_checksum(&self) -> u8 {
        self.bytes[CHECKSUM_OFFSET]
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
    use std::assert_matches;
    use std::path::Path;
    use std::sync::LazyLock;

    use pkm_rs_resources::lookup;
    use pkm_rs_resources::species::BaseForm;
    use pkm_rs_types::Language;

    use super::*;
    use crate::gen1::gen1_save::gen1_checksum;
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
                let Some(mon) = pc_box.try_load_pk1_at(box_slot)? else {
                    println!("box {box_index}, slot {box_slot}: EMPTY");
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
        index: usize,
        slot: usize,
        national_dex: NationalDex,
        nickname: &'static str,
        trainer_name: &'static str,
    }

    impl ExpectedMonData {
        const fn new(
            index: usize,
            slot: usize,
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

    fn assert_box(i: usize) -> BoxIndexIntl {
        BoxIndexIntl::check_bound(i).unwrap()
    }

    fn assert_slot(i: usize) -> BoxSlotIntl {
        BoxSlotIntl::check_bound(i).unwrap()
    }

    fn tangela() -> Pk1Complete {
        BLUE_SAVE
            .get_mon_at(assert_box(8), assert_slot(6))
            .expect("box 8 slot 6 is well-formed")
            .expect("blue.sav has a Tangela at box 8 slot 6")
    }

    /// Returns a clone of blue.sav with the box at the given index made current (including the working copy)
    fn save_with_current_box(index: usize) -> Gen1SaveIntl {
        let mut save = BLUE_SAVE.clone();
        let slot_offset = Gen1SaveIntl::box_data_offset(assert_box(index));
        let working = SaveOffsets::CurrentBoxWorkingCopy as usize;
        save.bytes
            .copy_within(slot_offset..slot_offset + BOX_DATA_SIZE_INTL, working);
        save.bytes[SaveOffsets::CurrentBoxIndex as usize] = index as u8;
        assert_eq!(save.current_box_index_raw(), index);
        save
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
            let mon = BLUE_SAVE.get_mon_at(box_index, box_slot)?.unwrap();

            assert_eq!(mon.national_dex, national_dex);
            assert_eq!(mon.nickname_lossy(), nickname);
            assert_eq!(mon.trainer_name_lossy(), trainer_name);
        }

        Ok(())
    }

    #[test]
    fn current_box_saves_correctly() -> TestResult<()> {
        let mut save: Gen1SaveIntl = BLUE_SAVE.clone();
        let mon = save
            .get_mon_at_checked(save.current_box_index_raw() as u8, 0)?
            .unwrap();

        assert_eq!(mon.national_dex, NationalDex::Starmie);

        save.flush_current_box();
        save.prepare_for_saving();

        let mon = save
            .get_mon_at_checked(save.current_box_index_raw() as u8, 0)?
            .unwrap();

        assert_eq!(mon.national_dex, NationalDex::Starmie);

        Ok(())
    }

    #[test]
    fn insert_prevented_for_full_box() -> TestResult<()> {
        let mut save: Gen1SaveIntl = BLUE_SAVE.clone();

        let box_index = BoxIndexIntl::zero();
        assert_matches!(
            save.try_insert_mon_at(box_index, assert_slot(8), tangela()),
            Err(Error::BoxFull(..))
        );

        Ok(())
    }

    #[test]
    fn reserialization_gives_identical() -> TestResult<()> {
        let mut save: Gen1SaveIntl = BLUE_SAVE.clone();

        save.remove_mon_at_checked(save.current_box_index_raw() as u8, 3)?;
        save.prepare_for_saving();

        let bytes = save.get_bytes_copied();
        let after = Gen1SaveIntl::from_bytes(&bytes, save.game, save.language)?;

        for box_index in BoxIndexIntl::all() {
            for box_slot in BoxSlotIntl::all() {
                assert_eq!(
                    (save
                        .get_mon_at(box_index, box_slot)?
                        .map(|s| s.species_form())),
                    (after
                        .get_mon_at(box_index, box_slot)?
                        .map(|s| s.species_form())),
                    "{} - {}",
                    box_index.get(),
                    box_slot.get()
                )
            }
        }

        Ok(())
    }

    #[test]
    fn insertion_preserves_order_no_gaps() -> TestResult<()> {
        let mut save: Gen1SaveIntl = BLUE_SAVE.clone();

        let tangela = save
            .get_mon_at(
                BoxIndexIntl::check_bound(8).unwrap(),
                BoxSlotIntl::check_bound(6).unwrap(),
            )?
            .unwrap();

        let box_index = BoxIndexIntl::check_bound(9).unwrap();

        let initial_order: Vec<_> = BoxSlotIntl::all()
            .map(|slot| {
                save.get_mon_at(box_index, slot)
                    .expect("mon at slot is well-formed")
            })
            .collect();

        save.try_insert_mon_at(box_index, BoxSlotIntl::zero(), tangela)
            .unwrap();

        assert_eq!(
            save.get_mon_at(box_index, BoxSlotIntl::zero())?
                .unwrap()
                .species_form(),
            NationalDex::Tangela.base_form()
        );

        for slot in BoxSlotIntl::all() {
            let Some(before) = initial_order[slot.to_usize()] else {
                break;
            };
            let Some(after) = save.get_mon_at(box_index, slot.next().unwrap())? else {
                break;
            };

            assert_eq!(before.species_form(), after.species_form())
        }

        Ok(())
    }

    #[test]
    fn saving_retains_current_box_changes() -> TestResult<()> {
        let mut save = save_with_current_box(9);
        let idx = assert_box(9);
        let count_before = save.box_mon_count(idx);

        // insert tangela
        save.try_insert_mon_at(idx, BoxSlotIntl::zero(), tangela())
            .unwrap();
        save.prepare_for_saving();

        // build new save out of byte output
        let reloaded = Gen1SaveIntl::from_bytes(
            &save.get_bytes_copied(),
            Some(OriginGame::BlueGreen),
            Language::English,
        )?;

        // check header count and inserted slot updates remain
        assert_eq!(reloaded.box_mon_count(idx), count_before + 1);
        assert_eq!(
            reloaded
                .get_mon_at(idx, BoxSlotIntl::zero())?
                .expect("inserted mon present after reload")
                .species_form(),
            NationalDex::Tangela.base_form()
        );

        // check current box working copy was written back
        assert!(reloaded.box_bytes(idx)[..] == reloaded.current_box_bytes()[..]);

        Ok(())
    }

    #[test]
    fn saving_refreshes_checksum() {
        let mut save = save_with_current_box(9);
        save.try_insert_mon_at(assert_box(9), BoxSlotIntl::zero(), tangela())
            .unwrap();
        save.prepare_for_saving();

        assert_eq!(
            save.bytes[CHECKSUM_OFFSET],
            gen1_checksum(&save.bytes[CHECKSUM_RANGE_START..CHECKSUM_RANGE_END])
        );
    }

    #[test]
    fn japanese_save_file_not_recognized_as_intl_jp_blue_save() {
        let path = Path::new("gen1").join("jp-blue.sav");
        let bytes = tests::save_bytes_from_file(&path).expect("jp-blue.sav exists");

        assert!(!Gen1SaveIntl::is_save(&bytes));
    }

    #[test]
    fn japanese_save_file_not_recognized_as_intl_blue_jpn_saveram() {
        let path = Path::new("gen1").join("blue-jpn.SaveRAM");
        let bytes = tests::save_bytes_from_file(&path).expect("blue-jpn.SaveRAM exists");

        assert!(!Gen1SaveIntl::is_save(&bytes));
    }

    #[test]
    fn intl_crystal_not_recognized_as_gen1_intl() {
        let path = Path::new("gen2").join("crystal-shinies.sav");
        let bytes = tests::save_bytes_from_file(&path).expect("crystal-shinies.sav");

        assert!(!Gen1SaveIntl::is_save(&bytes));
    }

    #[test]
    fn intl_save_file_recognized() {
        let path = Path::new("gen1").join("blue.sav");
        let bytes = tests::save_bytes_from_file(&path).expect("blue.sav exists");

        assert!(bytes.len() == SAVE_SIZE_BYTES);
        assert!(
            Gen1SaveIntl::from_bytes(&bytes, None, Language::None)
                .is_ok_and(|b| b.checksum_is_valid())
        );
        assert!(Gen1SaveIntl::is_save(&bytes));
    }
}
