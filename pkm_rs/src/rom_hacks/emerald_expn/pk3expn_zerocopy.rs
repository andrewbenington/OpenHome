use std::num::NonZeroU8;

use arbitrary_int::u2;
use bitfield_struct::bitfield;
use pkm_rs_resources::moves::{MoveIndex, MoveSlot, MoveSlotWithPp, MoveSlots};
use serde::Serialize;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, LittleEndian, Unaligned};

use crate::result::{Result, StdResult};
use pkm_rs_types::{ContestStats, PkmType, Stats8, TeraType};

#[bitfield(u8)]
pub struct Pk3ExpnData0x12 {
    #[bits(3)]
    pub language: u8,
    #[bits(5)]
    pub mint_nature: u8,
}

#[derive(Clone, Copy, Debug, Default, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C, packed)]
pub struct Pk3ExpnData0x12Zcpy(pub u8);

impl Pk3ExpnData0x12Zcpy {
    pub const fn parse(self) -> Pk3ExpnData0x12 {
        Pk3ExpnData0x12(self.0)
    }
}

#[bitfield(u8)]
pub struct Pk3ExpnData0x13 {
    pub is_bad_egg: bool,
    pub has_species: bool,
    pub is_egg: bool,
    pub block_box_rs: bool,
    #[bits(3)]
    pub days_since_form_change: u8,
    unused: bool,
}

#[derive(Clone, Copy, Debug, Default, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C, packed)]
pub struct Pk3ExpnData0x13Zcpy(pub u8);

impl Pk3ExpnData0x13Zcpy {
    pub const fn parse(self) -> Pk3ExpnData0x13 {
        Pk3ExpnData0x13(self.0)
    }
}

#[bitfield(u8)]
pub struct Pk3ExpnData0x1B {
    #[bits(4)]
    pub markings: u8,
    #[bits(4)]
    pub compressed_status: u8,
}

#[derive(Clone, Copy, Debug, Default, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C, packed)]
pub struct Pk3ExpnData0x1BZcpy(pub u8);

impl Pk3ExpnData0x1BZcpy {
    pub const fn parse(self) -> Pk3ExpnData0x1B {
        Pk3ExpnData0x1B(self.0)
    }
}

#[bitfield(u16)]
pub struct Pk3ExpnData0x1E {
    #[bits(14)]
    pub hp_lost: u16,
    pub is_shiny: bool,
    unused: bool,
}

#[derive(Clone, Copy, Debug, Default, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C, packed)]
pub struct Pk3ExpnData0x1EZcpy(pub u16);

impl Pk3ExpnData0x1EZcpy {
    pub const fn parse(self) -> Pk3ExpnData0x1E {
        Pk3ExpnData0x1E(self.0)
    }
}

#[bitfield(u32)]
pub struct Pk3ExpnData0x20 {
    #[bits(11)]
    pub species_index: u16,
    #[bits(5)]
    pub tera_type: u8,
    #[bits(10)]
    pub held_item_index: u16,
    #[bits(6)]
    unused: u8,
}

#[derive(Clone, Copy, Debug, Default, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C, packed)]
pub struct Pk3ExpnData0x20Zcpy(pub u32);

impl Pk3ExpnData0x20Zcpy {
    pub const fn parse(self) -> Pk3ExpnData0x20 {
        Pk3ExpnData0x20(self.0)
    }
}

#[bitfield(u32)]
pub struct Pk3ExpnData0x24 {
    #[bits(21)]
    pub experience: u32,
    pub nickname_char_11: u8,
    #[bits(3)]
    unused: u8,
}

#[derive(Clone, Copy, Debug, Default, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C, packed)]
pub struct Pk3ExpnData0x24Zcpy(pub u32);

impl Pk3ExpnData0x24Zcpy {
    pub const fn parse(self) -> Pk3ExpnData0x24 {
        Pk3ExpnData0x24(self.0)
    }
}

#[bitfield(u16)]
pub struct Pk3ExpnData0x2A {
    #[bits(6)]
    pub ball: u8,
    pub nickname_char_12: u8,
    #[bits(2)]
    unused: u8,
}

#[derive(Clone, Copy, Debug, Default, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C, packed)]
pub struct Pk3ExpnData0x2AZcpy(pub u16);

impl Pk3ExpnData0x2AZcpy {
    pub const fn parse(self) -> Pk3ExpnData0x2A {
        Pk3ExpnData0x2A(self.0)
    }
}

#[bitfield(u64)]
pub struct Pk3ExpnData0x2C {
    #[bits(11)]
    pub move_1: u16,
    #[bits(5)]
    pub evolution_tracker_1: u8,
    #[bits(11)]
    pub move_2: u16,
    #[bits(5)]
    pub evolution_tracker_2: u8,
    #[bits(11)]
    pub move_3: u16,
    #[bits(5)]
    pub evolution_tracker_3: u8,
    #[bits(11)]
    pub move_4: u16,
    #[bits(3)]
    pub evolution_tracker_4: u8,
    pub hyper_trained_hp: bool,
    pub hyper_trained_atk: bool,
}

