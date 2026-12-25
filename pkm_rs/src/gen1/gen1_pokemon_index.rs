use std::num::NonZeroU8;

use pkm_rs_types::NationalDex;
#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
#[cfg(feature = "randomize")]
use rand::random_range;
use serde::Serialize;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

use crate::result::{Error, PokemonIndexType, Result, StdResult};

const fn gen1_to_ndex_raw(key: u8) -> Option<u16> {
    match key {
        1 => Some(112),
        2 => Some(115),
        3 => Some(32),
        4 => Some(35),
        5 => Some(21),
        6 => Some(100),
        7 => Some(34),
        8 => Some(80),
        9 => Some(2),
        10 => Some(103),
        11 => Some(108),
        12 => Some(102),
        13 => Some(88),
        14 => Some(94),
        15 => Some(29),
        16 => Some(31),
        17 => Some(104),
        18 => Some(111),
        19 => Some(131),
        20 => Some(59),
        21 => Some(151),
        22 => Some(130),
        23 => Some(90),
        24 => Some(72),
        25 => Some(92),
        26 => Some(123),
        27 => Some(120),
        28 => Some(9),
        29 => Some(127),
        30 => Some(114),
        33 => Some(58),
        34 => Some(95),
        35 => Some(22),
        36 => Some(16),
        37 => Some(79),
        38 => Some(64),
        39 => Some(75),
        40 => Some(113),
        41 => Some(67),
        42 => Some(122),
        43 => Some(106),
        44 => Some(107),
        45 => Some(24),
        46 => Some(47),
        47 => Some(54),
        48 => Some(96),
        49 => Some(76),
        51 => Some(126),
        53 => Some(125),
        54 => Some(82),
        55 => Some(109),
        57 => Some(56),
        58 => Some(86),
        59 => Some(50),
        60 => Some(128),
        64 => Some(83),
        65 => Some(48),
        66 => Some(149),
        70 => Some(84),
        71 => Some(60),
        72 => Some(124),
        73 => Some(146),
        74 => Some(144),
        75 => Some(145),
        76 => Some(132),
        77 => Some(52),
        78 => Some(98),
        82 => Some(37),
        83 => Some(38),
        84 => Some(25),
        85 => Some(26),
        88 => Some(147),
        89 => Some(148),
        90 => Some(140),
        91 => Some(141),
        92 => Some(116),
        93 => Some(117),
        96 => Some(27),
        97 => Some(28),
        98 => Some(138),
        99 => Some(139),
        100 => Some(39),
        101 => Some(40),
        102 => Some(133),
        103 => Some(136),
        104 => Some(135),
        105 => Some(134),
        106 => Some(66),
        107 => Some(41),
        108 => Some(23),
        109 => Some(46),
        110 => Some(61),
        111 => Some(62),
        112 => Some(13),
        113 => Some(14),
        114 => Some(15),
        116 => Some(85),
        117 => Some(57),
        118 => Some(51),
        119 => Some(49),
        120 => Some(87),
        123 => Some(10),
        124 => Some(11),
        125 => Some(12),
        126 => Some(68),
        128 => Some(55),
        129 => Some(97),
        130 => Some(42),
        131 => Some(150),
        132 => Some(143),
        133 => Some(129),
        136 => Some(89),
        138 => Some(99),
        139 => Some(91),
        141 => Some(101),
        142 => Some(36),
        143 => Some(110),
        144 => Some(53),
        145 => Some(105),
        147 => Some(93),
        148 => Some(63),
        149 => Some(65),
        150 => Some(17),
        151 => Some(18),
        152 => Some(121),
        153 => Some(1),
        154 => Some(3),
        155 => Some(73),
        157 => Some(118),
        158 => Some(119),
        163 => Some(77),
        164 => Some(78),
        165 => Some(19),
        166 => Some(20),
        167 => Some(33),
        168 => Some(30),
        169 => Some(74),
        170 => Some(137),
        171 => Some(142),
        173 => Some(81),
        176 => Some(4),
        177 => Some(7),
        178 => Some(5),
        179 => Some(8),
        180 => Some(6),
        185 => Some(43),
        186 => Some(44),
        187 => Some(45),
        188 => Some(69),
        189 => Some(70),
        190 => Some(71),
        _ => None,
    }
}

