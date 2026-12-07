//! Item storage for Pokémon Legends: Z-A.
//!
//! Port of PKHeX's `PKHeX.Core/Items/ItemStorage9ZA.cs`.

use crate::bytes::ByteSpan;
use crate::items::category::OpenhomeItemCategory;
use crate::items::merge_dedup::is_strictly_ascending;
use crate::{items::availability::Availability, merge_dedup};

use num_enum::{IntoPrimitive, TryFromPrimitive};
use pkm_rs_types::TryIntoTs;
use strum::{Display, EnumIter, IntoEnumIterator};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg_attr(
    feature = "wasm",
    derive(tsify::Tsify, serde::Serialize, serde::Deserialize)
)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, TryFromPrimitive, IntoPrimitive, EnumIter, Display,
)]
#[repr(u32)]
pub enum Gen7AlolaItemPouch {
    Items = 0,
    Medicine = 1,
    #[strum(to_string = "TMs")]
    TechnicalMachines = 2,
    Berries = 3,
    #[strum(to_string = "Key Items")]
    KeyItems = 4,
    #[strum(to_string = "Z Crystals")]
    ZCrystals = 5,
}

impl Gen7AlolaItemPouch {
    pub const fn from_openhome(openhome_category: OpenhomeItemCategory) -> Option<Self> {
        match openhome_category {
            OpenhomeItemCategory::Items => Some(Self::Items),
            OpenhomeItemCategory::Medicine => Some(Self::Medicine),
            OpenhomeItemCategory::TechnicalMachines => Some(Self::TechnicalMachines),
            OpenhomeItemCategory::Berries => Some(Self::Berries),
            OpenhomeItemCategory::KeyItems => Some(Self::KeyItems),
            OpenhomeItemCategory::ZCrystals => Some(Self::ZCrystals),
            _ => None,
        }
    }

    pub const fn byte_span(&self) -> ByteSpan {
        match self {
            Self::Items => ByteSpan::new(0x000, 430),
            Self::Medicine => ByteSpan::new(0xB48, 64),
            Self::TechnicalMachines => ByteSpan::new(0x998, 108),
            Self::Berries => ByteSpan::new(0xC48, 72),
            Self::KeyItems => ByteSpan::new(0x6B8, 184),
            Self::ZCrystals => ByteSpan::new(0xD68, 30),
        }
    }

    pub fn get_items(&self, bytes: &[u8]) -> impl Iterator<Item = ItemData> {
        let byte_span = self.byte_span();
        let (offset, size) = (byte_span.offset(), byte_span.size());
        let pouch_bytes = &bytes[offset..offset + size];
        pouch_bytes
            .as_chunks::<4>()
            .0
            .iter()
            .copied()
            .map(u32::from_le_bytes)
            .map(ItemData)
    }
}

impl From<Gen7AlolaItemPouch> for OpenhomeItemCategory {
    fn from(value: Gen7AlolaItemPouch) -> Self {
        match value {
            Gen7AlolaItemPouch::Items => Self::Items,
            Gen7AlolaItemPouch::Medicine => Self::Medicine,
            Gen7AlolaItemPouch::Berries => Self::Berries,
            Gen7AlolaItemPouch::TechnicalMachines => Self::TechnicalMachines,
            Gen7AlolaItemPouch::KeyItems => Self::KeyItems,
            Gen7AlolaItemPouch::ZCrystals => Self::ZCrystals,
        }
    }
}

use bitfield_struct::bitfield;

#[bitfield(u32)]
pub struct ItemData {
    #[bits(10)]
    item_id: u16,
    #[bits(10)]
    count: u16,
    #[bits(10)]
    free_space_index: u16,
    is_new: bool,
    reserved: bool,
}

pub const MEDICINE: &[u16] = &[
    17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40,
    41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 65, 66, 67, 134, 504, 565, 566, 567,
    568, 569, 570, 591, 645, 708, 709, 852,
];

pub const BERRIES: &[u16] = &[
    149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167,
    168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186,
    187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205,
    206, 207, 208, 209, 210, 211, 212, 686, 687, 688,
];

