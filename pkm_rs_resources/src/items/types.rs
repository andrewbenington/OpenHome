use std::fmt::Debug;
use std::num::NonZeroU16;

use num_enum::TryFromPrimitive;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

use serde::{Serialize, Serializer};

use crate::items::{items_gen1, items_gen2, items_gen3, items_modern};

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Item(NonZeroU16);

impl Item {
    pub const fn new(index: u16) -> Option<Item> {
        if (index as usize) > items_modern::ALL_ITEMS.len() {
            return None;
        }
        match NonZeroU16::new(index) {
            Some(inner) => Some(Item(inner)),
            None => None,
        }
    }

    /// # Safety
    ///
    /// - `index` must be greater than zero and at most the maximum item index supported by this version of the library.
    pub const unsafe fn new_unchecked(index: u16) -> Item {
        unsafe { Item(NonZeroU16::new_unchecked(index)) }
    }

    pub const fn get(&self) -> u16 {
        self.0.get()
    }

    pub const fn get_metadata(&self) -> &ItemMetadata {
        &items_modern::ALL_ITEMS[(self.get() - 1) as usize]
    }

    pub const fn to_le_bytes(self) -> [u8; 2] {
        self.get().to_le_bytes()
    }

    pub const fn is_mega_stone(self) -> bool {
        let index = self.get();

        (index >= (ItemIndex::Gengarite as u16) && index <= (ItemIndex::Latiosite as u16))
            || (index >= (ItemIndex::Swampertite as u16)
                && index <= (ItemIndex::Beedrillite as u16))
            || (index >= (ItemIndex::Clefablite as u16) && index <= (ItemIndex::Falinksite as u16))
            || (index >= (ItemIndex::RaichuniteX as u16)
                && index <= (ItemIndex::Glimmoranite as u16))
    }

    pub const fn is_z_crystal(self) -> bool {
        let index = self.get();

        (index >= (ItemIndex::NormaliumZHeld as u16) && index <= (ItemIndex::PikaniumZHeld as u16))
            || (index >= (ItemIndex::DecidiumZHeld as u16)
                && index <= (ItemIndex::PikashuniumZHeld as u16))
            || (index >= (ItemIndex::SolganiumZHeld as u16)
                && index <= (ItemIndex::KommoniumZKey as u16))
    }

    pub const fn is_mail(self) -> bool {
        matches!(self.get(), 137..=148) // Greet Mail to Bridge Mail M
    }

    pub const fn is_berry(self) -> bool {
        matches!(self.get(), 149..=212 | 686..=688 | 861..=866 | 1754 | 2651..=2683)
    }

    pub const fn is_tm(self) -> bool {
        matches!(self.get(), 328..=419 | 618..=620 | 690..=694 | 1230)
    }

    pub const fn is_tr(self) -> bool {
        matches!(self.get(), 1130..=1229)
    }

    pub const fn is_hm(self) -> bool {
        matches!(self.get(), 420..=427 | 737)
    }

    pub const fn is_gem(self) -> bool {
        matches!(self.get(), 548..=564 | 715)
    }

    pub const fn is_species_candy(self) -> bool {
        matches!(self.get(), 978..=1057)
    }

    pub const fn is_curry_ingredient(self) -> bool {
        matches!(self.get(), 1084..=1099 | 1256..=1264)
    }

    pub const fn is_mint(self) -> bool {
        matches!(self.get(), 1231..=1251)
    }

    pub const fn is_dynamax_crystal(self) -> bool {
        matches!(self.get(), 1279..=1578)
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[allow(clippy::missing_const_for_fn)]
impl Item {
    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = fromIndex))]
    pub fn from_index(val: u16) -> Option<Item> {
        Item::new(val)
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn index(&self) -> u16 {
        self.get()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn name(&self) -> String {
        self.get_metadata().name.to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen)]
    pub fn equals(&self, other: &Item) -> bool {
        self.0 == other.0
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = getMetadata))]
    pub fn get_metadata_js(&self) -> ItemMetadata {
        *self.get_metadata()
    }
}

impl Default for Item {
    fn default() -> Self {
        Self(unsafe { NonZeroU16::new_unchecked(1) })
    }
}

