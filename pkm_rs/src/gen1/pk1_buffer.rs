use crate::gen1::gen1_pokemon_index::Gen1BoxSlotSpecies;
use crate::gen1::gen1_zerocopy::MovePpData;
use crate::gen1::gen1_zerocopy::MoveSlotZcpy;

use super::gen1_zerocopy::{BigEndianU16, BigEndianU24, StatsU16Zcpy, TypeGen1};
use pkm_rs_resources::moves::MoveSlots;
use pkm_rs_resources::species::GetSpeciesMetadata;
use pkm_rs_resources::stats::calculate_stats_gen1;
#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
use pkm_rs_types::{Dvs, StatsPreSplit};
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[repr(C, packed)]
pub struct Pk1IntlBoxRaw {
    pub(crate) species_raw: Gen1BoxSlotSpecies,
    pub(crate) current_hp: BigEndianU16,
    pub(crate) level_stored: u8,
    pub(crate) status_condition: u8,
    pub(crate) type1: TypeGen1,
    pub(crate) type2: TypeGen1,
    pub(crate) held_item: Option<NonZeroU8>,
    pub(crate) moves: [MoveSlotZcpy; 4],
    pub(crate) trainer_id: BigEndianU16,
    pub(crate) exp: BigEndianU24,
    pub(crate) evs: StatsU16Zcpy,
    pub(crate) dv_16: BigEndianU16,
    pub(crate) move_pp_data: [MovePpData; 4],
}

impl Pk1IntlBoxRaw {
    pub const fn exp(&self) -> u32 {
        self.exp.as_u32()
    }

    pub const fn set_exp(&mut self, v: u32) {
        self.exp = BigEndianU24::from_u32_truncated(v)
    }

    pub fn evs(&self) -> StatsPreSplit {
        self.evs.into()
    }

    pub fn set_evs(&mut self, v: StatsPreSplit) {
        self.evs = v.into()
    }

    pub const fn dvs(&self) -> Dvs {
        Dvs::from_stored_u16(self.dv_16.get())
    }

    pub const fn set_dvs(&mut self, v: Dvs) {
        self.dv_16 = BigEndianU16::new(v.into_stored_u16())
    }

    pub const fn move_slots(&self) -> MoveSlots {
        MoveSlots::new(
            self.moves[0].with_pp(self.move_pp_data[0]),
            self.moves[1].with_pp(self.move_pp_data[1]),
            self.moves[2].with_pp(self.move_pp_data[2]),
            self.moves[3].with_pp(self.move_pp_data[3]),
        )
    }

    pub const fn is_empty_slot(&self) -> bool {
        self.species_raw.is_empty()
    }
}

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct Pk1IntlPartyRaw {
    pub level: u8,
    pub stats_stored: StatsU16Zcpy,
}

impl Pk1IntlPartyRaw {
    pub fn from_box_data(box_data: &Pk1IntlBoxRaw) -> Option<Self> {
        let national_dex = box_data.species_raw.parse().ok()??.into_ndex();

        let level = national_dex
            .get_species_metadata()
            .calculate_level(box_data.exp());
        let stats_calculated =
            calculate_stats_gen1(national_dex, box_data.dvs(), &box_data.evs(), level as u16)
                .unwrap_or_default();
        Some(Self {
            level,
            stats_stored: stats_calculated.into(),
        })
    }
}

pub const PK1_FILE_SIZE: usize = 69;
pub const PK1_HEADER_SIZE: usize = 3;
pub const PK1_FILE_SIZE_NO_HEADER: usize = PK1_FILE_SIZE - PK1_HEADER_SIZE;

use std::num::NonZeroU8;
