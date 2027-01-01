#[cfg(feature = "wasm")]
mod checksum;
#[cfg(feature = "wasm")]
mod encryption;
#[cfg(feature = "wasm")]
mod items;
mod rom_hacks;
mod saves;
mod strings;
mod util;

pub mod bytes;
pub mod convert_strategy;
pub mod extra_form;
pub mod format;
pub mod gen1;
#[cfg(feature = "wasm")]
pub mod gen3;
#[cfg(feature = "wasm")]
pub mod gen6;
#[cfg(feature = "wasm")]
pub mod gen7_alola;
// pub mod gen7_lgpe;
#[cfg(feature = "wasm")]
pub mod gen8;
pub mod gen9;
pub mod gen9_lza;
pub mod gen9_sv;
#[cfg(feature = "wasm")]
pub mod home;
pub mod location;
pub mod ohpkm;
pub mod result;
pub mod sectioned_data;
#[cfg(test)]
pub mod tests;
pub mod traits;

pub use rom_hacks::PluginIdentifier;

#[cfg(feature = "wasm")]
pub use strings::Gen3Strings;

extern crate static_assertions;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen(start)]
pub fn init() {
    console_error_panic_hook::set_once();
}