impl Serialize for Item {
    fn serialize<S>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.get_metadata().name)
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Clone, Copy)]
pub struct ItemMetadata {
    pub id: usize,
    pub(crate) name: &'static str,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[allow(clippy::missing_const_for_fn)]
impl ItemMetadata {
    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn name(&self) -> String {
        self.name.to_owned()
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Clone, Copy)]
pub struct ItemMetadataPastGen {
    pub id: usize,
    pub modern_id: Option<usize>,
    pub(crate) name: &'static str,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[allow(clippy::missing_const_for_fn)]
impl ItemMetadataPastGen {
    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn name(&self) -> String {
        self.name.to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = toModern))]
    pub fn to_modern(&self) -> Option<Item> {
        if let Some(modern_id) = self.modern_id {
            Item::new(modern_id as u16)
        } else {
            None
        }
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
// There are no held items in gen 1, but this represents what they become
// when traded to gen 2
pub struct ItemGen1(NonZeroU16);

impl ItemGen1 {
    pub fn new(index: u16) -> Option<ItemGen1> {
        if (index as usize) > items_gen1::ALL_ITEMS_GEN1.len() {
            return None;
        }
        NonZeroU16::new(index).map(ItemGen1)
    }

    /// # Safety
    ///
    /// - `index` must be greater than zero and at most the maximum item index supported by this version of the library.
    pub const unsafe fn new_unchecked(index: u16) -> ItemGen1 {
        unsafe { ItemGen1(NonZeroU16::new_unchecked(index)) }
    }

    pub const fn get(&self) -> u16 {
        self.0.get()
    }

    pub const fn get_metadata(&self) -> &ItemMetadataPastGen {
        items_gen1::ALL_ITEMS_GEN1[(self.get() - 1) as usize]
    }

    pub const fn to_le_bytes(self) -> [u8; 2] {
        self.get().to_le_bytes()
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[allow(clippy::missing_const_for_fn)]
impl ItemGen1 {
    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = fromIndex))]
    pub fn from_index(val: u16) -> Option<Self> {
        Self::new(val)
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn index(&self) -> u16 {
        self.get()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn name(&self) -> String {
        self.get_metadata().name.to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen)]
    pub fn equals(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = toModern))]
    pub fn to_modern(&self) -> Option<Item> {
        self.get_metadata().to_modern()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = fromModern))]
    pub fn from_modern_js(modern_index: u16) -> Option<Self> {
        Self::from_modern_index(modern_index)
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct ItemGen2(NonZeroU16);

impl ItemGen2 {
    pub fn new(index: u16) -> Option<Self> {
        if (index as usize) > items_gen2::ALL_ITEMS_GEN2.len() {
            return None;
        }
        NonZeroU16::new(index).map(Self)
    }

    /// # Safety
    ///
    /// - `index` must be greater than zero and at most the maximum item index supported by this version of the library.
    pub const unsafe fn new_unchecked(index: u16) -> Self {
        unsafe { Self(NonZeroU16::new_unchecked(index)) }
    }

    pub const fn get(&self) -> u16 {
        self.0.get()
    }

    pub const fn get_metadata(&self) -> &ItemMetadataPastGen {
        items_gen2::ALL_ITEMS_GEN2[(self.get() - 1) as usize]
    }

    pub const fn to_le_bytes(self) -> [u8; 2] {
        self.get().to_le_bytes()
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[allow(clippy::missing_const_for_fn)]
impl ItemGen2 {
    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = fromIndex))]
    pub fn from_index(val: u16) -> Option<Self> {
        Self::new(val)
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn index(&self) -> u16 {
        self.get()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn name(&self) -> String {
        self.get_metadata().name.to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen)]
    pub fn equals(&self, other: &Self) -> bool {
        self.0 == other.0
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = toModern))]
    pub fn to_modern(&self) -> Option<Item> {
        self.get_metadata().to_modern()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = fromModern))]
    pub fn from_modern_js(modern_index: u16) -> Option<Self> {
        Self::from_modern_index(modern_index)
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct ItemGen3(NonZeroU16);

impl ItemGen3 {
    pub fn new(index: u16) -> Option<Self> {
        if (index as usize) > items_gen3::ALL_ITEMS_GEN3.len() {
            return None;
        }
        NonZeroU16::new(index).map(Self)
    }

    /// # Safety
    ///
    /// - `index` must be greater than zero and at most the maximum item index supported by this version of the library.
    pub const unsafe fn new_unchecked(index: u16) -> Self {
        unsafe { Self(NonZeroU16::new_unchecked(index)) }
    }

    pub const fn get(&self) -> u16 {
        self.0.get()
    }

    pub const fn get_metadata(&self) -> &ItemMetadataPastGen {
        items_gen3::ALL_ITEMS_GEN3[(self.get() - 1) as usize]
    }

    pub const fn to_le_bytes(self) -> [u8; 2] {
        self.get().to_le_bytes()
    }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[allow(clippy::missing_const_for_fn)]
impl ItemGen3 {
    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = fromIndex))]
    pub fn from_index(val: u16) -> Option<Self> {
        Self::new(val)
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn index(&self) -> u16 {
        self.get()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
    pub fn name(&self) -> String {
        self.get_metadata().name.to_owned()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen)]
    pub fn equals(&self, other: &ItemGen3) -> bool {
        self.0 == other.0
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = toModern))]
    pub fn to_modern(&self) -> Option<Item> {
        self.get_metadata().to_modern()
    }

    #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = fromModern))]
    pub fn from_modern_js(modern_index: u16) -> Option<Self> {
        Self::from_modern_index(modern_index)
    }
}

