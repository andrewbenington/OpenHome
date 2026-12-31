use arbitrary_int::u2;
use bimap::BiMap;
use std::collections::HashMap;
use std::sync::LazyLock;

pub(crate) type LazyMap<M, N> = LazyLock<HashMap<M, N>>;

pub(crate) type LazyBiMap<M, N> = LazyLock<BiMap<M, N>>;

pub fn u2(some_u8: u8) -> u2 {
  arbitrary_int::u2::new(some_u8)
}


