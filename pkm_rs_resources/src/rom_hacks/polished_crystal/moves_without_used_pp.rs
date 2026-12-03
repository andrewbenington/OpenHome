

use crate::moves::{MoveDataOffsets, MoveSlot, MoveSlotWithPp, MoveSlots, PpUpStorage};
use arbitrary_int::u2;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
use serde::Serialize;
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Default, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct MoveSlotWithoutUsedPp {
    pub move_index: MoveSlot,
    pub pp_ups: u8,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Debug, Default, Clone, Copy, Serialize)]
pub struct MoveSlotsWithoutUsedPp([MoveSlotWithoutUsedPp; 4]);

impl MoveSlotsWithoutUsedPp {
    pub fn to_ohpkm_form(&self) -> MoveSlots {
        let move_slot_1 = self.at(0u8);
        let move_slot_2 = self.at(1u8);
        let move_slot_3 = self.at(2u8);
        let move_slot_4 = self.at(3u8);
        MoveSlots::new([
                MoveSlotWithPp {
                    move_index: move_slot_1.move_index,
                    pp: Self::convert_to_ohpkm_pp(move_slot_1), // todo! Calculate power points since it's not stored in Polished Crystal
                    pp_ups: move_slot_1.pp_ups,
                },
                MoveSlotWithPp {
                    move_index: move_slot_2.move_index,
                    pp: Self::convert_to_ohpkm_pp(move_slot_2), // todo! Calculate power points since it's not stored in Polished Crystal
                    pp_ups: move_slot_2.pp_ups,
                },
                MoveSlotWithPp {
                    move_index: move_slot_3.move_index,
                    pp: Self::convert_to_ohpkm_pp(move_slot_3), // todo! Calculate power points since it's not stored in Polished Crystal
                    pp_ups: move_slot_3.pp_ups,
                },
                MoveSlotWithPp {
                    move_index: move_slot_4.move_index,
                    pp: Self::convert_to_ohpkm_pp(move_slot_4), // todo! Calculate power points since it's not stored in Polished Crystal
                    pp_ups: move_slot_4.pp_ups,
                },
            ])
        }

    fn convert_to_ohpkm_pp(move_slot_1: MoveSlotWithoutUsedPp) -> u8 {
        PolishedCrystalMove::try_from(move_slot_1.move_index).get_int("polishedPP")
    }

    pub const fn new(jobs: [MoveSlotWithoutUsedPp; 4]) -> Self {
        Self(jobs)
    }
}

impl MoveSlotWithoutUsedPp {
    pub const fn new(move_index: MoveSlot, pp_ups: u8) -> Self {
        Self { move_index, pp_ups }
    }

    fn write_move_to_offsets<T: Into<usize> + Copy>(
        &self,
        bytes: &mut [u8],
        offsets: MoveDataOffsets<T>,
        index: usize,
    ) {
        let move_offset = offsets.moves.into() + (2 * index);

        bytes[move_offset..move_offset + 2].copy_from_slice(&self.move_index.to_le_bytes());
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

impl MoveSlotsWithoutUsedPp {
    pub const fn from_arrays(moves: [MoveSlot; 4], pp_ups: [u8; 4]) -> Self {
        Self([
            MoveSlotWithoutUsedPp::new(moves[0], pp_ups[0]),
            MoveSlotWithoutUsedPp::new(moves[1], pp_ups[1]),
            MoveSlotWithoutUsedPp::new(moves[2], pp_ups[2]),
            MoveSlotWithoutUsedPp::new(moves[3], pp_ups[3]),
        ])
    }

    pub fn at(&self, index: u8) -> MoveSlotWithoutUsedPp {
        self.0[usize::from(index)]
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

    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, MoveSlotWithoutUsedPp> {
        self.0.iter_mut()
    }

    // returns 0, 1, 2, or 3 (or None)
    fn first_empty_index(&self) -> Option<usize> {
        self.0.iter().enumerate().find_map(|(index, slot)| {
            if slot.move_index.is_empty() {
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
impl MoveSlotsWithoutUsedPp {
    #[wasm_bindgen(getter)]
    pub fn indices(&self) -> Vec<u16> {
        self.into_iter()
            .map(|slot| u16::from(slot.move_index))
            .collect()
    }

    #[wasm_bindgen(setter)]
    pub fn set_indices(&mut self, value: &[u16]) {
        self.iter_mut()
            .enumerate()
            .for_each(|(i, slot)| slot.move_index = MoveSlot::from_u16(value[i]));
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

impl IntoIterator for MoveSlotsWithoutUsedPp {
    type Item = MoveSlotWithoutUsedPp;
    type IntoIter = std::array::IntoIter<MoveSlotWithoutUsedPp, 4>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl FromIterator<MoveSlotWithoutUsedPp> for MoveSlotsWithoutUsedPp {
    fn from_iter<T: IntoIterator<Item = MoveSlotWithoutUsedPp>>(iter: T) -> Self {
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

impl FromIterator<Option<MoveSlotWithoutUsedPp>> for MoveSlotsWithoutUsedPp {
    fn from_iter<T: IntoIterator<Item = Option<MoveSlotWithoutUsedPp>>>(iter: T) -> Self {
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
