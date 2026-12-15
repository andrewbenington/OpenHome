use std::mem::offset_of;

use super::BoxSlotIntl;
#[cfg(feature = "randomize")]
use crate::gen1::STRING_LENGTH_INTL;
use crate::gen1::gen1_pokemon_index::Pk1StoredSpeciesRaw;
use crate::gen1::pk1_buffer::{Pk1IntlBoxRaw, Pk1IntlPartyRaw};
use crate::gen1::pk1_stored::Pk1StoredRaw;
use crate::gen1::{BOX_DATA_SIZE_INTL, PK1_FILE_SIZE};
use crate::result::StdResult;
use crate::strings::Gen1StringIntl;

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
pub struct Pk1BoxListRaw<const SLOTS: usize, const PKM_SIZE: usize> {
    count: u8,
    species_indexes: [Pk1StoredSpeciesRaw; SLOTS],
    _header_end: u8, // seems to always be 0xff
    pub pkm_box_data: [Pk1IntlBoxRaw; SLOTS],
    pub trainer_names: [Gen1StringIntl; SLOTS],
    pub nicknames: [Gen1StringIntl; SLOTS],
}

#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("the box is full")]
pub struct BoxFull;

impl<const SLOTS: usize, const PKM_SIZE: usize> Pk1BoxListRaw<SLOTS, PKM_SIZE> {
    pub(crate) const fn new(bytes: &[u8; BOX_DATA_SIZE_INTL]) -> &Self {
        transmute_ref!(bytes)
    }

    pub(crate) fn new_mut(bytes: &mut [u8; BOX_DATA_SIZE_INTL]) -> &mut Self {
        transmute_mut!(bytes)
    }

    pub(crate) const fn slot_is_empty(&self, box_slot: BoxSlotIntl) -> bool {
        self.pkm_box_data[box_slot.to_usize()].is_empty_slot()
    }

    pub(crate) fn get_pk1_at(&self, box_slot: BoxSlotIntl) -> Pk1StoredRaw {
        let box_data: Pk1IntlBoxRaw = self.pkm_box_data[box_slot.to_usize()];
        let trainer_name = self.trainer_names[box_slot.to_usize()];
        let nickname = self.nicknames[box_slot.to_usize()];
        Pk1StoredRaw::from_box_data(box_data, trainer_name, nickname)
    }

    fn set_pk1_at(&mut self, box_slot: BoxSlotIntl, mon: &Pk1StoredRaw) {
        self.pkm_box_data[box_slot.to_usize()] = mon.box_data();
        self.trainer_names[box_slot.to_usize()] = mon.trainer_name();
        self.nicknames[box_slot.to_usize()] = mon.nickname();
        self.refresh_header();
    }

    pub fn replace_pk1_at(&mut self, box_slot: BoxSlotIntl, mon: &Pk1StoredRaw) -> Pk1StoredRaw {
        let replaced = self.get_pk1_at(box_slot);
        self.set_pk1_at(box_slot, mon);
        self.condense_list();
        replaced
    }

    fn clear_slot(&mut self, box_slot: BoxSlotIntl) -> Pk1StoredRaw {
        let replaced = self.get_pk1_at(box_slot);
        self.set_pk1_at(box_slot, &transmute!([0u8; PK1_FILE_SIZE]));
        replaced
    }

    pub fn is_full(&self) -> bool {
        for slot in BoxSlotIntl::all() {
            if self.pkm_box_data[slot.to_usize()].is_empty_slot() {
                return false;
            }
        }

        true
    }

    pub fn insert_pk1_at(
        &mut self,
        box_slot: BoxSlotIntl,
        mon: &Pk1StoredRaw,
    ) -> StdResult<(), BoxFull> {
        if self.is_full() {
            return Err(BoxFull);
        }

        self.condense_list();

        let mut next = self.replace_pk1_at(box_slot, mon);

        for slot in BoxSlotIntl::all_from(&box_slot).skip(1) {
            if next.is_empty_slot() {
                return Ok(());
            };
            next = self.replace_pk1_at(slot, &next);
        }

        Ok(())
    }