impl Serialize for ItemGen3 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.0.serialize(serializer)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, TryFromPrimitive)]
#[repr(u16)]
pub enum ItemIndex {
    EscapeRope = 78,
    OddKeystone = 111,
    ExpShare = 216,

    SecretPotion = 464,
    SecretKey = 467,
    RageCandyBar = 504,
    RedOrb = 534,
    BlueOrb = 535,
    EnigmaStone = 536,

    Xtransceiver = 621,
    RevealGlass = 638,

    Gengarite = 656,
    Latiosite = 685,

    MegaGlove = 717,

    Swampertite = 752,
    Beedrillite = 770,

    EonFlute = 775,

    NormaliumZHeld = 776,
    PikaniumZHeld = 794,
    DecidiumZHeld = 798,
    PikashuniumZHeld = 836,

    FairyMemory = 920,

    SolganiumZHeld = 921,
    UltranecroziumZHeld = 923,
    UltranecroziumZKey = 929,
    KommoniumZKey = 932,

    RotoCatch = 959,

    MagmarCandy = 1057,

    RustedSword = 1103,
    RustedShield = 1104,

    DynamaxCrystalAql7235 = 1578,
    MarkCharm = 1589,
    ReinsOfUnity3 = 1607,
    AdamantCrystal = 1777,
    LustrousGlobe = 1778,
    GriseousCore = 1779,
    DsSounds = 1822,
    LegendPlate = 1828,

    YellowDish = 2400,
    GlimmeringCharm = 2481,
    BriarsBook = 2557,

    Clefablite = 2559,
    Greninjite = 2577,
    Zygardite = 2584,
    Falinksite = 2587,

    RaichuniteX = 2635,
    Glimmoranite = 2650,
}

impl PartialEq<ItemIndex> for Item {
    fn eq(&self, other: &ItemIndex) -> bool {
        self.get() == *other as u16
    }
}

impl PartialEq<u16> for ItemIndex {
    fn eq(&self, other: &u16) -> bool {
        *self as u16 == *other
    }
}

impl PartialOrd<u16> for ItemIndex {
    fn partial_cmp(&self, other: &u16) -> Option<std::cmp::Ordering> {
        (*self as u16).partial_cmp(other)
    }
}
impl PartialEq<ItemIndex> for u16 {
    fn eq(&self, other: &ItemIndex) -> bool {
        *self == *other as u16
    }
}

impl PartialOrd<ItemIndex> for u16 {
    fn partial_cmp(&self, other: &ItemIndex) -> Option<std::cmp::Ordering> {
        self.partial_cmp(&(*other as u16))
    }
}

pub fn is_mega_stone(item_index: u16) -> bool {
    (item_index >= ItemIndex::Gengarite && item_index <= ItemIndex::Latiosite)
        || (item_index >= ItemIndex::Swampertite && item_index <= ItemIndex::Beedrillite)
        || (item_index >= ItemIndex::Clefablite && item_index <= ItemIndex::Falinksite)
        || (item_index >= ItemIndex::RaichuniteX && item_index <= ItemIndex::Glimmoranite)
}