const fn gen1_from_ndex_raw(national_dex: u16) -> Option<Gen1SpeciesIdx> {
    use Gen1SpeciesIdx as Gen1Idx;
    unsafe {
        match national_dex {
            112 => Some(Gen1Idx::from_unchecked(1)),
            115 => Some(Gen1Idx::from_unchecked(2)),
            32 => Some(Gen1Idx::from_unchecked(3)),
            35 => Some(Gen1Idx::from_unchecked(4)),
            21 => Some(Gen1Idx::from_unchecked(5)),
            100 => Some(Gen1Idx::from_unchecked(6)),
            34 => Some(Gen1Idx::from_unchecked(7)),
            80 => Some(Gen1Idx::from_unchecked(8)),
            2 => Some(Gen1Idx::from_unchecked(9)),
            103 => Some(Gen1Idx::from_unchecked(10)),
            108 => Some(Gen1Idx::from_unchecked(11)),
            102 => Some(Gen1Idx::from_unchecked(12)),
            88 => Some(Gen1Idx::from_unchecked(13)),
            94 => Some(Gen1Idx::from_unchecked(14)),
            29 => Some(Gen1Idx::from_unchecked(15)),
            31 => Some(Gen1Idx::from_unchecked(16)),
            104 => Some(Gen1Idx::from_unchecked(17)),
            111 => Some(Gen1Idx::from_unchecked(18)),
            131 => Some(Gen1Idx::from_unchecked(19)),
            59 => Some(Gen1Idx::from_unchecked(20)),
            151 => Some(Gen1Idx::from_unchecked(21)),
            130 => Some(Gen1Idx::from_unchecked(22)),
            90 => Some(Gen1Idx::from_unchecked(23)),
            72 => Some(Gen1Idx::from_unchecked(24)),
            92 => Some(Gen1Idx::from_unchecked(25)),
            123 => Some(Gen1Idx::from_unchecked(26)),
            120 => Some(Gen1Idx::from_unchecked(27)),
            9 => Some(Gen1Idx::from_unchecked(28)),
            127 => Some(Gen1Idx::from_unchecked(29)),
            114 => Some(Gen1Idx::from_unchecked(30)),
            58 => Some(Gen1Idx::from_unchecked(33)),
            95 => Some(Gen1Idx::from_unchecked(34)),
            22 => Some(Gen1Idx::from_unchecked(35)),
            16 => Some(Gen1Idx::from_unchecked(36)),
            79 => Some(Gen1Idx::from_unchecked(37)),
            64 => Some(Gen1Idx::from_unchecked(38)),
            75 => Some(Gen1Idx::from_unchecked(39)),
            113 => Some(Gen1Idx::from_unchecked(40)),
            67 => Some(Gen1Idx::from_unchecked(41)),
            122 => Some(Gen1Idx::from_unchecked(42)),
            106 => Some(Gen1Idx::from_unchecked(43)),
            107 => Some(Gen1Idx::from_unchecked(44)),
            24 => Some(Gen1Idx::from_unchecked(45)),
            47 => Some(Gen1Idx::from_unchecked(46)),
            54 => Some(Gen1Idx::from_unchecked(47)),
            96 => Some(Gen1Idx::from_unchecked(48)),
            76 => Some(Gen1Idx::from_unchecked(49)),
            126 => Some(Gen1Idx::from_unchecked(51)),
            125 => Some(Gen1Idx::from_unchecked(53)),
            82 => Some(Gen1Idx::from_unchecked(54)),
            109 => Some(Gen1Idx::from_unchecked(55)),
            56 => Some(Gen1Idx::from_unchecked(57)),
            86 => Some(Gen1Idx::from_unchecked(58)),
            50 => Some(Gen1Idx::from_unchecked(59)),
            128 => Some(Gen1Idx::from_unchecked(60)),
            83 => Some(Gen1Idx::from_unchecked(64)),
            48 => Some(Gen1Idx::from_unchecked(65)),
            149 => Some(Gen1Idx::from_unchecked(66)),
            84 => Some(Gen1Idx::from_unchecked(70)),
            60 => Some(Gen1Idx::from_unchecked(71)),
            124 => Some(Gen1Idx::from_unchecked(72)),
            146 => Some(Gen1Idx::from_unchecked(73)),
            144 => Some(Gen1Idx::from_unchecked(74)),
            145 => Some(Gen1Idx::from_unchecked(75)),
            132 => Some(Gen1Idx::from_unchecked(76)),
            52 => Some(Gen1Idx::from_unchecked(77)),
            98 => Some(Gen1Idx::from_unchecked(78)),
            37 => Some(Gen1Idx::from_unchecked(82)),
            38 => Some(Gen1Idx::from_unchecked(83)),
            25 => Some(Gen1Idx::from_unchecked(84)),
            26 => Some(Gen1Idx::from_unchecked(85)),
            147 => Some(Gen1Idx::from_unchecked(88)),
            148 => Some(Gen1Idx::from_unchecked(89)),
            140 => Some(Gen1Idx::from_unchecked(90)),
            141 => Some(Gen1Idx::from_unchecked(91)),
            116 => Some(Gen1Idx::from_unchecked(92)),
            117 => Some(Gen1Idx::from_unchecked(93)),
            27 => Some(Gen1Idx::from_unchecked(96)),
            28 => Some(Gen1Idx::from_unchecked(97)),
            138 => Some(Gen1Idx::from_unchecked(98)),
            139 => Some(Gen1Idx::from_unchecked(99)),
            39 => Some(Gen1Idx::from_unchecked(100)),
            40 => Some(Gen1Idx::from_unchecked(101)),
            133 => Some(Gen1Idx::from_unchecked(102)),
            136 => Some(Gen1Idx::from_unchecked(103)),
            135 => Some(Gen1Idx::from_unchecked(104)),
            134 => Some(Gen1Idx::from_unchecked(105)),
            66 => Some(Gen1Idx::from_unchecked(106)),
            41 => Some(Gen1Idx::from_unchecked(107)),
            23 => Some(Gen1Idx::from_unchecked(108)),
            46 => Some(Gen1Idx::from_unchecked(109)),
            61 => Some(Gen1Idx::from_unchecked(110)),
            62 => Some(Gen1Idx::from_unchecked(111)),
            13 => Some(Gen1Idx::from_unchecked(112)),
            14 => Some(Gen1Idx::from_unchecked(113)),
            15 => Some(Gen1Idx::from_unchecked(114)),
            85 => Some(Gen1Idx::from_unchecked(116)),
            57 => Some(Gen1Idx::from_unchecked(117)),
            51 => Some(Gen1Idx::from_unchecked(118)),
            49 => Some(Gen1Idx::from_unchecked(119)),
            87 => Some(Gen1Idx::from_unchecked(120)),
            10 => Some(Gen1Idx::from_unchecked(123)),
            11 => Some(Gen1Idx::from_unchecked(124)),
            12 => Some(Gen1Idx::from_unchecked(125)),
            68 => Some(Gen1Idx::from_unchecked(126)),
            55 => Some(Gen1Idx::from_unchecked(128)),
            97 => Some(Gen1Idx::from_unchecked(129)),
            42 => Some(Gen1Idx::from_unchecked(130)),
            150 => Some(Gen1Idx::from_unchecked(131)),
            143 => Some(Gen1Idx::from_unchecked(132)),
            129 => Some(Gen1Idx::from_unchecked(133)),
            89 => Some(Gen1Idx::from_unchecked(136)),
            99 => Some(Gen1Idx::from_unchecked(138)),
            91 => Some(Gen1Idx::from_unchecked(139)),
            101 => Some(Gen1Idx::from_unchecked(141)),
            36 => Some(Gen1Idx::from_unchecked(142)),
            110 => Some(Gen1Idx::from_unchecked(143)),
            53 => Some(Gen1Idx::from_unchecked(144)),
            105 => Some(Gen1Idx::from_unchecked(145)),
            93 => Some(Gen1Idx::from_unchecked(147)),
            63 => Some(Gen1Idx::from_unchecked(148)),
            65 => Some(Gen1Idx::from_unchecked(149)),
            17 => Some(Gen1Idx::from_unchecked(150)),
            18 => Some(Gen1Idx::from_unchecked(151)),
            121 => Some(Gen1Idx::from_unchecked(152)),
            1 => Some(Gen1Idx::from_unchecked(153)),
            3 => Some(Gen1Idx::from_unchecked(154)),
            73 => Some(Gen1Idx::from_unchecked(155)),
            118 => Some(Gen1Idx::from_unchecked(157)),
            119 => Some(Gen1Idx::from_unchecked(158)),
            77 => Some(Gen1Idx::from_unchecked(163)),
            78 => Some(Gen1Idx::from_unchecked(164)),
            19 => Some(Gen1Idx::from_unchecked(165)),
            20 => Some(Gen1Idx::from_unchecked(166)),
            33 => Some(Gen1Idx::from_unchecked(167)),
            30 => Some(Gen1Idx::from_unchecked(168)),
            74 => Some(Gen1Idx::from_unchecked(169)),
            137 => Some(Gen1Idx::from_unchecked(170)),
            142 => Some(Gen1Idx::from_unchecked(171)),
            81 => Some(Gen1Idx::from_unchecked(173)),
            4 => Some(Gen1Idx::from_unchecked(176)),
            7 => Some(Gen1Idx::from_unchecked(177)),
            5 => Some(Gen1Idx::from_unchecked(178)),
            8 => Some(Gen1Idx::from_unchecked(179)),
            6 => Some(Gen1Idx::from_unchecked(180)),
            43 => Some(Gen1Idx::from_unchecked(185)),
            44 => Some(Gen1Idx::from_unchecked(186)),
            45 => Some(Gen1Idx::from_unchecked(187)),
            69 => Some(Gen1Idx::from_unchecked(188)),
            70 => Some(Gen1Idx::from_unchecked(189)),
            71 => Some(Gen1Idx::from_unchecked(190)),
            _ => None,
        }
    }
}

