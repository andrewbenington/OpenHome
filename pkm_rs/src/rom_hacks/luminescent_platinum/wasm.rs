use super::Pb8Lumi;
use crate::gen8::bdsp::Pb8;
use crate::ohpkm::OhpkmV2;
use crate::result::Result;
use crate::rom_hacks::luminescent_platinum::LumiPlatSave;
use crate::traits::PkmBytes;

use wasm_bindgen::prelude::*;

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_class = "Pb8LumiWasm")]
#[allow(clippy::missing_const_for_fn)]
impl Pb8Lumi {
    #[wasm_bindgen(js_name = "fromPb8Wasm")]
    pub fn from_pb8_wasm(v: &Pb8) -> Self {
        Self(*v)
    }

    #[wasm_bindgen(js_name = toOhpkm)]
    pub fn to_ohpkm(self) -> Result<OhpkmV2> {
        OhpkmV2::convert_with_backup(&self, &self.to_party_bytes())
    }
}

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_class = "LumiPlatSaveRust")]
#[allow(clippy::missing_const_for_fn)]
impl LumiPlatSave {
    #[wasm_bindgen(js_name = isValidSave)]
    pub fn is_valid_save_wasm(bytes: &[u8]) -> bool {
        Self::is_save(bytes)
    }
}
