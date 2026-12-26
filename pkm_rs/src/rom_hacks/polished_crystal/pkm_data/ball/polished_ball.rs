use crate::rom_hacks::polished_crystal::pkm_data::ball::polished_ball::PolishedBall::Park;
use crate::rom_hacks::polished_crystal::utils::LazyBiMap;
use bimap::BiMap;
use pkm_rs_resources::ball::Ball;
use std::sync::LazyLock;

#[derive(Hash, Eq, PartialEq)]
pub enum PolishedBall {
    Park,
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
