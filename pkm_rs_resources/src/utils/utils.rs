use bimap::BiMap;
use std::collections::HashMap;
use std::sync::LazyLock;

pub(crate) type LazyMap<M, N> = LazyLock<HashMap<M, N>>;

pub(crate) type LazyBiMap<M, N> = LazyLock<BiMap<M, N>>;