use crate::gen1::gen1_pokemon_index::Pk1StoredSpeciesRaw;
use crate::gen1::gen1_string::Gen1StringRaw;
use crate::gen1::pk1_buffer::{Pk1BoxRaw, Pk1PartyRaw};
use crate::gen1::pk1_stored::SingleStoredPkm;
#[cfg(feature = "wasm")]
use crate::gen1::{
    BOX_DATA_SIZE_INTL, BOX_DATA_SIZE_JP, BOX_SLOTS_INTL, BOX_SLOTS_JP, STRING_LENGTH_INTL,
    STRING_LENGTH_JP,
};
use crate::result::StdResult;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

#[cfg(feature = "wasm")]
use zerocopy::{transmute_mut, transmute_ref};

pub const LIST_HEADER_END: u8 = 0xFF;

#[derive(Debug, Clone, Copy, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct StoredPkmBoxList<const SLOTS: usize, const STR_LEN: usize> {
    pub count: u8,
    pub species_indexes: [Pk1StoredSpeciesRaw; SLOTS],
    pub _header_end: u8, // seems to always be 0xff
    pub box_data: [Pk1BoxRaw; SLOTS],
    pub trainer_names: [Gen1StringRaw<STR_LEN>; SLOTS],
    pub nicknames: [Gen1StringRaw<STR_LEN>; SLOTS],
}

#[cfg(feature = "wasm")]
pub type Pk1BoxListIntl = StoredPkmBoxList<BOX_SLOTS_INTL, STRING_LENGTH_INTL>;
#[cfg(feature = "wasm")]
pub type Pk1BoxListJp = StoredPkmBoxList<BOX_SLOTS_JP, STRING_LENGTH_JP>;

#[derive(Debug, Clone, Copy, thiserror::Error)]
#[error("the box is full")]
pub struct BoxFull;

impl<const SLOTS: usize, const STR_LEN: usize> StoredPkmBoxList<SLOTS, STR_LEN> {
    pub(crate) fn slot_is_empty(&self, box_slot: usize) -> bool {
        self.count as usize <= box_slot || self.box_data[box_slot].is_empty_slot()
    }

    #[allow(
        clippy::needless_range_loop,
        reason = "box_data is unaligned, so an iterator of references is not allowed"
    )]
    pub fn is_full(&self) -> bool {
        for slot in 0..SLOTS {
            if self.box_data[slot].is_empty_slot() {
                return false;
            }
        }

        true
    }

    #[allow(
        clippy::needless_range_loop,
        reason = "box_data is unaligned, so an iterator of references is not allowed"
    )]
    pub fn refresh_header(&mut self) {
        let box_data = self.box_data;
        let mut count = 0;

        for mon in box_data.iter().filter(|slot| !slot.is_empty_slot()) {
            self.species_indexes[count] = mon.species_raw.into();
            count += 1;
        }

        for i in count..SLOTS {
            self.species_indexes[i] = Pk1StoredSpeciesRaw::terminator()
        }

        self.count = count as u8;
        self._header_end = LIST_HEADER_END;
    }

    #[cfg(feature = "wasm")]
    #[cfg(test)]
    fn species_indexes_raw(&self) -> Vec<Option<u8>> {
        self.species_indexes
            .into_iter()
            .map(Pk1StoredSpeciesRaw::parse)
            .map(|idx| idx.map(|idx| idx.to_u8()))
            .collect()
    }

    pub(crate) fn get_pk1_at(&self, box_slot: usize) -> SingleStoredPkm<STR_LEN> {
        let box_data: Pk1BoxRaw = self.box_data[box_slot];
        let trainer_name = self.trainer_names[box_slot];
        let nickname = self.nicknames[box_slot];
        SingleStoredPkm::from_box_data(box_data, trainer_name, nickname)
    }

    fn set_pk1_at(&mut self, box_slot: usize, mon: &SingleStoredPkm<STR_LEN>) {
        self.box_data[box_slot] = mon.box_data();
        self.trainer_names[box_slot] = mon.trainer_name();
        self.nicknames[box_slot] = mon.nickname();
        self.refresh_header();
    }

    pub fn replace_pk1_at(
        &mut self,
        box_slot: usize,
        mon: &SingleStoredPkm<STR_LEN>,
    ) -> SingleStoredPkm<STR_LEN> {
        let replaced = self.get_pk1_at(box_slot);
        self.set_pk1_at(box_slot, mon);
        self.condense_list();
        replaced
    }

    fn clear_slot(&mut self, box_slot: usize) -> SingleStoredPkm<STR_LEN> {
        let replaced = self.get_pk1_at(box_slot);
        self.set_pk1_at(box_slot, &SingleStoredPkm::empty());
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
        mon: &SingleStoredPkm<STR_LEN>,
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

    pub fn remove_mon_at(&mut self, box_slot: usize) -> SingleStoredPkm<STR_LEN> {
        let removed = self.clear_slot(box_slot);
        self.condense_list();
        removed
    }
}

#[cfg(feature = "wasm")]
impl Pk1BoxListIntl {
    pub(crate) const fn from_bytes(bytes: &[u8; BOX_DATA_SIZE_INTL]) -> &Self {
        transmute_ref!(bytes)
    }

    pub(crate) fn from_bytes_mut(bytes: &mut [u8; BOX_DATA_SIZE_INTL]) -> &mut Self {
        transmute_mut!(bytes)
    }
}

#[cfg(feature = "wasm")]
impl Pk1BoxListJp {
    pub(crate) const fn from_bytes(bytes: &[u8; BOX_DATA_SIZE_JP]) -> &Self {
        transmute_ref!(bytes)
    }

    pub(crate) fn from_bytes_mut(bytes: &mut [u8; BOX_DATA_SIZE_JP]) -> &mut Self {
        transmute_mut!(bytes)
    }
}

#[cfg(feature = "randomize")]
impl<const SLOTS: usize, const STR_LEN: usize> Randomize for StoredPkmBoxList<SLOTS, STR_LEN> {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        let mut list = Self {
            count: Default::default(),
            species_indexes: [Pk1StoredSpeciesRaw::from_optional_index(None); SLOTS],
            _header_end: LIST_HEADER_END,
            box_data: Randomize::randomized(rng),
            trainer_names: [Gen1StringRaw::from_bytes(&[0u8; STR_LEN]); SLOTS],
            nicknames: [Gen1StringRaw::from_bytes(&[0u8; STR_LEN]); SLOTS],
        };

        for i in 0..SLOTS {
            list.trainer_names[i] = Gen1StringRaw::randomized(rng);
            list.nicknames[i] = Gen1StringRaw::randomized(rng);
        }

        list.refresh_header();

        list
    }
}

#[derive(Debug, Clone, Copy, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct StoredPkmPartyList<const SLOTS: usize, const STR_LEN: usize> {
    pub(crate) count: u8,
    pub(crate) species_indexes: [Pk1StoredSpeciesRaw; SLOTS],
    pub(crate) _header_end: u8, // seems to always be 0xff
    pub box_data: [Pk1BoxRaw; SLOTS],
    pub party_data: [Pk1PartyRaw; SLOTS],
    pub trainer_names: [Gen1StringRaw<STR_LEN>; SLOTS],
    pub nicknames: [Gen1StringRaw<STR_LEN>; SLOTS],
}

impl<const SLOTS: usize, const STR_LEN: usize> StoredPkmPartyList<SLOTS, STR_LEN> {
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

#[cfg(test)]
#[cfg(feature = "randomize")]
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
            let mut slots = StoredPkmBoxList::<BOX_SLOTS_INTL, STRING_LENGTH_INTL>::randomized(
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
