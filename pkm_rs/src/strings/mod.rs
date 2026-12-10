#[cfg(feature = "wasm")]
mod gameboy_string_encoding;
#[cfg(feature = "wasm")]
pub use gameboy_string_encoding::Gen1StringIntl;

#[cfg(feature = "wasm")]
mod gen3_string;
#[cfg(feature = "wasm")]
pub use gen3_string::*;
