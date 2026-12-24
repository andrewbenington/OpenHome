use crate::gen8::bdsp::{BdspSave, SAVE_SIZE_BYTES_V1_1, SAVE_SIZE_BYTES_V1_3};
use crate::result::Result;

use pkm_rs_types::read_u16_le;
use serde::Serialize;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = LumiPlatSaveRust))]
#[derive(Serialize, Debug, Clone)]
pub struct LumiPlatSave(pub(super) BdspSave);

impl LumiPlatSave {
    pub fn from_bytes(bytes: Box<[u8]>) -> Result<Self> {
        Ok(Self(BdspSave::from_bytes(bytes)?))
    }

    pub const fn is_save(bytes: &[u8]) -> bool {
        matches!(bytes.len(), SAVE_SIZE_BYTES_V1_1 | SAVE_SIZE_BYTES_V1_3)
            && matches!(read_u16_le!(bytes, 0), 0 | 0x103 | 0x134)
    }
}