pub const Z_CRYSTALS_KEY_ITEMS: &[u16] = &[
    807, 808, 809, 810, 811, 812, 813, 814, 815, 816, 817, 818, 819, 820, 821, 822, 823, 824, 825,
    826, 827, 828, 829, 830, 831, 832, 833, 834, 835,
];

pub const Z_CRYSTALS_HELD_ITEMS: &[u16] = &[
    776, 777, 778, 779, 780, 781, 782, 783, 784, 785, 786, 787, 788, 789, 790, 791, 792, 793, 794,
    798, 799, 800, 801, 802, 803, 804, 805, 806, 836,
];

pub const Z_CRYSTALS_ALL: &[u16] = &merge_dedup!(Z_CRYSTALS_KEY_ITEMS, Z_CRYSTALS_HELD_ITEMS);

pub const OTHER: &[u16] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64,
    68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91,
    92, 93, 94, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 116, 117, 118,
    119, 135, 136, 137, 213, 214, 215, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228,
    229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247,
    248, 249, 250, 251, 252, 253, 254, 255, 256, 257, 258, 259, 260, 261, 262, 263, 264, 265, 266,
    267, 268, 269, 270, 271, 272, 273, 274, 275, 276, 277, 278, 279, 280, 281, 282, 283, 284, 285,
    286, 287, 288, 289, 290, 291, 292, 293, 294, 295, 296, 297, 298, 299, 300, 301, 302, 303, 304,
    305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315, 316, 317, 318, 319, 320, 321, 322, 323,
    324, 325, 326, 327, 492, 493, 494, 495, 496, 497, 498, 499, 534, 535, 537, 538, 539, 540, 541,
    542, 543, 544, 545, 546, 547, 548, 549, 550, 551, 552, 553, 554, 555, 556, 557, 558, 559, 560,
    561, 562, 563, 564, 571, 572, 573, 576, 577, 580, 581, 582, 583, 584, 585, 586, 587, 588, 589,
    590, 639, 640, 644, 646, 647, 648, 649, 650, 656, 657, 658, 659, 660, 661, 662, 663, 664, 665,
    666, 667, 668, 669, 670, 671, 672, 673, 674, 675, 676, 677, 678, 679, 680, 681, 682, 683, 684,
    685, 699, 704, 710, 711, 715, 752, 753, 754, 755, 756, 757, 758, 759, 760, 761, 762, 763, 764,
    767, 768, 769, 770, 795, 796, 844, 846, 849, 851, 853, 854, 855, 856, 879, 880, 881, 882, 883,
    884, 904, 905, 906, 907, 908, 909, 910, 911, 912, 913, 914, 915, 916, 917, 918, 919, 920,
];

pub const MACHINE: &[u16] = &[
    328, 329, 330, 331, 332, 333, 334, 335, 336, 337, 338, 339, 340, 341, 342, 343, 344, 345, 346,
    347, 348, 349, 350, 351, 352, 353, 354, 355, 356, 357, 358, 359, 360, 361, 362, 363, 364, 365,
    366, 367, 368, 369, 370, 371, 372, 373, 374, 375, 376, 377, 378, 379, 380, 381, 382, 383, 384,
    385, 386, 387, 388, 389, 390, 391, 392, 393, 394, 395, 396, 397, 398, 399, 400, 401, 402, 403,
    404, 405, 406, 407, 408, 409, 410, 411, 412, 413, 414, 415, 416, 417, 418, 419, 618, 619, 620,
    690, 691, 692, 693, 694,
];

pub const KEY_ITEMS: &[u16] = &[
    216, 465, 466, 628, 629, 631, 632, 638, 705, 706, 765, 773, 797, 841, 842, 843, 845, 847, 850,
    857, 858, 860,
];

