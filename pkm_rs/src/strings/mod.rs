mod gameboy_string_encoding;
pub use gameboy_string_encoding::{Gen1String, Gen1StringIntl, Gen1StringJp};

#[cfg(feature = "wasm")]
mod gen3_string;
#[cfg(feature = "wasm")]
pub use gen3_string::*;
