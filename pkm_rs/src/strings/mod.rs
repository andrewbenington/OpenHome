// #[cfg(feature = "wasm")]
// mod gameboy;
#[cfg(feature = "wasm")]
mod gameboy_string_encoding;
#[cfg(feature = "wasm")]
pub use gameboy_string_encoding::Gen1StringIntl;

#[cfg(feature = "wasm")]
mod gen3;
#[cfg(feature = "wasm")]
pub use gen3::*;

// mod gen4;

// mod gen5;
// pub use gen5::Gen5String;
