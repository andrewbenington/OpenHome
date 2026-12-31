use pkm_rs_resources::moves::{MoveDataOffsets, MoveIndex, MoveMetadata, MoveSlot, MoveSlotWithPp, MoveSlots, PpUpStorage, POLISHED_CRYSTAL_TO_GLOBAL_MOVE_BIMAPPING};
#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
use serde::Serialize;

use crate::rom_hacks::polished_crystal::utils::u2;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::wasm_bindgen;
use pkm_rs_resources::polished_crystal::polished_crystal_moves::PolishedCrystalMove;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Default, Clone, Copy, Serialize)]
pub struct MovesWithOnlyPPUp([PolishedCrystalMoveSlot; 4]);

impl MovesWithOnlyPPUp {
    
    pub fn at(&self, index : u8) -> PolishedCrystalMoveSlot {
        self.0[index as usize]
    }

    pub fn to_ohpkm_form(&self) -> MoveSlots {
        let move_slot_1 = self.at(0u8);
        let move_slot_2 = self.at(1u8);
        let move_slot_3 = self.at(2u8);
        let move_slot_4 = self.at(3u8);
        MoveSlots::new([
                MoveSlotWithPp {
                    move_index: convert_polished_slot_to_national_move(move_slot_1),
                    pp: Self::convert_to_ohpkm_pp(move_slot_1),
                    pp_ups: move_slot_1.pp_ups,
                },
                MoveSlotWithPp {
                    move_index: convert_polished_slot_to_national_move(move_slot_2),
                    pp: Self::convert_to_ohpkm_pp(move_slot_2),
                    pp_ups: move_slot_2.pp_ups,
                },
                MoveSlotWithPp {
                    move_index: convert_polished_slot_to_national_move(move_slot_3),
                    pp: Self::convert_to_ohpkm_pp(move_slot_3),
                    pp_ups: move_slot_3.pp_ups,
                },
                MoveSlotWithPp {
                    move_index: convert_polished_slot_to_national_move(move_slot_4),
                    pp: Self::convert_to_ohpkm_pp(move_slot_4),
                    pp_ups: move_slot_4.pp_ups,
                },
            ])
        }

    fn convert_to_ohpkm_pp(move_slot: PolishedCrystalMoveSlot) -> u8 {
        let polished_crystal_move_index = move_slot.get_local_game_move_index();


        let move_index = PolishedCrystalMove::from(polished_crystal_move_index);
        if (move_index == PolishedCrystalMove::None) {
            return 0u8;
        }



        let move_metadata = convert_polished_to_national_move(
            move_index);

        if (move_metadata == None) {
            return 0;
        }

        move_metadata.unwrap().pp
    }

