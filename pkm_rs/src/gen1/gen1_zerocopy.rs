use std::num::NonZeroU8;

use pkm_rs_resources::moves::{MoveSlot, MoveSlotWithPp};
use pkm_rs_types::StatsPreSplit;
use zerocopy::{BigEndian, FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct TypeGen1Zcpy(pub(crate) u8);

pub type BigEndianU16 = zerocopy::U16<BigEndian>;

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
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
}

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct MovePpData(u8);

const PP_MASK: u8 = 0b00111111;
const PP_UP_MASK: u8 = 0b11000000;
const PP_UP_SHIFT: u8 = 6;

impl MovePpData {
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

    pub const fn set_set_pp(&mut self, v: u8) {
        self.0 &= !PP_UP_MASK;
        self.0 |= (v << PP_UP_SHIFT) & PP_UP_MASK;
    }
}
