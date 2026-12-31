use crate::rom_hacks::polished_crystal::pkm_data::ball::polished_ball::PolishedBall::Park;
use crate::rom_hacks::polished_crystal::utils::LazyBiMap;
use bimap::BiMap;
use pkm_rs_resources::ball::{Ball, BALL_COUNT};
use std::sync::LazyLock;
use getrandom::rand_core::Rng;
use num_enum::{FromPrimitive, IntoPrimitive};
use rand::RngExt;
use serde::Serialize;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[derive(Hash, Eq, PartialEq, Debug, Default, Clone, Copy, IntoPrimitive, FromPrimitive,
        Serialize)]
#[repr(u8)]
pub enum PolishedBall {
    Park = 0,

    #[default]
    Poke,
    Great,
    Ultra,
    Master,
    Safari,
    Level,
    Lure,
    Moon,
    Friend,
    Fast,
    Heavy,
    Love,
    Repeat,
    Timer,
    Nest,
    Net,
    Dive,
    Luxury,
    Heal,
    Quick,
    Dusk,
    Dream,
    Premier,
    Cherish,
}

#[cfg(feature = "randomize")]
impl Randomize for PolishedBall {
    fn randomized<R: Rng>(rng: &mut R) -> Self {
        PolishedBall::from(rng.random_range(0..BALL_COUNT) as u8)
    }
}

pub const POLISHED_TO_NATIONAL_BALL_BI_MAPPING: LazyBiMap<PolishedBall, Ball> =
    LazyLock::new(|| {
        BiMap::from_iter([
            (Park, Ball::None),
            (PolishedBall::Poke, Ball::Poke),
            (PolishedBall::Great, Ball::Great),
            (PolishedBall::Ultra, Ball::Ultra),
            (PolishedBall::Master, Ball::Master),
            (PolishedBall::Safari, Ball::Safari),
            (PolishedBall::Level, Ball::Level),
            (PolishedBall::Lure, Ball::Lure),
            (PolishedBall::Moon, Ball::Moon),
            (PolishedBall::Friend, Ball::Friend),
            (PolishedBall::Fast, Ball::Fast),
            (PolishedBall::Heavy, Ball::Heavy),
            (PolishedBall::Love, Ball::Love),
            (PolishedBall::Repeat, Ball::Repeat),
            (PolishedBall::Timer, Ball::Timer),
            (PolishedBall::Nest, Ball::Nest),
            (PolishedBall::Net, Ball::Net),
            (PolishedBall::Dive, Ball::Dive),
            (PolishedBall::Luxury, Ball::Luxury),
            (PolishedBall::Heal, Ball::Heal),
            (PolishedBall::Quick, Ball::Quick),
            (PolishedBall::Dusk, Ball::Dusk),
            (PolishedBall::Dream, Ball::Dream),
            (PolishedBall::Premier, Ball::Premier),
            (PolishedBall::Cherish, Ball::Cherish),
        ])
    });

impl From<Ball> for PolishedBall {
    fn from(value: Ball) -> Self {
        *POLISHED_TO_NATIONAL_BALL_BI_MAPPING.get_by_right(&value).unwrap_or(&PolishedBall::Poke)
    }
}

impl From<PolishedBall> for Ball {
    fn from(value: PolishedBall) -> Self {
        *POLISHED_TO_NATIONAL_BALL_BI_MAPPING.get_by_left(&value).unwrap_or(&Ball::Poke)
    }
}