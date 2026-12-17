use std::mem::offset_of;

use super::BoxSlot;
use crate::gen1::gen1_pokemon_index::Pk1StoredSpeciesRaw;
use crate::gen1::pk1_buffer::{Pk1BoxRaw, Pk1PartyRaw};
use crate::gen1::pk1_stored::Pk1StoredRaw;
use crate::gen1::{BOX_DATA_SIZE_INTL, PK1_FILE_SIZE_INTL, STRING_LENGTH_INTL};
use crate::result::StdResult;
use crate::strings::Gen1String;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
use static_assertions::const_assert_eq;
use zerocopy::{
    FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned, transmute, transmute_mut,
    transmute_ref,
};

pub const LIST_HEADER_END: u8 = 0xFF;

#[derive(Debug, Clone, Copy, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct Pk1BoxListRaw<const SLOTS: usize, const STR_LEN: usize> {
    pub count: u8,
    pub species_indexes: [Pk1StoredSpeciesRaw; SLOTS],
    pub _header_end: u8, // seems to always be 0xff
    pub box_data: [Pk1BoxRaw; SLOTS],
    pub trainer_names: [Gen1String<STR_LEN>; SLOTS],
    pub nicknames: [Gen1String<STR_LEN>; SLOTS],
}

#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("the box is full")]
pub struct BoxFull;

impl<const MAX_SLOT: usize, const STR_LEN: usize> Pk1BoxListRaw<MAX_SLOT, STR_LEN> {
    pub(crate) const fn slot_is_empty(&self, box_slot: BoxSlot<MAX_SLOT>) -> bool {
        self.box_data[box_slot.to_usize()].is_empty_slot()
    }

    pub fn is_full(&self) -> bool {
        for slot in BoxSlot::<MAX_SLOT>::all() {
            if self.box_data[slot.to_usize()].is_empty_slot() {
                return false;
            }
        }

        true
    }

    pub fn refresh_header(&mut self) {
        let box_data = self.box_data;
        self.count = box_data.iter().filter(|slot| !slot.is_empty_slot()).count() as u8;

        for i in 0..MAX_SLOT {
            self.species_indexes[i] = box_data[i].species_raw.into();
        }

        self._header_end = LIST_HEADER_END;
    }

    #[cfg(test)]
    fn species_indexes_raw(&self) -> Vec<Option<u8>> {
        self.species_indexes
            .into_iter()
            .map(Pk1StoredSpeciesRaw::parse)
            .map(|idx| idx.map(|idx| idx.to_u8()))
            .collect()
    }
}

impl<const MAX_SLOT: usize> Pk1BoxListRaw<MAX_SLOT, STRING_LENGTH_INTL> {
    pub(crate) const fn new(bytes: &[u8; BOX_DATA_SIZE_INTL]) -> &Self {
        transmute_ref!(bytes)
    }

    pub(crate) fn new_mut(bytes: &mut [u8; BOX_DATA_SIZE_INTL]) -> &mut Self {
        transmute_mut!(bytes)
    }

    pub(crate) fn get_pk1_at(&self, box_slot: BoxSlot<MAX_SLOT>) -> Pk1StoredRaw {
        let box_data: Pk1BoxRaw = self.box_data[box_slot.to_usize()];
        let trainer_name = self.trainer_names[box_slot.to_usize()];
        let nickname = self.nicknames[box_slot.to_usize()];
        Pk1StoredRaw::from_box_data(box_data, trainer_name, nickname)
    }

    fn set_pk1_at(&mut self, box_slot: BoxSlot<MAX_SLOT>, mon: &Pk1StoredRaw) {
        self.box_data[box_slot.to_usize()] = mon.box_data();
        self.trainer_names[box_slot.to_usize()] = mon.trainer_name();
        self.nicknames[box_slot.to_usize()] = mon.nickname();
        self.refresh_header();
    }

    pub fn replace_pk1_at(
        &mut self,
        box_slot: BoxSlot<MAX_SLOT>,
        mon: &Pk1StoredRaw,
    ) -> Pk1StoredRaw {
        let replaced = self.get_pk1_at(box_slot);
        self.set_pk1_at(box_slot, mon);
        self.condense_list();
        replaced
    }

    fn clear_slot(&mut self, box_slot: BoxSlot<MAX_SLOT>) -> Pk1StoredRaw {
        let replaced = self.get_pk1_at(box_slot);
        self.set_pk1_at(box_slot, &transmute!([0u8; PK1_FILE_SIZE_INTL]));
        replaced
    }