    pub const fn new(jobs: [PolishedCrystalMoveSlot; 4]) -> Self {
        Self(jobs)
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Default, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct PolishedCrystalMoveSlot {
    pub polished_move_index: MoveSlot,
    pub pp_ups: u8,
}

fn convert_polished_to_national_move(polished_move: PolishedCrystalMove) -> Option<MoveMetadata> {

    let bi_mapping = POLISHED_CRYSTAL_TO_GLOBAL_MOVE_BIMAPPING;
    if (!POLISHED_CRYSTAL_TO_GLOBAL_MOVE_BIMAPPING.contains_left(&polished_move)) {
        return None;
    }

    let option = bi_mapping.get_by_left(&polished_move);
    if (option == None) {
        return None;
    }

    Some(**(option.unwrap()))
}

fn convert_polished_slot_to_national_move(polished_move_slot: PolishedCrystalMoveSlot) -> MoveSlot {
    let move_index = polished_move_slot.polished_move_index;

    if move_index.is_empty() ||
    PolishedCrystalMove::from(move_index.index().unwrap().to_raw()) == PolishedCrystalMove::None {
        return MoveSlot::empty();
    }

    let crystal_move = PolishedCrystalMove::from(move_index.to_raw().unwrap());
    let move_metadata = convert_polished_to_national_move(crystal_move);

    if (move_metadata == None) {
        return MoveSlot::empty();
    }

    MoveSlot::from_u16(move_metadata.unwrap().id)
}

impl PolishedCrystalMoveSlot {

    pub fn get_local_game_move_index(&self) -> u16 {
        self.polished_move_index.index().unwrap().to_raw()
    }
    
    pub const fn new(move_index: MoveSlot, pp_ups: u8) -> Self {
        Self { polished_move_index: move_index, pp_ups }
    }

    fn write_move_to_offsets<T: Into<usize> + Copy>(
        &self,
        bytes: &mut [u8],
        offsets: MoveDataOffsets<T>,
        index: usize,
    ) {
        let move_offset = offsets.moves.into() + (2 * index);

        bytes[move_offset..move_offset + 2].copy_from_slice(&self.polished_move_index.to_le_bytes());
    }

    pub fn write_to_offsets<T: Into<usize> + Copy>(
        &self,
        bytes: &mut [u8],
        offsets: MoveDataOffsets<T>,
        index: usize,
        pp_up_storage: PpUpStorage,
    ) {
        self.write_move_to_offsets(bytes, offsets, index);
        pp_up_storage.write_pp_ups(bytes, offsets, index, self.pp_ups);
    }
}

impl MovesWithOnlyPPUp {
    pub const fn from_arrays(moves: [MoveSlot; 4], pp_ups: [u8; 4]) -> Self {
        Self([
            PolishedCrystalMoveSlot::new(moves[0], pp_ups[0]),
            PolishedCrystalMoveSlot::new(moves[1], pp_ups[1]),
            PolishedCrystalMoveSlot::new(moves[2], pp_ups[2]),
            PolishedCrystalMoveSlot::new(moves[3], pp_ups[3]),
        ])
    }


    pub fn write_spans<T: Into<usize> + Copy>(
        &self,
        bytes: &mut [u8],
        offsets: MoveDataOffsets<T>,
        pp_up_storage: PpUpStorage,
    ) {
        self.0
            .iter()
            .enumerate()
            .for_each(|(i, slot)| slot.write_to_offsets(bytes, offsets,  i, pp_up_storage));
    }

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, PolishedCrystalMoveSlot> {
        self.0.iter_mut()
    }

    // returns 0, 1, 2, or 3 (or None)
    fn first_empty_index(&self) -> Option<usize> {
        self.0.iter().enumerate().find_map(|(index, slot)| {
            if slot.polished_move_index.is_empty() {
                Some(index)
            } else {
                None
            }
        })
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen]
#[allow(clippy::missing_const_for_fn)]
impl MovesWithOnlyPPUp {
    #[wasm_bindgen(getter)]
    pub fn indices(&self) -> Vec<u16> {
        self.into_iter()
            .map(|slot| u16::from(slot.polished_move_index))
            .collect()
    }

    #[wasm_bindgen(setter)]
    pub fn set_indices(&mut self, value: &[u16]) {
        self.iter_mut()
            .enumerate()
            .for_each(|(i, slot)| slot.polished_move_index = MoveSlot::from_u16(value[i]));
    }

    #[wasm_bindgen(getter)]
    pub fn pp_ups(&self) -> Vec<u8> {
        self.into_iter().map(|slot| slot.pp_ups).collect()
    }

    #[wasm_bindgen(setter)]
    pub fn set_pp_ups(&mut self, value: &[u8]) {
        self.iter_mut()
            .enumerate()
            .for_each(|(i, slot)| slot.pp_ups = value[i]);
    }
}

impl IntoIterator for MovesWithOnlyPPUp {
    type Item = PolishedCrystalMoveSlot;
    type IntoIter = std::array::IntoIter<PolishedCrystalMoveSlot, 4>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl FromIterator<PolishedCrystalMoveSlot> for MovesWithOnlyPPUp {
    fn from_iter<T: IntoIterator<Item =PolishedCrystalMoveSlot>>(iter: T) -> Self {
        let mut from_iter = iter.into_iter();
        let mut move_slots = Self::default();

        while let Some(index) = move_slots.first_empty_index()
            && let Some(slot) = from_iter.next()
        {
            move_slots.0[index] = slot;
        }

        move_slots
    }
}

impl FromIterator<Option<PolishedCrystalMoveSlot>> for MovesWithOnlyPPUp {
    fn from_iter<T: IntoIterator<Item = Option<PolishedCrystalMoveSlot>>>(iter: T) -> Self {
        let mut from_iter = iter.into_iter();
        let mut move_slots = Self::default();

        while let Some(index) = move_slots.first_empty_index()
            && let Some(slot) = from_iter.next().flatten()
        {
            move_slots.0[index] = slot
        }

        move_slots
    }
}

impl From<MoveSlots> for MovesWithOnlyPPUp {

    fn from(value: MoveSlots) -> Self {
        value.pp_ups();


        let index_0 = value.at(u2(0u8));
        let index_1 = value.at(u2(1u8));
        let index_2 = value.at(u2(2u8));
        let index_3 = value.at(u2(3u8));
        
        MovesWithOnlyPPUp::new([
            PolishedCrystalMoveSlot::new(index_0.move_index, index_0.pp_ups),
            PolishedCrystalMoveSlot::new(index_1.move_index, index_1.pp_ups),
            PolishedCrystalMoveSlot::new(index_2.move_index, index_2.pp_ups),
            PolishedCrystalMoveSlot::new(index_3.move_index, index_3.pp_ups)
        ])
    }
}

