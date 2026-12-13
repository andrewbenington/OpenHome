use std::num::NonZeroU8;

use pkm_rs_types::NationalDex;
use serde::Serialize;
use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};

use crate::result::{Error, PokemonIndexType, Result};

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

const fn nonzero_asserted(v: u8) -> NonZeroU8 {
    assert!(v > 0);
    unsafe { NonZeroU8::new_unchecked(v) }
}

const fn gen1_from_ndex_raw(national_dex: u16) -> Option<NonZeroU8> {
    match national_dex {
        112 => Some(nonzero_asserted(1)),
        115 => Some(nonzero_asserted(2)),
        32 => Some(nonzero_asserted(3)),
        35 => Some(nonzero_asserted(4)),
        21 => Some(nonzero_asserted(5)),
        100 => Some(nonzero_asserted(6)),
        34 => Some(nonzero_asserted(7)),
        80 => Some(nonzero_asserted(8)),
        2 => Some(nonzero_asserted(9)),
        103 => Some(nonzero_asserted(10)),
        108 => Some(nonzero_asserted(11)),
        102 => Some(nonzero_asserted(12)),
        88 => Some(nonzero_asserted(13)),
        94 => Some(nonzero_asserted(14)),
        29 => Some(nonzero_asserted(15)),
        31 => Some(nonzero_asserted(16)),
        104 => Some(nonzero_asserted(17)),
        111 => Some(nonzero_asserted(18)),
        131 => Some(nonzero_asserted(19)),
        59 => Some(nonzero_asserted(20)),
        151 => Some(nonzero_asserted(21)),
        130 => Some(nonzero_asserted(22)),
        90 => Some(nonzero_asserted(23)),
        72 => Some(nonzero_asserted(24)),
        92 => Some(nonzero_asserted(25)),
        123 => Some(nonzero_asserted(26)),
        120 => Some(nonzero_asserted(27)),
        9 => Some(nonzero_asserted(28)),
        127 => Some(nonzero_asserted(29)),
        114 => Some(nonzero_asserted(30)),
        58 => Some(nonzero_asserted(33)),
        95 => Some(nonzero_asserted(34)),
        22 => Some(nonzero_asserted(35)),
        16 => Some(nonzero_asserted(36)),
        79 => Some(nonzero_asserted(37)),
        64 => Some(nonzero_asserted(38)),
        75 => Some(nonzero_asserted(39)),
        113 => Some(nonzero_asserted(40)),
        67 => Some(nonzero_asserted(41)),
        122 => Some(nonzero_asserted(42)),
        106 => Some(nonzero_asserted(43)),
        107 => Some(nonzero_asserted(44)),
        24 => Some(nonzero_asserted(45)),
        47 => Some(nonzero_asserted(46)),
        54 => Some(nonzero_asserted(47)),
        96 => Some(nonzero_asserted(48)),
        76 => Some(nonzero_asserted(49)),
        126 => Some(nonzero_asserted(51)),
        125 => Some(nonzero_asserted(53)),
        82 => Some(nonzero_asserted(54)),
        109 => Some(nonzero_asserted(55)),
        56 => Some(nonzero_asserted(57)),
        86 => Some(nonzero_asserted(58)),
        50 => Some(nonzero_asserted(59)),
        128 => Some(nonzero_asserted(60)),
        83 => Some(nonzero_asserted(64)),
        48 => Some(nonzero_asserted(65)),
        149 => Some(nonzero_asserted(66)),
        84 => Some(nonzero_asserted(70)),
        60 => Some(nonzero_asserted(71)),
        124 => Some(nonzero_asserted(72)),
        146 => Some(nonzero_asserted(73)),
        144 => Some(nonzero_asserted(74)),
        145 => Some(nonzero_asserted(75)),
        132 => Some(nonzero_asserted(76)),
        52 => Some(nonzero_asserted(77)),
        98 => Some(nonzero_asserted(78)),
        37 => Some(nonzero_asserted(82)),
        38 => Some(nonzero_asserted(83)),
        25 => Some(nonzero_asserted(84)),
        26 => Some(nonzero_asserted(85)),
        147 => Some(nonzero_asserted(88)),
        148 => Some(nonzero_asserted(89)),
        140 => Some(nonzero_asserted(90)),
        141 => Some(nonzero_asserted(91)),
        116 => Some(nonzero_asserted(92)),
        117 => Some(nonzero_asserted(93)),
        27 => Some(nonzero_asserted(96)),
        28 => Some(nonzero_asserted(97)),
        138 => Some(nonzero_asserted(98)),
        139 => Some(nonzero_asserted(99)),
        39 => Some(nonzero_asserted(100)),
        40 => Some(nonzero_asserted(101)),
        133 => Some(nonzero_asserted(102)),
        136 => Some(nonzero_asserted(103)),
        135 => Some(nonzero_asserted(104)),
        134 => Some(nonzero_asserted(105)),
        66 => Some(nonzero_asserted(106)),
        41 => Some(nonzero_asserted(107)),
        23 => Some(nonzero_asserted(108)),
        46 => Some(nonzero_asserted(109)),
        61 => Some(nonzero_asserted(110)),
        62 => Some(nonzero_asserted(111)),
        13 => Some(nonzero_asserted(112)),
        14 => Some(nonzero_asserted(113)),
        15 => Some(nonzero_asserted(114)),
        85 => Some(nonzero_asserted(116)),
        57 => Some(nonzero_asserted(117)),
        51 => Some(nonzero_asserted(118)),
        49 => Some(nonzero_asserted(119)),
        87 => Some(nonzero_asserted(120)),
        10 => Some(nonzero_asserted(123)),
        11 => Some(nonzero_asserted(124)),
        12 => Some(nonzero_asserted(125)),
        68 => Some(nonzero_asserted(126)),
        55 => Some(nonzero_asserted(128)),
        97 => Some(nonzero_asserted(129)),
        42 => Some(nonzero_asserted(130)),
        150 => Some(nonzero_asserted(131)),
        143 => Some(nonzero_asserted(132)),
        129 => Some(nonzero_asserted(133)),
        89 => Some(nonzero_asserted(136)),
        99 => Some(nonzero_asserted(138)),
        91 => Some(nonzero_asserted(139)),
        101 => Some(nonzero_asserted(141)),
        36 => Some(nonzero_asserted(142)),
        110 => Some(nonzero_asserted(143)),
        53 => Some(nonzero_asserted(144)),
        105 => Some(nonzero_asserted(145)),
        93 => Some(nonzero_asserted(147)),
        63 => Some(nonzero_asserted(148)),
        65 => Some(nonzero_asserted(149)),
        17 => Some(nonzero_asserted(150)),
        18 => Some(nonzero_asserted(151)),
        121 => Some(nonzero_asserted(152)),
        1 => Some(nonzero_asserted(153)),
        3 => Some(nonzero_asserted(154)),
        73 => Some(nonzero_asserted(155)),
        118 => Some(nonzero_asserted(157)),
        119 => Some(nonzero_asserted(158)),
        77 => Some(nonzero_asserted(163)),
        78 => Some(nonzero_asserted(164)),
        19 => Some(nonzero_asserted(165)),
        20 => Some(nonzero_asserted(166)),
        33 => Some(nonzero_asserted(167)),
        30 => Some(nonzero_asserted(168)),
        74 => Some(nonzero_asserted(169)),
        137 => Some(nonzero_asserted(170)),
        142 => Some(nonzero_asserted(171)),
        81 => Some(nonzero_asserted(173)),
        4 => Some(nonzero_asserted(176)),
        7 => Some(nonzero_asserted(177)),
        5 => Some(nonzero_asserted(178)),
        8 => Some(nonzero_asserted(179)),
        6 => Some(nonzero_asserted(180)),
        43 => Some(nonzero_asserted(185)),
        44 => Some(nonzero_asserted(186)),
        45 => Some(nonzero_asserted(187)),
        69 => Some(nonzero_asserted(188)),
        70 => Some(nonzero_asserted(189)),
        71 => Some(nonzero_asserted(190)),
        _ => None,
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
            Some(index) => Ok(Self(index)),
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

    pub const fn index(self) -> Option<Gen1SpeciesIdx> {
        match self.0 {
            Some(nonzero_idx) => Gen1SpeciesIdx::from_nonzero(nonzero_idx),
            None => None,
        }
    }

    pub fn from_ndex(v: NationalDex) -> Result<Self> {
        Gen1SpeciesIdx::from_ndex(v).map(Self::new)
    }
}

#[derive(Debug, Clone, Copy, Default, FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C, packed)]
pub struct Pk1ListHeaderSpecies(u8);

const EMPTY_BOX_INDEX: u8 = 0xff;

impl Pk1ListHeaderSpecies {
    pub const fn parse(self) -> Option<Gen1SpeciesIdx> {
        match self.0 {
            EMPTY_BOX_INDEX => None,
            other_byte => Gen1SpeciesIdx::from_byte(other_byte),
        }
    }

    pub const fn from_index(idx: Gen1SpeciesIdx) -> Self {
        Self(idx.to_u8())
    }

    pub const fn from_optional_index(optional: Option<Gen1SpeciesIdx>) -> Self {
        match optional {
            Some(idx) => Self::from_index(idx),
            None => Self(EMPTY_BOX_INDEX),
        }
    }
}

impl From<Gen1BoxSlotSpecies> for Pk1ListHeaderSpecies {
    fn from(value: Gen1BoxSlotSpecies) -> Self {
        Self::from_optional_index(value.index())
    }
}
