use std::collections::HashMap;
use std::sync::LazyLock;
use bimap::BiMap;


pub(crate) type LazyBiMap<M, N> = LazyLock<BiMap<M, N>>;