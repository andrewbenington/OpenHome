use std::num::NonZeroU8;

use crate::result::{Result, StdResult};
use arbitrary_int::u2;
use pkm_rs_resources::moves::{
    MoveConversionError, MoveIncompatible, MoveIndex, MoveSlot, MoveSlotWithPp, MoveSlots,
};
use pkm_rs_types::{PkmType, StatsPreSplit};
use zerocopy::{BigEndian, FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct TypeGen1(pub(crate) u8);

#[derive(Debug, Clone, thiserror::Error)]
#[error("received byte {0}, which is not a valid type in generation 1")]
pub struct InvalidGen1Type(u8);

impl TypeGen1 {
    pub const fn into_modern(self) -> StdResult<PkmType, InvalidGen1Type> {
        match self.0 {
            0 => Ok(PkmType::Normal),
            1 => Ok(PkmType::Fighting),
            2 => Ok(PkmType::Flying),
            3 => Ok(PkmType::Poison),
            4 => Ok(PkmType::Ground),
            5 => Ok(PkmType::Rock),
            // 6: Unused bird type
            7 => Ok(PkmType::Bug),
            8 => Ok(PkmType::Ghost),
            // 9 => Ok(PkmType::Steel),
            // 10-19: Dummy 'normal' types
            20 => Ok(PkmType::Fire),
            21 => Ok(PkmType::Water),
            22 => Ok(PkmType::Grass),
            23 => Ok(PkmType::Electric),
            24 => Ok(PkmType::Psychic),
            25 => Ok(PkmType::Ice),
            26 => Ok(PkmType::Dragon),
            // 27 => Ok(PkmType::Dark),
            _ => Err(InvalidGen1Type(self.0)),
        }
    }

    pub fn from_modern(modern: PkmType) -> Result<Self> {
        match modern {
            PkmType::Normal => Ok(Self(0)),
            PkmType::Fighting => Ok(Self(1)),
            PkmType::Flying => Ok(Self(2)),
            PkmType::Poison => Ok(Self(3)),
            PkmType::Ground => Ok(Self(4)),
            PkmType::Rock => Ok(Self(5)),
            // 6: Unused bird type
            PkmType::Bug => Ok(Self(7)),
            PkmType::Ghost => Ok(Self(8)),
            // PkmType::Steel => Ok(Self(9)),
            // 10-19: Dummy 'normal' types
            PkmType::Fire => Ok(Self(20)),
            PkmType::Water => Ok(Self(21)),
            PkmType::Grass => Ok(Self(22)),
            PkmType::Electric => Ok(Self(23)),
            PkmType::Psychic => Ok(Self(24)),
            PkmType::Ice => Ok(Self(25)),
            PkmType::Dragon => Ok(Self(26)),
            // PkmType::Dark => Ok(Self(27)),
            _ => Err(pkm_rs_types::Error::UnsupportedType(modern).into()),
        }
    }
}

#[cfg(feature = "randomize")]
impl Randomize for TypeGen1 {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        loop {
            if let Ok(random) = Self::from_modern(PkmType::randomized(rng)) {
                return random;
            }
        }
    }
}

pub type BigEndianU16 = zerocopy::U16<BigEndian>;

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[repr(C, packed)]
pub struct BigEndianU24(pub(crate) [u8; 3]);

impl BigEndianU24 {
    pub const fn as_u32(&self) -> u32 {
        u32::from_be_bytes([0, self.0[0], self.0[1], self.0[2]])
    }

    pub const fn from_u32_truncated(v: u32) -> Self {
        let bytes = v.to_be_bytes();
        Self([bytes[1], bytes[2], bytes[3]])
    }
}

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[repr(C, packed)]
pub struct StatsU16Zcpy {
    hp: BigEndianU16,
    atk: BigEndianU16,
    def: BigEndianU16,
    spe: BigEndianU16,
    spc: BigEndianU16,
}

impl From<StatsU16Zcpy> for StatsPreSplit {
    fn from(value: StatsU16Zcpy) -> Self {
        Self {
            hp: value.hp.get(),
            atk: value.atk.get(),
            def: value.def.get(),
            spc: value.spc.get(),
            spe: value.spe.get(),
        }
    }
}