/// Wrapper type for a byte that is a valid gen 1 species index.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Gen1SpeciesIdx(NonZeroU8);

impl Gen1SpeciesIdx {
    pub const fn into_ndex(self) -> NationalDex {
        let ndex_raw = gen1_to_ndex_raw(self.0.get()).expect("SpeciesGen1 is only constructed with a valid index that corresponds to a national dex value");

        NationalDex::assert_valid(ndex_raw)
    }

    pub const fn from_ndex(v: NationalDex) -> Result<Self> {
        match gen1_from_ndex_raw(v as u16) {
            Some(index) => Ok(index),
            None => Err(Error::PokemonGameIndex {
                value: v as u16,
                converting_from: PokemonIndexType::Gen1,
            }),
        }
    }

    pub const fn from_nonzero(v: NonZeroU8) -> Option<Self> {
        if gen1_to_ndex_raw(v.get()).is_some() {
            Some(Self(v))
        } else {
            None
        }
    }

    pub const fn from_byte(byte: u8) -> Option<Self> {
        match NonZeroU8::new(byte) {
            Some(v) => Self::from_nonzero(v),
            None => None,
        }
    }

    pub const fn to_u8(self) -> u8 {
        self.0.get()
    }

    /// # Safety
    ///
    /// `byte` must be a nonzero, valid gen 1 species index that corresponds to a national dex from 1-151`
    const unsafe fn from_unchecked(byte: u8) -> Self {
        debug_assert!(byte != 0);
        unsafe { Self(NonZeroU8::new_unchecked(byte)) }
    }
}

