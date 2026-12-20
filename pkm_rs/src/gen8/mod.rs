use pkm_rs_resources::abilities::AbilityIndexBounded;
use pkm_rs_resources::ribbons::ModernRibbon;
use pkm_rs_types::strings::SizedUtf16String;

pub mod bdsp;
mod pk8_pb8_buffer;
pub mod swsh;

const MAX_ABILITY_INDEX: u16 = 267; // As One (Calyrex Shadow Rider)
pub const MAX_RIBBON_SWSH_BDSP: usize = ModernRibbon::TowerMaster as usize;
const BOX_NAME_LENGTH: usize = 34;

pub type Gen8AbilityIndex = AbilityIndexBounded<MAX_ABILITY_INDEX>;
type BoxName = SizedUtf16String<BOX_NAME_LENGTH>;