impl From<StatsPreSplit> for StatsU16Zcpy {
    fn from(value: StatsPreSplit) -> Self {
        Self {
            hp: BigEndianU16::new(value.hp),
            atk: BigEndianU16::new(value.atk),
            def: BigEndianU16::new(value.def),
            spc: BigEndianU16::new(value.spc),
            spe: BigEndianU16::new(value.spe),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct MoveSlotZcpy(Option<NonZeroU8>);

impl MoveSlotZcpy {
    pub const fn with_pp(&self, pp_data: MovePpData) -> MoveSlotWithPp {
        let move_index_raw = match self.0 {
            Some(nonzero) => nonzero.get() as u16,
            None => 0,
        };
        MoveSlotWithPp::new(
            MoveSlot::from_u16(move_index_raw),
            pp_data.pp(),
            pp_data.pp_ups(),
        )
    }

    pub fn from_move_slot(move_slot: MoveSlot) -> StdResult<Self, MoveIncompatible> {
        let Some(move_index) = move_slot.0.map(MoveIndex::into_inner) else {
            return Ok(Self(None));
        };

        match NonZeroU8::try_from(move_index) {
            Ok(index) => Ok(Self(Some(index))),
            Err(_) => Err(MoveIncompatible(move_index)),
        }
    }

    pub fn from_slot_at_index(
        move_slots: &MoveSlots,
        slot_index: u8,
    ) -> StdResult<Self, MoveConversionError> {
        let slot_with_pp = move_slots.at(u2::new(slot_index));
        Self::from_move_slot(slot_with_pp.move_index)
            .map_err(|source| MoveConversionError { slot_index, source })
    }

    pub fn from_move_slots(move_slots: MoveSlots) -> pkm_rs_resources::Result<[Self; 4]> {
        Ok([
            Self::from_slot_at_index(&move_slots, 0)?,
            Self::from_slot_at_index(&move_slots, 1)?,
            Self::from_slot_at_index(&move_slots, 2)?,
            Self::from_slot_at_index(&move_slots, 3)?,
        ])
    }
}

#[cfg(feature = "randomize")]
impl Randomize for MoveSlotZcpy {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        loop {
            if let Ok(random) = Self::from_move_slot(MoveSlot::randomized(rng)) {
                return random;
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct MovePpData(u8);

const PP_MASK: u8 = 0b00111111;
const PP_UP_MASK: u8 = 0b11000000;
const PP_UP_SHIFT: u8 = 6;

impl MovePpData {
    pub const fn new(pp: u8, pp_ups: u8) -> Self {
        let mut data = Self(0);
        data.set_pp(pp);
        data.set_pp_ups(pp_ups);

        data
    }

    pub const fn pp(&self) -> u8 {
        self.0 & PP_MASK
    }

    pub const fn set_pp(&mut self, v: u8) {
        self.0 &= !PP_MASK;
        self.0 |= v & PP_MASK;
    }

    pub const fn pp_ups(&self) -> u8 {
        (self.0 & PP_UP_MASK) >> PP_UP_SHIFT
    }

    pub const fn set_pp_ups(&mut self, v: u8) {
        self.0 &= !PP_UP_MASK;
        self.0 |= (v << PP_UP_SHIFT) & PP_UP_MASK;
    }

    pub fn from_move_slots(move_slots: MoveSlots) -> [Self; 4] {
        [
            move_slots.at(u2::new(0)).into(),
            move_slots.at(u2::new(1)).into(),
            move_slots.at(u2::new(2)).into(),
            move_slots.at(u2::new(3)).into(),
        ]
    }
}

impl From<MoveSlotWithPp> for MovePpData {
    fn from(value: MoveSlotWithPp) -> Self {
        Self::new(value.pp, value.pp_ups)
    }
}

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
#[cfg(feature = "randomize")]
use rand::RngExt;

#[cfg(feature = "randomize")]
impl Randomize for MovePpData {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        Self::new(rng.random_range(0..=40), rng.random_range(0..=3))
    }
}
