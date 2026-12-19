use num_enum::{FromPrimitive, TryFromPrimitive};
use strum_macros;

#[derive(Clone, Copy, Eq, PartialEq, strum_macros::EnumProperty, Debug, Hash, FromPrimitive)]
#[repr(u16)]
pub enum PolishedCrystalMove {
    #[default]
    #[strum(props(polishedPP = 00, faithfulPP = 00))]
    None = 0,

    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Acrobatics = 1,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    KarateChop,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    DoubleSlap,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    AerialAce,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    DragonClaw,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    PayDay,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    FirePunch,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    IcePunch,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Thunderpunch,
    #[strum(props(polishedPP = 35, faithfulPP = 35))]
    Scratch,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    XScissor,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    NightSlash,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    AirSlash,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    SwordsDance,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    Cut,
    #[strum(props(polishedPP = 35, faithfulPP = 35))]
    Gust,
    #[strum(props(polishedPP = 35, faithfulPP = 35))]
    WingAttack,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    SuckerPunch,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Fly,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Dazzlingleam,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    VoltSwitch,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    VineWhip,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Stomp,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    DoubleKick,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    FlareBlitz,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    StoneEdge,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    FocusBlast,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    ToxicSpikes,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Headbutt,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    HornAttack,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Trick,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Hex,
    #[strum(props(polishedPP = 35, faithfulPP = 35))]
    Tackle,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    BodySlam,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Wrap,
    #[strum(props(polishedPP = 15, faithfulPP = 20))]
    TakeDown,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Thrash,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    DoubleEdge,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Hail,
    #[strum(props(polishedPP = 35, faithfulPP = 35))]
    PoisonSting,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    UTurn,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    PinMissile,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    Leer,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    Bite,
    #[strum(props(polishedPP = 40, faithfulPP = 40))]
    Growl,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Roar,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Sing,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Supersonic,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    SonicBoom,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Disable,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    Acid,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    Ember,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Flamethrower,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    CalmMind,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    WaterGun,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    HydroPump,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Surf,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    IceBeam,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    Blizzard,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Psybeam,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    BubbleBeam,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    AuroraBeam,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    HyperBeam,
    #[strum(props(polishedPP = 35, faithfulPP = 35))]
    Peck,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    DrillPeck,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    CloseCombat,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    LowKick,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Counter,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    SeismicToss,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Strength,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    Absorb,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    MegaDrain,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    LeechSeed,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Growth,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    RazorLeaf,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    SolarBeam,
    #[strum(props(polishedPP = 35, faithfulPP = 35))]
    Poisonpowder,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    StunSpore,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    SleepPowder,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    PetalDance,
    #[strum(props(polishedPP = 40, faithfulPP = 40))]
    StringShot,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    DragonRage,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    FireSpin,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    Thundershock,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Thunderbolt,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    ThunderWave,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Thunder,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    RockThrow,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Earthquake,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Avalanche,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Dig,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Toxic,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    Confusion,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    PsychicM,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Hypnosis,
    #[strum(props(polishedPP = 40, faithfulPP = 40))]
    HoneClaws,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    Agility,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    QuickAttack,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Rage,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Teleport,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    NightShade,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    DragonPulse,
    #[strum(props(polishedPP = 40, faithfulPP = 40))]
    Screech,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    DoubleTeam,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    Recover,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    RockBlast,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Minimize,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Smokescreen,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    ConfuseRay,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    AquaTail,
    #[strum(props(polishedPP = 40, faithfulPP = 40))]
    DefenseCurl,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Barrier,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    LightScreen,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    Haze,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Reflect,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    FocusEnergy,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    FlashCannon,
    #[strum(props(polishedPP = 20, faithfulPP = 10))]
    Metronome,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Scald,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    TrickRoom,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    SkillSwap,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    Lick,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    GunkShot,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Venoshock,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    EarthPower,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    FireBlast,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Waterfall,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    IcicleCrash,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Swift,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    IronHead,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    IcicleSpear,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Bulldoze,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Amnesia,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    Roost,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    FreshSnack,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    HiJumpKick,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    Glare,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    DreamEater,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    PoisonJab,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    BulletPunch,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    LeechLife,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    DrainingKiss,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    BraveBird,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Transform,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    WaterPulse,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    DizzyPunch,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Spore,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Flash,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Extrasensory,
    #[strum(props(polishedPP = 40, faithfulPP = 40))]
    Splash,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    DragonDance,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Crabhammer,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    Explosion,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    FuryStrikes,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Bonemerang,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    Rest,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    RockSlide,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    HyperFang,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    BulkUp,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    Conversion,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    TriAttack,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    SuperFang,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Slash,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Substitute,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    GigaImpact,
    #[strum(props(polishedPP = 01, faithfulPP = 01))]
    Sketch,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    DrainPunch,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    Thief,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    WillOWisp,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    ZenHeadbutt,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Facade,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    FlameCharge,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    HyperVoice,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Curse,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    GyroBall,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    EnergyBall,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    Aeroblast,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    SeedBomb,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Reversal,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Astonish,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    IceShard,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Protect,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    MachPunch,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    ScaryFace,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    FeintAttack,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    SweetKiss,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    BellyDrum,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    SludgeBomb,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    MudSlap,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Octazooka,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Spikes,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    ZapCannon,
    #[strum(props(polishedPP = 40, faithfulPP = 40))]
    Foresight,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    DestinyBond,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    PerishSong,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    IcyWind,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    PowerGem,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    WildCharge,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    PowerWhip,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Outrage,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Sandstorm,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    GigaDrain,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Endure,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Charm,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Rollout,
    #[strum(props(polishedPP = 40, faithfulPP = 40))]
    FalseSwipe,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Swagger,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    ShellSmash,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Spark,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    BugBite,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    SteelWing,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    MeanLook,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Attract,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    SleepTalk,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    HealBell,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Return,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Psystrike,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    BugBuzz,
    #[strum(props(polishedPP = 25, faithfulPP = 25))]
    Safeguard,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    PainSplit,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    SacredFire,
    #[strum(props(polishedPP = 30, faithfulPP = 30))]
    Magnitude,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    Dynamicpunch,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Megahorn,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Dragonbreath,
    #[strum(props(polishedPP = 40, faithfulPP = 40))]
    BatonPass,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    Encore,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    Pursuit,
    #[strum(props(polishedPP = 20, faithfulPP = 40))]
    RapidSpin,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    ShadowClaw,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    IronTail,
    #[strum(props(polishedPP = 35, faithfulPP = 35))]
    MetalClaw,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    AuraSphere,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    Healinglight,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    Hurricane,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    KnockOff,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    HiddenPower,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    CrossChop,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    AquaJet,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    RainDance,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    SunnyDay,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Crunch,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    MirrorCoat,
    #[strum(props(polishedPP = 20, faithfulPP = 20))]
    NastyPlot,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    Extremespeed,
    #[strum(props(polishedPP = 05, faithfulPP = 05))]
    Ancientpower,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    ShadowBall,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    FutureSight,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    RockSmashOrBrickBreak,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Whirlpool,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    DarkPulse,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    Moonblast,
    #[strum(props(polishedPP = 10, faithfulPP = 10))]
    PlayRough,
    #[strum(props(polishedPP = 15, faithfulPP = 15))]
    DisarmVoice,
    #[strum(props(polishedPP = 01, faithfulPP = 01))]
    Struggle,
}