/// Items that exist in the data but cannot be legally obtained.
pub const UNRELEASED: &[u16] = &[
    5,   // Safari Ball
    16,  // Cherish Ball
    64,  // Fluffy Tail
    65,  // Blue Flute
    66,  // Yellow Flute
    67,  // Red Flute
    68,  // Black Flute
    69,  // White Flute
    70,  // Shoal Salt
    71,  // Shoal Shell
    103, // Old Amber
    111, // Odd Keystone
    164, // Razz Berry
    166, // Nanab Berry
    167, // Wepear Berry
    175, // Cornn Berry
    176, // Magost Berry
    177, // Rabuta Berry
    178, // Nomel Berry
    179, // Spelon Berry
    180, // Pamtre Berry
    181, // Watmel Berry
    182, // Durin Berry
    183, // Belue Berry
    215, // Macho Brace
    260, // Red Scarf
    261, // Blue Scarf
    262, // Pink Scarf
    263, // Green Scarf
    264, // Yellow Scarf
    499, // Sport Ball
    548, // Fire Gem
    549, // Water Gem
    550, // Electric Gem
    551, // Grass Gem
    552, // Ice Gem
    553, // Fighting Gem
    554, // Poison Gem
    555, // Ground Gem
    556, // Flying Gem
    557, // Psychic Gem
    558, // Bug Gem
    559, // Rock Gem
    560, // Ghost Gem
    561, // Dragon Gem
    562, // Dark Gem
    563, // Steel Gem
    576, // Dream Ball
    584, // Relic Copper
    585, // Relic Silver
    587, // Relic Vase
    588, // Relic Band
    589, // Relic Statue
    590, // Relic Crown
    699, // Discount Coupon
    715, // Fairy Gem
];

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, Clone, Copy, Default)]
pub struct SmItemStorage;

impl SmItemStorage {
    // All lists below are sorted ascending (enforced at compile time at the
    // bottom of this file), which allows `binary_search` lookups.

    pub const fn items_by_pouch(pouch: Gen7AlolaItemPouch) -> &'static [u16] {
        match pouch {
            Gen7AlolaItemPouch::Items => OTHER,
            Gen7AlolaItemPouch::KeyItems => KEY_ITEMS,
            Gen7AlolaItemPouch::TechnicalMachines => MACHINE,
            Gen7AlolaItemPouch::Medicine => MEDICINE,
            Gen7AlolaItemPouch::Berries => BERRIES,
            Gen7AlolaItemPouch::ZCrystals => Z_CRYSTALS_ALL,
        }
    }

    pub fn pouch_for(item_index: u16) -> Option<Gen7AlolaItemPouch> {
        Gen7AlolaItemPouch::iter()
            .find(|&ty| Self::items_by_pouch(ty).binary_search(&item_index).is_ok())
    }

    pub fn category_for(item_index: u16) -> Option<OpenhomeItemCategory> {
        Self::pouch_for(item_index).map(OpenhomeItemCategory::from)
    }

    pub const fn max_allowed_for_category(category: OpenhomeItemCategory) -> Option<u16> {
        match category {
            OpenhomeItemCategory::KeyItems
            | OpenhomeItemCategory::TechnicalMachines
            | OpenhomeItemCategory::ZCrystals => Some(1),
            OpenhomeItemCategory::Items
            | OpenhomeItemCategory::Medicine
            | OpenhomeItemCategory::Berries => Some(999),
            _ => None,
        }
    }

    pub fn availability_of(item_index: u16) -> Availability {
        if Self::pouch_for(item_index).is_none() {
            Availability::Unsupported
        } else {
            Availability::Obtainable
        }
    }
}

#[cfg(feature = "wasm")]
use pkm_rs_types::{JsResult, TsResult};

#[cfg(feature = "wasm")]
use tsify::Ts;

#[cfg(feature = "wasm")]
#[wasm_bindgen]
impl SmItemStorage {
    #[wasm_bindgen(js_name = maxAllowed)]
    pub fn max_allowed(item_index: u16) -> Option<u16> {
        Self::category_for(item_index).and_then(Self::max_allowed_for_category)
    }

