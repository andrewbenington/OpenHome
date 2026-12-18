use std::mem::offset_of;

use super::BoxSlot;
use crate::gen1::gen1_pokemon_index::Pk1StoredSpeciesRaw;
use crate::gen1::pk1_buffer::{Pk1BoxRaw, Pk1PartyRaw};
use crate::gen1::{BOX_DATA_SIZE_INTL, BOX_SLOTS_INTL, STRING_LENGTH_INTL, STRING_LENGTH_JP};
use crate::result::StdResult;
use crate::strings::Gen1String;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
use static_assertions::const_assert_eq;
use zerocopy::{
    FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned, transmute_mut, transmute_ref,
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

pub type Pk1BoxListIntl = Pk1BoxListRaw<BOX_SLOTS_INTL, STRING_LENGTH_INTL>;

#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("the box is full")]
pub struct BoxFull;

impl<const SLOTS: usize, const STR_LEN: usize> Pk1BoxListRaw<SLOTS, STR_LEN> {
    pub(crate) const fn slot_is_empty(&self, box_slot: usize) -> bool {
        self.box_data[box_slot].is_empty_slot()
    }

    pub fn is_full(&self) -> bool {
        for slot in 0..SLOTS {
            if self.box_data[slot].is_empty_slot() {
                return false;
            }
        }

        true
    }

    pub fn refresh_header(&mut self) {
        let box_data = self.box_data;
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

    pub(crate) fn get_pk1_at(&self, box_slot: usize) -> Pk1SingleBoxList<STR_LEN> {
        let box_data: Pk1BoxRaw = self.box_data[box_slot];
        let trainer_name = self.trainer_names[box_slot];
        let nickname = self.nicknames[box_slot];
        Pk1SingleBoxList::from_box_data(box_data, trainer_name, nickname)
    }

    fn set_pk1_at(&mut self, box_slot: usize, mon: &Pk1SingleBoxList<STR_LEN>) {
        self.box_data[box_slot] = mon.box_data();
        self.trainer_names[box_slot] = mon.trainer_name();
        self.nicknames[box_slot] = mon.nickname();
        self.refresh_header();
    }

    pub fn replace_pk1_at(
        &mut self,
        box_slot: usize,
        mon: &Pk1SingleBoxList<STR_LEN>,
    ) -> Pk1SingleBoxList<STR_LEN> {
        let replaced = self.get_pk1_at(box_slot);
        self.set_pk1_at(box_slot, mon);
        self.condense_list();
        replaced
    }

    fn clear_slot(&mut self, box_slot: usize) -> Pk1SingleBoxList<STR_LEN> {
        let replaced = self.get_pk1_at(box_slot);
        self.set_pk1_at(box_slot, &Pk1SingleBoxList::empty());
        replaced
    }

    pub fn condense_list(&mut self) {
        let mut next_empty: usize = 0;

        'outer: loop {
            while !self.slot_is_empty(next_empty) {
                next_empty += 1;
                if next_empty >= SLOTS {
                    break 'outer;
                }
            }

            let mut full_slot_search = next_empty + 1;
            if full_slot_search >= SLOTS {
                break 'outer;
            };

            while self.slot_is_empty(full_slot_search) {
                full_slot_search += 1;
                if full_slot_search >= SLOTS {
                    break 'outer;
                }
            }

            self.set_pk1_at(next_empty, &self.get_pk1_at(full_slot_search));
            self.clear_slot(full_slot_search);
        }

        self.refresh_header();
    }

    pub fn insert_pk1_at(
        &mut self,
        box_slot: usize,
        mon: &Pk1SingleBoxList<STR_LEN>,
    ) -> StdResult<(), BoxFull> {
        if self.is_full() {
            return Err(BoxFull);
        }

        self.condense_list();

        let mut next = self.replace_pk1_at(box_slot, mon);
        let following_slot = box_slot + 1;

        if following_slot < SLOTS {
            for slot in following_slot..SLOTS {
                if next.is_empty_slot() {
                    return Ok(());
                };
                next = self.replace_pk1_at(slot, &next);
            }
        }

        Ok(())
    }

    pub fn remove_mon_at(&mut self, box_slot: usize) -> Pk1SingleBoxList<STR_LEN> {
        let removed = self.clear_slot(box_slot);
        self.condense_list();
        removed
    }
}

impl Pk1BoxListRaw<BOX_SLOTS_INTL, STRING_LENGTH_INTL> {
    pub(crate) const fn from_bytes_intl(bytes: &[u8; BOX_DATA_SIZE_INTL]) -> &Self {
        transmute_ref!(bytes)
    }

    pub(crate) fn from_bytes_intl_mut(bytes: &mut [u8; BOX_DATA_SIZE_INTL]) -> &mut Self {
        transmute_mut!(bytes)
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

pub type Pk1SingleBoxList<const STR_LEN: usize> = Pk1BoxListRaw<1, STR_LEN>;
pub type Pk1SingleBoxListIntl = Pk1SingleBoxList<STRING_LENGTH_INTL>;
pub type Pk1SingleBoxListJp = Pk1SingleBoxList<STRING_LENGTH_JP>;

impl<const STR_LEN: usize> Pk1SingleBoxList<STR_LEN> {
    pub fn from_box_data(
        box_data: Pk1BoxRaw,
        trainer_name: Gen1String<STR_LEN>,
        nickname: Gen1String<STR_LEN>,
    ) -> Self {
        Self {
            count: 1,
            species_indexes: [Pk1StoredSpeciesRaw::from(box_data.species_raw)],
            _header_end: LIST_HEADER_END,
            box_data: [box_data],
            trainer_names: [trainer_name],
            nicknames: [nickname],
        }
    }

    pub fn empty() -> Self {
        Self {
            count: 0,
            species_indexes: [Pk1StoredSpeciesRaw::from_optional_index(None)],
            _header_end: 0,
            box_data: [Pk1BoxRaw::default()],
            trainer_names: [Gen1String::from_bytes(&[0u8; STR_LEN])],
            nicknames: [Gen1String::from_bytes(&[0u8; STR_LEN])],
        }
    }

    pub const fn box_data(&self) -> Pk1BoxRaw {
        self.box_data[0]
    }

    pub const fn trainer_name(&self) -> Gen1String<STR_LEN> {
        self.trainer_names[0]
    }

    pub const fn nickname(&self) -> Gen1String<STR_LEN> {
        self.nicknames[0]
    }

    pub const fn is_empty_slot(&self) -> bool {
        self.box_data().species_raw.is_empty()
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
    pub trainer_names: [Gen1String<STR_LEN>; SLOTS],
    pub nicknames: [Gen1String<STR_LEN>; SLOTS],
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
