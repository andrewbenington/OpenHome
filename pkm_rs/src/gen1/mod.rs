mod gen1_pokemon_index;

// these types are specialized to be compatible with zerocopy and should not be used outside the gen 1 code.
mod gen1_zerocopy;

#[cfg(feature = "wasm")]
mod gen1_boxes;
mod gen1_constants;
#[cfg(feature = "wasm")]
mod gen1_save;
#[cfg(feature = "wasm")]
mod gen1_save_intl;
#[cfg(feature = "wasm")]
mod gen1_save_jp;
mod gen1_string;
#[cfg(feature = "wasm")]
mod gen1_wasm;
mod pk1_buffer;
#[cfg(feature = "wasm")]
mod pk1_complete;
mod pk1_list;
mod pk1_stored;

pub use gen1_constants::*;
pub use gen1_string::{Gen1StringIntl, Gen1StringJp};
#[cfg(feature = "wasm")]
pub use pk1_complete::*;
pub use pk1_list::BoxFull;
pub use pk1_stored::{Pk1File, Pk1SingleListIntl, Pk1SingleListJp};
use static_assertions::const_assert;

use crate::gen1::pk1_buffer::Pk1BoxRaw;

const_assert!(PK1_BOXDATA_SIZE == size_of::<Pk1BoxRaw>());

#[cfg(feature = "wasm")]
type BoxIndex<const MAX: usize> = pkm_rs_types::BoundedUsize<MAX>;
#[cfg(feature = "wasm")]
type BoxSlot<const MAX: usize> = pkm_rs_types::BoundedUsize<MAX>;

#[cfg(feature = "wasm")]
type BoxIndexIntl = BoxIndex<{ BOX_COUNT_INTL - 1 }>;
#[cfg(feature = "wasm")]
type BoxSlotIntl = BoxSlot<MAX_BOX_SLOT_INTL>;

#[cfg(feature = "wasm")]
type BoxIndexJp = BoxIndex<{ BOX_COUNT_JP - 1 }>;
#[cfg(feature = "wasm")]
type BoxSlotJp = BoxSlot<MAX_BOX_SLOT_JP>;
