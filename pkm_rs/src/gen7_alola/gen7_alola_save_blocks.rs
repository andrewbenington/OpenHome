use zerocopy::TryFromBytes;

use crate::gen7_alola::gen7_alola_save::SaveType;
use crate::result::{Error, Result};

#[derive(Debug, Clone, Copy)]
pub(crate) struct BlockRange {
    pub offset: u32,
    pub size: u32,
}

impl BlockRange {
    pub const fn new(offset: u32, size: u32) -> BlockRange {
        Self { offset, size }
    }

    pub const fn offset(&self) -> usize {
        self.offset as usize
    }

    pub const fn size(&self) -> usize {
        self.size as usize
    }
}

pub trait ZerocopyBlock: TryFromBytes + Sized {
    const RANGE: BlockRange;

    fn try_read(bytes: &[u8]) -> Result<Self> {
        let (offset, size) = (Self::RANGE.offset(), Self::RANGE.size());
        Self::try_read_from_bytes(&bytes[offset..offset + size]).or(Err(Error::BufferSize {
            requirement_source: Some("Gen 7 Save Block".to_owned()),
            expected: size_of::<Self>(),
            received: bytes.len(),
        }))
    }
}

pub enum Gen7BlockType {
    MyItem = 0,
    Situation = 1,
    RandomGroup = 2,
    MyStatus = 3,
    PokePartySave = 4,
    EventWork = 5,
    ZukanData = 6,
    GtsData = 7,
    UnionPokemon = 8,
    Misc = 9,
    FieldMenu = 10,
    ConfigSave = 11,
    GameTime = 12,
    Box = 13,
    BoxPokemon = 14,
    ResortSave = 15,
    PlayTime = 16,
    FieldMoveModelSave = 17,
    Fashion = 18,
    JoinFestaPersonalSave1 = 19,
    JoinFestaPersonalSave2 = 20,
    JoinFestaDataSave = 21,
    BerrySpot = 22,
    FishingSpot = 23,
    LiveMatchData = 24,
    BattleSpotData = 25,
    PokeFinderSave = 26,
    MysteryGiftSave = 27,
    Record = 28,
    ValidationSave = 29,
    GameSyncSave = 30,
    PokeDiarySave = 31,
    BattleInstSave = 32,
    Sodateya = 33,
    WeatherSave = 34,
    QrReaderSaveData = 35,
    TurtleSalmonSave = 36,
}

impl Gen7BlockType {
    const fn range_sun_moon(&self) -> BlockRange {
        match self {
            Self::MyItem => BlockRange::new(0x00000, 0x00DE0),
            Self::Situation => BlockRange::new(0x00E00, 0x0007C),
            Self::RandomGroup => BlockRange::new(0x01000, 0x00014),
            Self::MyStatus => BlockRange::new(0x01200, 0x000C0),
            Self::PokePartySave => BlockRange::new(0x01400, 0x0061C),
            Self::EventWork => BlockRange::new(0x01C00, 0x00E00),
            Self::ZukanData => BlockRange::new(0x02A00, 0x00F78),
            Self::GtsData => BlockRange::new(0x03A00, 0x00228),
            Self::UnionPokemon => BlockRange::new(0x03E00, 0x00104),
            Self::Misc => BlockRange::new(0x04000, 0x00200),
            Self::FieldMenu => BlockRange::new(0x04200, 0x00020),
            Self::ConfigSave => BlockRange::new(0x04400, 0x00004),
            Self::GameTime => BlockRange::new(0x04600, 0x00058),
            Self::Box => BlockRange::new(0x04800, 0x005E6),
            Self::BoxPokemon => BlockRange::new(0x04E00, 0x36600),
            Self::ResortSave => BlockRange::new(0x3B400, 0x0572C),
            Self::PlayTime => BlockRange::new(0x40C00, 0x00008),
            Self::FieldMoveModelSave => BlockRange::new(0x40E00, 0x01080),
            Self::Fashion => BlockRange::new(0x42000, 0x01A08),
            Self::JoinFestaPersonalSave1 => BlockRange::new(0x43C00, 0x06408),
            Self::JoinFestaPersonalSave2 => BlockRange::new(0x4A200, 0x06408),
            Self::JoinFestaDataSave => BlockRange::new(0x50800, 0x03998),
            Self::BerrySpot => BlockRange::new(0x54200, 0x00100),
            Self::FishingSpot => BlockRange::new(0x54400, 0x00100),
            Self::LiveMatchData => BlockRange::new(0x54600, 0x10528),
            Self::BattleSpotData => BlockRange::new(0x64C00, 0x00204),
            Self::PokeFinderSave => BlockRange::new(0x65000, 0x00B60),
            Self::MysteryGiftSave => BlockRange::new(0x65C00, 0x03F50),
            Self::Record => BlockRange::new(0x69C00, 0x00358),
            Self::ValidationSave => BlockRange::new(0x6A000, 0x00728),
            Self::GameSyncSave => BlockRange::new(0x6A800, 0x00200),
            Self::PokeDiarySave => BlockRange::new(0x6AA00, 0x00718),
            Self::BattleInstSave => BlockRange::new(0x6B200, 0x001FC),
            Self::Sodateya => BlockRange::new(0x6B400, 0x00200),
            Self::WeatherSave => BlockRange::new(0x6B600, 0x00120),
            Self::QrReaderSaveData => BlockRange::new(0x6B800, 0x001C8),
            Self::TurtleSalmonSave => BlockRange::new(0x6BA00, 0x00200),
        }
    }