    pub fn remove_mon_at(&mut self, box_slot: BoxSlotIntl) -> Pk1StoredRaw {
        let removed = self.clear_slot(box_slot);
        self.condense_list();
        removed
    }

    pub fn condense_list(&mut self) {
        let mut next_empty = BoxSlotIntl::zero();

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

    pub fn refresh_header(&mut self) {
        let box_data = self.pkm_box_data;
        self.count = box_data.iter().filter(|slot| !slot.is_empty_slot()).count() as u8;

        for i in 0..SLOTS {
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

#[cfg(feature = "randomize")]
impl<const SLOTS: usize, const PKM_SIZE: usize> Randomize for Pk1BoxListRaw<SLOTS, PKM_SIZE> {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        let mut list = Self {
            count: Default::default(),
            species_indexes: [Pk1StoredSpeciesRaw::from_optional_index(None); SLOTS],
            _header_end: LIST_HEADER_END,
            pkm_box_data: Randomize::randomized(rng),
            trainer_names: [Gen1StringIntl::from_bytes(&[0u8; STRING_LENGTH_INTL]); SLOTS],
            nicknames: [Gen1StringIntl::from_bytes(&[0u8; STRING_LENGTH_INTL]); SLOTS],
        };

        for i in 0..SLOTS {
            list.trainer_names[i] = Gen1StringIntl::randomized(rng);
            list.nicknames[i] = Gen1StringIntl::randomized(rng);
        }

        list.refresh_header();

        list
    }
}

#[derive(Debug, Clone, Copy, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct Pk1PartyListRaw<const SLOTS: usize, const PKM_SIZE: usize> {
    pub(crate) count: u8,
    pub(crate) species_indexes: [Pk1StoredSpeciesRaw; SLOTS],
    pub(crate) _header_end: u8, // seems to always be 0xff
    pub box_data: [Pk1IntlBoxRaw; SLOTS],
    pub party_data: [Pk1IntlPartyRaw; SLOTS],
    pub trainer_names: [Gen1StringIntl; SLOTS],
    pub nicknames: [Gen1StringIntl; SLOTS],
}

impl<const SLOTS: usize, const PKM_SIZE: usize> Pk1PartyListRaw<SLOTS, PKM_SIZE> {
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

const_assert_eq!(offset_of!(Pk1IntlBoxRaw, evs), 0x11);

#[cfg(test)]
mod tests {

    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use super::*;
    use crate::gen1::{BOX_SLOTS_INTL, PK1_BOXDATA_SIZE_INTL};
    use crate::tests::TestResult;

    use pkm_rs_types::randomize::Randomize;

    #[test]
    fn box_compresses() -> TestResult<()> {
        for seed in 0..=10 {
            let mut slots = Pk1BoxListRaw::<BOX_SLOTS_INTL, PK1_BOXDATA_SIZE_INTL>::randomized(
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

    #[test]
    fn removal_leaves_no_gap() -> TestResult<()> {
        for seed in 0..=0 {
            let mut slots = loop {
                let mut slots = Pk1BoxListRaw::<BOX_SLOTS_INTL, PK1_BOXDATA_SIZE_INTL>::randomized(
                    &mut StdRng::seed_from_u64(seed),
                );
                slots.condense_list(); // now all empty slots should be after all pokemon
                slots.refresh_header();

                if slots.count >= 3 {
                    break slots;
                }
            }; // should be a randomized box with at least 3 mons, with a correct header and properly condensed

            let species_idxs_before: Vec<_> = slots
                .species_indexes_raw()
                .iter()
                .map(|o| match o {
                    Some(v) => v.to_string(),
                    None => "[X]".to_owned(),
                })
                .collect();

            dbg!(&species_idxs_before);
            slots.condense_list();
            dbg!(&species_idxs_before);

            slots.clear_slot(BoxSlotIntl::check_bound(2).unwrap());

            let species_idxs_after: Vec<_> = slots
                .species_indexes_raw()
                .iter()
                .map(|o| match o {
                    Some(v) => v.to_string(),
                    None => "[X]".to_owned(),
                })
                .collect();

            dbg!(&species_idxs_after);

            // assert_eq!(&species_idxs_before, &species_idxs_after);
        }

        Ok(())
    }
}