#[derive(Clone, Copy, Debug, Default, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C, packed)]
pub struct Pk3ExpnData0x2CZcpy(pub u64);

impl Pk3ExpnData0x2CZcpy {
    pub const fn parse(self) -> Pk3ExpnData0x2C {
        Pk3ExpnData0x2C(self.0)
    }
}

#[bitfield(u32)]
pub struct Pk3ExpnData0x34 {
    #[bits(7)]
    pub pp_1: u8,
    pub hyper_trained_def: bool,
    #[bits(7)]
    pub pp_2: u8,
    pub hyper_trained_spe: bool,
    #[bits(7)]
    pub pp_3: u8,
    pub hyper_trained_spa: bool,
    #[bits(7)]
    pub pp_4: u8,
    pub hyper_trained_spd: bool,
}

#[derive(Clone, Copy, Debug, Default, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C, packed)]
pub struct Pk3ExpnData0x34Zcpy(pub u32);

impl Pk3ExpnData0x34Zcpy {
    pub const fn parse(self) -> Pk3ExpnData0x34 {
        Pk3ExpnData0x34(self.0)
    }
}

#[bitfield(u16)]
pub struct Pk3ExpnData0x46 {
    #[bits(7)]
    pub met_level: u8,
    #[bits(4)]
    pub game_of_origin: u8,
    #[bits(4)]
    pub dynamax_level: u8,
    pub trainer_gender: bool,
}

#[derive(Clone, Copy, Debug, Default, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C, packed)]
pub struct Pk3ExpnData0x46Zcpy(pub u16);

impl Pk3ExpnData0x46Zcpy {
    pub const fn parse(self) -> Pk3ExpnData0x46 {
        Pk3ExpnData0x46(self.0)
    }
}

#[bitfield(u32)]
pub struct Pk3ExpnData0x48 {
    #[bits(30)]
    pub ivs: u32,
    pub is_egg: bool,
    pub can_gigantamax: bool,
}

#[derive(Clone, Copy, Debug, Default, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C, packed)]
pub struct Pk3ExpnData0x48Zcpy(pub u32);

impl Pk3ExpnData0x48Zcpy {
    pub const fn parse(self) -> Pk3ExpnData0x48 {
        Pk3ExpnData0x48(self.0)
    }
}

#[bitfield(u32)]
pub struct Pk3ExpnData0x4C {
    #[bits(27)]
    pub ribbons: u32,
    pub is_shadow: bool,
    unused: bool,
    #[bits(2)]
    pub ability_num: u8,
    pub is_fateful_encounter: bool,
}

#[derive(Clone, Copy, Debug, Default, FromBytes, Immutable, IntoBytes, KnownLayout)]
#[repr(C, packed)]
pub struct Pk3ExpnData0x4CZcpy(pub u32);

impl Pk3ExpnData0x4CZcpy {
    pub const fn parse(self) -> Pk3ExpnData0x4C {
        Pk3ExpnData0x4C(self.0)
    }
}

#[derive(
    Debug, Clone, Copy, Default, Serialize, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned,
)]
#[repr(C, packed)]
pub struct TeraTypeEmeraldExpn(pub(crate) u8);

#[derive(Debug, Clone, thiserror::Error)]
#[error("received byte {0}, which is not a valid type in Emerald Expansion")]
pub struct InvalidEmeraldExpnType(u8);

impl TeraTypeEmeraldExpn {
    pub const fn into_modern(self) -> StdResult<TeraType, InvalidEmeraldExpnType> {
        match self.0 {
            // 0: TYPE_NONE
            1 => Ok(TeraType::Standard(PkmType::Normal)),
            2 => Ok(TeraType::Standard(PkmType::Fighting)),
            3 => Ok(TeraType::Standard(PkmType::Flying)),
            4 => Ok(TeraType::Standard(PkmType::Poison)),
            5 => Ok(TeraType::Standard(PkmType::Ground)),
            6 => Ok(TeraType::Standard(PkmType::Rock)),
            7 => Ok(TeraType::Standard(PkmType::Bug)),
            8 => Ok(TeraType::Standard(PkmType::Ghost)),
            9 => Ok(TeraType::Standard(PkmType::Steel)),
            // 10: TYPE_MYSTERY
            11 => Ok(TeraType::Standard(PkmType::Fire)),
            12 => Ok(TeraType::Standard(PkmType::Water)),
            13 => Ok(TeraType::Standard(PkmType::Grass)),
            14 => Ok(TeraType::Standard(PkmType::Electric)),
            15 => Ok(TeraType::Standard(PkmType::Psychic)),
            16 => Ok(TeraType::Standard(PkmType::Ice)),
            17 => Ok(TeraType::Standard(PkmType::Dragon)),
            18 => Ok(TeraType::Standard(PkmType::Dark)),
            19 => Ok(TeraType::Standard(PkmType::Fairy)),
            20 => Ok(TeraType::Stellar),
            _ => Err(InvalidEmeraldExpnType(self.0)),
        }
    }

