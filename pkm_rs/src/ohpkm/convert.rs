#[cfg(feature = "wasm")]
mod pa9_convert;
#[cfg(feature = "wasm")]
mod pb8_convert;
#[cfg(feature = "wasm")]
mod ph4_convert;
#[cfg(feature = "wasm")]
mod pk1_convert;
#[cfg(feature = "wasm")]
mod pk3_convert;
#[cfg(feature = "wasm")]
mod pk6_convert;
#[cfg(feature = "wasm")]
mod pk7_convert;
#[cfg(feature = "wasm")]
mod pk8_convert;
#[cfg(feature = "wasm")]
mod pk9_convert;

use crate::convert_strategy::ConvertStrategy;
use crate::ohpkm::data_sections::GameboyData;
use crate::ohpkm::data_sections::LearnedMoves;
use crate::ohpkm::data_sections::LegendsArceusData;
use crate::ohpkm::data_sections::LegendsZaData;
use crate::ohpkm::data_sections::PluginData;
use crate::ohpkm::data_sections::ScarletVioletData;
use crate::ohpkm::data_sections::SwordShieldData;
use crate::ohpkm::data_sections::pkm_bytes::StoredPkmBytes;
use crate::result::Result;

use super::data_sections::{Gen67Data, MainDataV2};

pub trait OhpkmConvert: Sized {
    fn to_main_data(&self) -> MainDataV2;

    fn to_gameboy_data(&self) -> Option<GameboyData> {
        None
    }

    fn to_gen_67_data(&self) -> Option<Gen67Data> {
        None
    }

    fn to_swsh_data(&self) -> Option<SwordShieldData> {
        None
    }

    fn to_la_data(&self) -> Option<LegendsArceusData> {
        None
    }

    fn to_sv_data(&self) -> Option<ScarletVioletData> {
        None
    }

    fn to_lza_data(&self) -> Option<LegendsZaData> {
        None
    }

    fn to_learned_moves(&self) -> Option<LearnedMoves> {
        None
    }

    fn to_plugin_data(&self) -> Option<PluginData> {
        None
    }

    // when implementing future functions, also update OhpkmV2::convert_without_backup

    fn from_ohpkm(ohpkm: &super::OhpkmV2, strategy: ConvertStrategy) -> Result<Self>;

    fn bytes_to_stored(bytes: &[u8]) -> Result<StoredPkmBytes>;
}