    pub fn condense_list(&mut self) {
        let mut next_empty = BoxSlot::zero();

        'outer: loop {
            while !self.slot_is_empty(next_empty) {
                match next_empty.next() {
                    Some(next) => next_empty = next,
                    None => break 'outer,
                }
            }

            let Some(mut full_slot_search) = next_empty.next() else {
                break 'outer;
            };

            while self.slot_is_empty(full_slot_search) {
                match full_slot_search.next() {
                    Some(next) => full_slot_search = next,
                    None => break 'outer,
                }
            }

            self.set_pk1_at(next_empty, &self.get_pk1_at(full_slot_search));
            self.clear_slot(full_slot_search);
        }

        self.refresh_header();
    }

    pub fn insert_pk1_at(
        &mut self,
        box_slot: BoxSlot<MAX_SLOT>,
        mon: &Pk1StoredRaw,
    ) -> StdResult<(), BoxFull> {
        if self.is_full() {
            return Err(BoxFull);
        }

        self.condense_list();

        let mut next = self.replace_pk1_at(box_slot, mon);

        for slot in BoxSlot::all_from(&box_slot).skip(1) {
            if next.is_empty_slot() {
                return Ok(());
            };
            next = self.replace_pk1_at(slot, &next);
        }

        Ok(())
    }

    pub fn remove_mon_at(&mut self, box_slot: BoxSlot<MAX_SLOT>) -> Pk1StoredRaw {
        let removed = self.clear_slot(box_slot);
        self.condense_list();
        removed
    }
}

#[cfg(feature = "randomize")]
impl<const SLOTS: usize, const STR_LEN: usize> Randomize for Pk1BoxListRaw<SLOTS, STR_LEN> {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        let mut list = Self {
            count: Default::default(),
            species_indexes: [Pk1StoredSpeciesRaw::from_optional_index(None); SLOTS],
            _header_end: LIST_HEADER_END,
            box_data: Randomize::randomized(rng),
            trainer_names: [Gen1String::from_bytes(&[0u8; STR_LEN]); SLOTS],
            nicknames: [Gen1String::from_bytes(&[0u8; STR_LEN]); SLOTS],
        };

        for i in 0..SLOTS {
            list.trainer_names[i] = Gen1String::randomized(rng);
            list.nicknames[i] = Gen1String::randomized(rng);
        }

        list.refresh_header();

        list
    }
}

#[derive(Debug, Clone, Copy, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct Pk1PartyListRaw<const SLOTS: usize, const STR_LEN: usize> {
    pub(crate) count: u8,
    pub(crate) species_indexes: [Pk1StoredSpeciesRaw; SLOTS],
    pub(crate) _header_end: u8, // seems to always be 0xff
    pub box_data: [Pk1BoxRaw; SLOTS],
    pub party_data: [Pk1PartyRaw; SLOTS],
    pub trainer_names: [Gen1String; SLOTS],
    pub nicknames: [Gen1String; SLOTS],
}

impl<const SLOTS: usize, const STR_LEN: usize> Pk1PartyListRaw<SLOTS, STR_LEN> {
    pub fn refresh_header(&mut self) {
        self.count = 0;
        for slot in 0..SLOTS {
            let box_data = self.box_data[slot];
            if !box_data.is_empty_slot() {
                self.count += 1;
            }
            self.species_indexes[slot] = Pk1StoredSpeciesRaw::from(box_data.species_raw)
        }
    }

    pub const fn header_is_valid(&self) -> bool {
        self._header_end == LIST_HEADER_END
    }
}

const_assert_eq!(offset_of!(Pk1BoxRaw, evs), 0x11);

#[cfg(test)]
mod tests {

    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use super::*;
    use crate::gen1::{BOX_SLOTS_INTL, STRING_LENGTH_INTL};
    use crate::tests::TestResult;

    use pkm_rs_types::randomize::Randomize;

    #[test]
    fn box_compresses() -> TestResult<()> {
        for seed in 0..=10 {
            let mut slots = Pk1BoxListRaw::<BOX_SLOTS_INTL, STRING_LENGTH_INTL>::randomized(
                &mut StdRng::seed_from_u64(seed),
            );

            let species_idxs_before: Vec<_> = slots
                .species_indexes_raw()
                .iter()
                .filter_map(|v| *v)
                .collect();

            slots.condense_list();
            slots.refresh_header();

            let species_idxs_after: Vec<_> = slots
                .species_indexes_raw()
                .iter()
                .filter_map(|v| *v)
                .collect();

            assert_eq!(&species_idxs_before, &species_idxs_after);
        }

        Ok(())
    }
}