#[derive(
    Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned, Serialize,
)]
#[repr(C, packed)]
pub struct Gen1BoxSlotSpecies(Option<NonZeroU8>);

impl Gen1BoxSlotSpecies {
    pub const fn new(idx: Gen1SpeciesIdx) -> Self {
        Self(Some(idx.0))
    }

    pub const fn parse(self) -> StdResult<Option<Gen1SpeciesIdx>, BadGen1Species> {
        match self.0 {
            Some(nonzero) => {
                if let Some(index) = Gen1SpeciesIdx::from_nonzero(nonzero) {
                    Ok(Some(index))
                } else {
                    Err(BadGen1Species(nonzero))
                }
            }
            None => Ok(None),
        }
    }

    pub const fn as_u16(&self) -> u16 {
        match self.0 {
            Some(v) => v.get() as u16,
            None => 0,
        }
    }

    pub const fn error(&self) -> Error {
        Error::PokemonGameIndex {
            value: self.as_u16(),
            converting_from: PokemonIndexType::Gen1,
        }
    }

    pub fn from_ndex(v: NationalDex) -> Result<Self> {
        Gen1SpeciesIdx::from_ndex(v).map(Self::new)
    }

    pub fn is_empty(&self) -> bool {
        self.0
            .is_none_or(|idx| idx.get() == SPECIES_LIST_TERMINATOR)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct BadGen1Species(pub NonZeroU8);

impl From<BadGen1Species> for Error {
    fn from(value: BadGen1Species) -> Self {
        Error::PokemonGameIndex {
            value: value.0.get() as u16,
            converting_from: PokemonIndexType::Gen1,
        }
    }
}

#[cfg(feature = "randomize")]
impl Randomize for Gen1BoxSlotSpecies {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        // 50/50 chance to be occupied or empty
        match bool::randomized(rng) {
            true => Self(NonZeroU8::new(random_range(1..=151))),
            false => Self(None),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct Pk1StoredSpeciesRaw(pub(crate) u8);

const SPECIES_LIST_TERMINATOR: u8 = 0xff;

impl Pk1StoredSpeciesRaw {
    pub const fn parse(self) -> Option<Gen1SpeciesIdx> {
        match self.0 {
            SPECIES_LIST_TERMINATOR => None,
            other_byte => Gen1SpeciesIdx::from_byte(other_byte),
        }
    }

    pub const fn from_index(idx: Gen1SpeciesIdx) -> Self {
        Self(idx.to_u8())
    }

    pub const fn from_optional_index(optional: Option<Gen1SpeciesIdx>) -> Self {
        match optional {
            Some(idx) => Self::from_index(idx),
            None => Self(SPECIES_LIST_TERMINATOR),
        }
    }

    pub const fn terminator() -> Self {
        Self(SPECIES_LIST_TERMINATOR)
    }

    pub const fn empty() -> Self {
        Self(0)
    }
}

impl From<Gen1BoxSlotSpecies> for Pk1StoredSpeciesRaw {
    fn from(value: Gen1BoxSlotSpecies) -> Self {
        Self(value.as_u16() as u8)
    }
}
