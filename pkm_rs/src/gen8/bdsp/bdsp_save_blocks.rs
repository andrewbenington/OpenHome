use pkm_rs_derive::assert_offset;
use pkm_rs_types::strings::SizedUtf16String;
use strum::{Display, EnumIter};
use zerocopy::{Immutable, IntoBytes, KnownLayout, LittleEndian, TryFromBytes};

use crate::bytes::ByteSpan;
use crate::result::{Error, Result};

pub trait ZerocopyBlock: TryFromBytes + Sized {
    const BLOCK_TYPE: BdspBlockType;

    fn try_read(bytes: &[u8]) -> Result<Self> {
        let span = Self::BLOCK_TYPE.range();
        Self::try_read_from_bytes(&bytes[span.range()]).or(Err(Error::BufferSize {
            requirement_source: Some(Self::BLOCK_TYPE.to_string()),
            expected: size_of::<Self>(),
            received: span.size(),
        }))
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Display, EnumIter)]
#[repr(u8)]
#[allow(unused)]
pub enum BdspBlockType {
    FlagWork = 0,
    Items = 1,
    UndergroundItems = 2,
    RegisteredItems = 3,
    PartyInfo = 4,
    BoxLayout = 5,
    BoxContents = 6,
    Config = 7,
    MyStatus = 8,
    PlayTime = 9,
    Contest = 10,
    ZukanData = 11,
    BattleTrainer = 12,
    MenuButtons = 13,
    FieldObjects = 14,
    Record = 15,
    Encounter = 16,
    Player = 17,
    SealDeco = 18,
    SealList = 19,
    Random = 20,
    FieldGimmick = 21,
    BerryTrees = 22,
    Poffins = 23,
    BattleTower = 24,
    SystemData = 25,
    Poketch = 26,
    Daycare = 27,
    UndergroundSave = 28,
    // GMS_DATA, PLAYER_NETWORK_DATA
    UnionRoomData = 29,
    ContestPhotoLangData = 30,
    ZukanSpinda = 31,
    // CON_PHOTO_EXT_DATA, GMS_POINT_HISTORY_EXT_DATA
    UndergroundCount = 32,
    // v1.1
    Record2 = 33,
    MysteryGiftSave = 34,
}

impl BdspBlockType {
    const fn range(&self) -> ByteSpan {
        match self {
            BdspBlockType::FlagWork => ByteSpan::new(0x00004, 0x055F0),
            BdspBlockType::Items => ByteSpan::new(0x0563C, 0x0BB80),
            BdspBlockType::UndergroundItems => ByteSpan::new(0x111BC, 0x02ED4),
            BdspBlockType::RegisteredItems => ByteSpan::new(0x14090, 0x00008),
            BdspBlockType::PartyInfo => ByteSpan::new(0x14098, 0x00812),
            BdspBlockType::BoxLayout => ByteSpan::new(0x148AA, 0x0064A),
            BdspBlockType::BoxContents => ByteSpan::new(0x14EF4, 0x652CA), // size calculated manually
            BdspBlockType::Config => ByteSpan::new(0x79B74, 0x00040),
            BdspBlockType::MyStatus => ByteSpan::new(0x79BB4, 0x00050),
            BdspBlockType::PlayTime => ByteSpan::new(0x79C04, 0x00004),
            BdspBlockType::Contest => ByteSpan::new(0x79C08, 0x00720),
            BdspBlockType::ZukanData => ByteSpan::new(0x7A328, 0x030B8),
            BdspBlockType::BattleTrainer => ByteSpan::new(0x7D3E0, 0x01618),
            BdspBlockType::MenuButtons => ByteSpan::new(0x7E9F8, 0x00044),
            BdspBlockType::FieldObjects => ByteSpan::new(0x7EA3C, 0x109A0),
            BdspBlockType::Record => ByteSpan::new(0x8F3DC, 0x005A0),
            BdspBlockType::Encounter => ByteSpan::new(0x8F97C, 0x00188),
            BdspBlockType::Player => ByteSpan::new(0x8FB04, 0x00080),
            BdspBlockType::SealDeco => ByteSpan::new(0x8FB84, 0x04288),
            BdspBlockType::SealList => ByteSpan::new(0x93E0C, 0x00960),
            BdspBlockType::Random => ByteSpan::new(0x9476C, 0x00630),
            BdspBlockType::FieldGimmick => ByteSpan::new(0x94D9C, 0x0000C),
            BdspBlockType::BerryTrees => ByteSpan::new(0x94DA8, 0x00808),
            BdspBlockType::Poffins => ByteSpan::new(0x955B0, 0x00644),
            BdspBlockType::BattleTower => ByteSpan::new(0x95BF4, 0x001B8),
            BdspBlockType::SystemData => ByteSpan::new(0x95DAC, 0x00138),
            BdspBlockType::Poketch => ByteSpan::new(0x95EE4, 0x0019C),
            BdspBlockType::Daycare => ByteSpan::new(0x96080, 0x002C0),
            BdspBlockType::UndergroundSave => ByteSpan::new(0x9A89C, 0x027A0),
            // GMS_DATA, PLAYER_NETWORK_DATA
            BdspBlockType::UnionRoomData => ByteSpan::new(0xCEA10, 0x0000C),
            BdspBlockType::ContestPhotoLangData => ByteSpan::new(0xCEA1C, 0x00018),
            BdspBlockType::ZukanSpinda => ByteSpan::new(0xCEA34, 0x00064),
            // CON_PHOTO_EXT_DATA, GMS_POINT_HISTORY_EXT_DATA
            BdspBlockType::UndergroundCount => ByteSpan::new(0xE8178, 0x00020),
            BdspBlockType::Record2 => ByteSpan::new(0xE9828, 0x003C0),
            BdspBlockType::MysteryGiftSave => ByteSpan::new(0xE9BE8, 0x02D68), // min size
        }
    }

