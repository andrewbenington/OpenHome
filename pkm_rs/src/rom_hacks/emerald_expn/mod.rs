/*
    This module is for Emerald Expansion-based ROM hacks that do not change the save or PKM structure compared to the base project.
    ROM hacks that have different save or PKM structures (changed, or significantly outdated) should have their own save and PKM code.

    Based on: https://github.com/rh-hideout/pokeemerald-expansion/tree/expansion/1.18.0
*/

mod conversion;
#[cfg(feature = "wasm")]
mod pk3expn;
#[cfg(feature = "wasm")]
mod pk3expn_buffer;
mod pk3expn_zerocopy;
#[cfg(feature = "wasm")]
mod wasm;

pub(crate) const BOX_SIZE: usize = 80;
pub(crate) const PARTY_SIZE: usize = 100;