    const fn range_ultra_sun_moon(&self) -> BlockRange {
        match self {
            Self::MyItem => BlockRange::new(0x00000, 0x00E28),
            Self::Situation => BlockRange::new(0x01000, 0x0007C),
            Self::RandomGroup => BlockRange::new(0x01200, 0x00014),
            Self::MyStatus => BlockRange::new(0x01400, 0x000C0),
            Self::PokePartySave => BlockRange::new(0x01600, 0x0061C),
            Self::EventWork => BlockRange::new(0x01E00, 0x00E00),
            Self::ZukanData => BlockRange::new(0x02C00, 0x00F78),
            Self::GtsData => BlockRange::new(0x03C00, 0x00228),
            Self::UnionPokemon => BlockRange::new(0x04000, 0x0030C),
            Self::Misc => BlockRange::new(0x04400, 0x001FC),
            Self::FieldMenu => BlockRange::new(0x04600, 0x0004C),
            Self::ConfigSave => BlockRange::new(0x04800, 0x00004),
            Self::GameTime => BlockRange::new(0x04A00, 0x00058),
            Self::Box => BlockRange::new(0x04C00, 0x005E6),
            Self::BoxPokemon => BlockRange::new(0x05200, 0x36600),
            Self::ResortSave => BlockRange::new(0x3B800, 0x0572C),
            Self::PlayTime => BlockRange::new(0x41000, 0x00008),
            Self::FieldMoveModelSave => BlockRange::new(0x41200, 0x01218),
            Self::Fashion => BlockRange::new(0x42600, 0x01A08),
            Self::JoinFestaPersonalSave1 => BlockRange::new(0x44200, 0x06408),
            Self::JoinFestaPersonalSave2 => BlockRange::new(0x4A800, 0x06408),
            Self::JoinFestaDataSave => BlockRange::new(0x50E00, 0x03998),
            Self::BerrySpot => BlockRange::new(0x54800, 0x00100),
            Self::FishingSpot => BlockRange::new(0x54A00, 0x00100),
            Self::LiveMatchData => BlockRange::new(0x54C00, 0x10528),
            Self::BattleSpotData => BlockRange::new(0x65200, 0x00204),
            Self::PokeFinderSave => BlockRange::new(0x65600, 0x00B60),
            Self::MysteryGiftSave => BlockRange::new(0x66200, 0x03F50),
            Self::Record => BlockRange::new(0x6A200, 0x00358),
            Self::ValidationSave => BlockRange::new(0x6A600, 0x00728),
            Self::GameSyncSave => BlockRange::new(0x6AE00, 0x00200),
            Self::PokeDiarySave => BlockRange::new(0x6B000, 0x00718),
            Self::BattleInstSave => BlockRange::new(0x6B800, 0x001FC),
            Self::Sodateya => BlockRange::new(0x6BA00, 0x00200),
            Self::WeatherSave => BlockRange::new(0x6BC00, 0x00120),
            Self::QrReaderSaveData => BlockRange::new(0x6BE00, 0x001C8),
            Self::TurtleSalmonSave => BlockRange::new(0x6C000, 0x00200),
        }
    }

    pub const fn range(&self, save_type: SaveType) -> BlockRange {
        match save_type {
            SaveType::SunMoon => self.range_sun_moon(),
            SaveType::UltraSunMoon => self.range_ultra_sun_moon(),
        }
    }
}