    pub const fn offset(&self) -> usize {
        self.range().offset()
    }
}

#[derive(Debug, Clone, TryFromBytes, IntoBytes, KnownLayout, Immutable)]
#[repr(C, packed)]
pub struct MyStatus {
    pub trainer_name: SizedUtf16String<26>,
    _gap1: [u8; 2],
    pub trainer_id: zerocopy::U16<LittleEndian>,
    pub secret_id: zerocopy::U16<LittleEndian>,
    pub money: zerocopy::U32<LittleEndian>,
    pub gender_raw: u8,
    _gap2: [u8; 3],
    pub region_id: u8,
    pub badge_count: u8,
    pub trainer_view: u8,
    pub game_raw: u8,
    pub game_clear_raw: u8,
    _gap3: [u8; 3],
    pub body_type: u8,
    pub fashion: u8,
    _gap4: [u8; 2],
    pub starter_type: zerocopy::U32<LittleEndian>,
    pub ds_player_raw: u8,
    _gap5: [u8; 3],
    pub follow_index: zerocopy::U32<LittleEndian>,
    pub x: zerocopy::U32<LittleEndian>,
    pub y: zerocopy::U32<LittleEndian>,
    pub height: zerocopy::F32<LittleEndian>,
    pub rotation: zerocopy::F32<LittleEndian>,
}

impl ZerocopyBlock for MyStatus {
    const BLOCK_TYPE: BdspBlockType = BdspBlockType::MyStatus;
}

assert_offset!(MyStatus, trainer_id, 0x1C);
assert_offset!(MyStatus, money, 0x20);
assert_offset!(MyStatus, gender_raw, 0x24);
assert_offset!(MyStatus, region_id, 0x28);
assert_offset!(MyStatus, game_raw, 0x2B);
assert_offset!(MyStatus, body_type, 0x30);
assert_offset!(MyStatus, ds_player_raw, 0x38);
assert_offset!(MyStatus, height, 0x48);

#[derive(Debug, Clone, TryFromBytes, IntoBytes, KnownLayout, Immutable)]
#[repr(C, packed)]
pub struct Config {
    pub text_speed: zerocopy::U32<LittleEndian>,
    pub language: zerocopy::U32<LittleEndian>,
    pub is_kanji_raw: u8,
    _gap1: [u8; 3],
    pub frame: zerocopy::U32<LittleEndian>,
    pub battle_anims: zerocopy::U32<LittleEndian>,
    pub battle_style: zerocopy::U32<LittleEndian>,
    pub party_box: zerocopy::U32<LittleEndian>,
    pub nickname_prompt_raw: u8,
    _gap2: [u8; 3],
    pub gyro_toggle_raw: u8,
    _gap3: [u8; 3],
    pub camera_shake_fossil_raw: u8,
    _gap4: [u8; 3],
    pub camera_vertical: zerocopy::U32<LittleEndian>,
    pub camera_horizontal: zerocopy::U32<LittleEndian>,
    pub auto_report_raw: u8,
    _gap5: [u8; 3],
    pub input_mode: zerocopy::U32<LittleEndian>,
    pub show_nicknames_raw: u8,
    _gap6: [u8; 3],
    pub volume_bgm: u8,
    pub volume_sfx: u8,
    pub volume_voice: u8,
    _gap7: u8,
}

impl ZerocopyBlock for Config {
    const BLOCK_TYPE: BdspBlockType = BdspBlockType::Config;
}

assert_offset!(Config, frame, 0x0C);
assert_offset!(Config, nickname_prompt_raw, 0x1C);
assert_offset!(Config, gyro_toggle_raw, 0x20);
assert_offset!(Config, camera_shake_fossil_raw, 0x24);
assert_offset!(Config, camera_vertical, 0x28);
assert_offset!(Config, input_mode, 0x34);
assert_offset!(Config, volume_voice, 0x3E);