    pub const fn from_modern(modern: TeraType) -> Result<Self> {
        match modern {
            // 0: TYPE_NONE
            TeraType::Standard(PkmType::Normal) => Ok(Self(1)),
            TeraType::Standard(PkmType::Fighting) => Ok(Self(2)),
            TeraType::Standard(PkmType::Flying) => Ok(Self(3)),
            TeraType::Standard(PkmType::Poison) => Ok(Self(4)),
            TeraType::Standard(PkmType::Ground) => Ok(Self(5)),
            TeraType::Standard(PkmType::Rock) => Ok(Self(6)),
            TeraType::Standard(PkmType::Bug) => Ok(Self(7)),
            TeraType::Standard(PkmType::Ghost) => Ok(Self(8)),
            TeraType::Standard(PkmType::Steel) => Ok(Self(9)),
            // 10: TYPE_MYSTERY
            TeraType::Standard(PkmType::Fire) => Ok(Self(11)),
            TeraType::Standard(PkmType::Water) => Ok(Self(12)),
            TeraType::Standard(PkmType::Grass) => Ok(Self(13)),
            TeraType::Standard(PkmType::Electric) => Ok(Self(14)),
            TeraType::Standard(PkmType::Psychic) => Ok(Self(15)),
            TeraType::Standard(PkmType::Ice) => Ok(Self(16)),
            TeraType::Standard(PkmType::Dragon) => Ok(Self(17)),
            TeraType::Standard(PkmType::Dark) => Ok(Self(18)),
            TeraType::Standard(PkmType::Fairy) => Ok(Self(19)),
            TeraType::Stellar => Ok(Self(20)),
        }
    }

    pub const fn get(self) -> u8 {
        self.0
    }
}

pub type LittleEndianU16 = zerocopy::U16<LittleEndian>;
pub type LittleEndianU32 = zerocopy::U32<LittleEndian>;

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct StatsU8Zcpy {
    hp: u8,
    atk: u8,
    def: u8,
    spe: u8,
    spa: u8,
    spd: u8,
}

impl From<StatsU8Zcpy> for Stats8 {
    fn from(value: StatsU8Zcpy) -> Self {
        Self {
            hp: value.hp,
            atk: value.atk,
            def: value.def,
            spa: value.spa,
            spd: value.spd,
            spe: value.spe,
        }
    }
}

impl From<Stats8> for StatsU8Zcpy {
    fn from(value: Stats8) -> Self {
        Self {
            hp: value.hp,
            atk: value.atk,
            def: value.def,
            spa: value.spa,
            spd: value.spd,
            spe: value.spe,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct ContestZcpy {
    cool: u8,
    beauty: u8,
    cute: u8,
    smart: u8,
    tough: u8,
    sheen: u8,
}

impl From<ContestZcpy> for ContestStats {
    fn from(value: ContestZcpy) -> Self {
        Self {
            cool: value.cool,
            beauty: value.beauty,
            cute: value.cute,
            smart: value.smart,
            tough: value.tough,
            sheen: value.sheen,
        }
    }
}

impl From<ContestStats> for ContestZcpy {
    fn from(value: ContestStats) -> Self {
        Self {
            cool: value.cool,
            beauty: value.beauty,
            cute: value.cute,
            smart: value.smart,
            tough: value.tough,
            sheen: value.sheen,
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

    //pub fn from_move_slot(move_slot: MoveSlot) -> StdResult<Self, MoveIncompatible> {
    //    let Some(move_index) = move_slot.0.map(MoveIndex::into_inner) else {
    //        return Ok(Self(None));
    //    };

    //    match NonZeroU8::try_from(move_index) {
    //        Ok(index) => Ok(Self(Some(index))),
    //        Err(_) => Err(MoveIncompatible(move_index)),
    //    }
    //}

    //pub fn from_slot_at_index(
    //    move_slots: &MoveSlots,
    //    slot_index: u8,
    //) -> StdResult<Self, MoveConversionError> {
    //    let slot_with_pp = move_slots.at(u2::new(slot_index));
    //    Self::from_move_slot(slot_with_pp.move_index)
    //        .map_err(|source| MoveConversionError { slot_index, source })
    //}

    //pub fn from_move_slots(move_slots: MoveSlots) -> pkm_rs_resources::Result<[Self; 4]> {
    //    Ok([
    //        Self::from_slot_at_index(&move_slots, 0)?,
    //        Self::from_slot_at_index(&move_slots, 1)?,
    //        Self::from_slot_at_index(&move_slots, 2)?,
    //        Self::from_slot_at_index(&move_slots, 3)?,
    //    ])
    //}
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