    #[wasm_bindgen(js_name = availabilityOf)]
    pub fn availability_of_wasm(item_index: u16) -> TsResult<Availability> {
        Self::availability_of(item_index).try_into_ts()
    }

    #[wasm_bindgen(js_name = pouchIndexes)]
    pub fn pouch_indexes() -> Vec<u32> {
        Gen7AlolaItemPouch::iter().map(u32::from).collect()
    }

    #[wasm_bindgen(js_name = pouchName)]
    pub fn pouch_name(pouch_index: u32) -> Option<String> {
        Some(
            Gen7AlolaItemPouch::try_from_primitive(pouch_index)
                .ok()?
                .to_string(),
        )
    }

    #[wasm_bindgen(js_name = pouchForItem)]
    pub fn pouch_for_item(item_index: u16) -> JsResult<Option<Ts<Gen7AlolaItemPouch>>> {
        Self::pouch_for(item_index)
            .map(|pouch| pouch.try_into_ts())
            .transpose()
    }

    #[wasm_bindgen(js_name = pouchIndexForItem)]
    pub fn pouch_index_for_item(item_index: u16) -> Option<u32> {
        Self::pouch_for(item_index).map(u32::from)
    }

    #[cfg(feature = "wasm")]
    #[wasm_bindgen(js_name = pouchIndexToOpenHome)]
    pub fn pouch_index_to_openhome_category(pouch: u32) -> TsResult<OpenhomeItemCategory> {
        OpenhomeItemCategory::from(
            Gen7AlolaItemPouch::try_from(pouch).unwrap_or(Gen7AlolaItemPouch::Items),
        )
        .try_into_ts()
    }

    #[cfg(feature = "wasm")]
    #[wasm_bindgen(js_name = pouchIndexFromOpenHome)]
    pub fn pouch_index_from_openhome_category(
        openhome_category: Ts<OpenhomeItemCategory>,
    ) -> JsResult<Option<u32>> {
        Ok(Gen7AlolaItemPouch::from_openhome(openhome_category.to_rust()?).map(u32::from))
    }
}

const _: () = {
    assert!(is_strictly_ascending(MEDICINE));
    assert!(is_strictly_ascending(BERRIES));
    assert!(is_strictly_ascending(OTHER));
    assert!(is_strictly_ascending(MACHINE));
    assert!(is_strictly_ascending(Z_CRYSTALS_ALL));
    assert!(is_strictly_ascending(Z_CRYSTALS_HELD_ITEMS));
    assert!(is_strictly_ascending(Z_CRYSTALS_KEY_ITEMS));
    assert!(is_strictly_ascending(KEY_ITEMS));
    assert!(is_strictly_ascending(UNRELEASED));
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pouch_lookup() {
        assert_eq!(
            SmItemStorage::pouch_for(17),
            Some(Gen7AlolaItemPouch::Medicine)
        );
        assert_eq!(
            SmItemStorage::pouch_for(328),
            Some(Gen7AlolaItemPouch::TechnicalMachines)
        );
        assert_eq!(
            SmItemStorage::pouch_for(194),
            Some(Gen7AlolaItemPouch::Berries)
        );
        assert_eq!(SmItemStorage::pouch_for(9999), None);
    }

    #[test]
    fn category_lookup() {
        assert_eq!(
            SmItemStorage::category_for(17),
            Some(OpenhomeItemCategory::Medicine)
        );
        assert_eq!(
            SmItemStorage::category_for(328),
            Some(OpenhomeItemCategory::TechnicalMachines)
        );
        assert_eq!(
            SmItemStorage::category_for(194),
            Some(OpenhomeItemCategory::Berries)
        );
        assert_eq!(SmItemStorage::category_for(9999), None);
    }

    #[test]
    fn item_data_bit_layout() {
        let raw: u32 = 7 | (5 << 10) | (3 << 20) | 0x4000_0000;
        let item = ItemData::from_bits(raw);
        assert_eq!(item.item_id(), 7);
        assert_eq!(item.count(), 5);
        assert_eq!(item.free_space_index(), 3);
        assert!(item.is_new());
    }
}
