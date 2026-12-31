
use num_enum::{FromPrimitive, IntoPrimitive};
use serde::Serialize;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::wasm_bindgen;
use crate::abilities::AbilityIndexBounded;
use crate::polished_crystal::form::polished_pkm_species_and_form::PolishedPkmSpeciesAndForm;
use crate::polished_crystal::global_abilities::GlobalAbility;
use crate::polished_crystal::polished_pkm_form::PolishedPkmForm;
use crate::polished_crystal::polished_pkm_form_to_abilities_mapping::POLISHED_PKM_FORM_TO_ABILITIES_MAPPING;
use crate::polished_crystal::polished_to_global_abilities_bimapping::POLISHED_TO_GLOBAL_ABILITIES_BIMAPPING;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
#[cfg_attr(feature = "randomize", derive(Randomize))]
#[derive(Serialize, Clone, Copy, Debug, Default, IntoPrimitive, FromPrimitive, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum PolishedAbility {
  #[default]
  None = 0,
  Stench = 1,
  Drizzle = 2,
  SpeedBoost = 3,
  BattleArmor = 4,
  Sturdy = 5,
  Damp = 6,
  Limber = 7,
  SandVeil = 8,
  Static = 9,
  VoltAbsorb = 10,
  WaterAbsorb = 11,
  Oblivious = 12,
  CloudNine = 13,
  CompoundEyes = 14,
  Insomnia = 15,
  Immunity = 16,
  FlashFire = 17,
  ShieldDust = 18,
  OwnTempo = 19,
  SuctionCups = 20,
  Intimidate = 21,
  ShadowTag = 22,
  Levitate = 23,
  EffectSpore = 24,
  Synchronize = 25,
  ClearBody = 26,
  NaturalCure = 27,
  LightningRod = 28,
  SereneGrace = 29,
  SwiftSwim = 30,
  Chlorophyll = 31,
  Illuminate = 32,
  Trace = 33,
  HugePower = 34,
  PoisonPoint = 35,
  InnerFocus = 36,
  MagmaArmor = 37,
  WaterVeil = 38,
  MagnetPull = 39,
  Soundproof = 40,
  RainDish = 41,
  SandStream = 42,
  Pressure = 43,
  ThickFat = 44,
  EarlyBird = 45,
  FlameBody = 46,
  RunAway = 47,
  KeenEye = 48,
  HyperCutter = 49,
  Pickup = 50,
  Hustle = 51,
  CuteCharm = 52,
  StickyHold = 53,
  ShedSkin = 54,
  Guts = 55,
  MarvelScale = 56,
  LiquidOoze = 57,
  Overgrow = 58,
  Blaze = 59,
  Torrent = 60,
  Swarm = 61,
  RockHead = 62,
  Drought = 63,
  ArenaTrap = 64,
  VitalSpirit = 65,
  WhiteSmoke = 66,
  ShellArmor = 67,
  TangledFeet = 68,
  MotorDrive = 69,
  Rivalry = 70,
  Steadfast = 71,
  SnowCloak = 72,
  Gluttony = 73,
  AngerPoint = 74,
  Unburden = 75,
  DrySkin = 76,
  Download = 77,
  IronFist = 78,
  PoisonHeal = 79,
  Adaptability = 80,
  SkillLink = 81,
  Hydration = 82,
  SolarPower = 83,
  QuickFeet = 84,
  Sniper = 85,
  MagicGuard = 86,
  NoGuard = 87,
  Technician = 88,
  LeafGuard = 89,
  MoldBreaker = 90,
  SuperLuck = 91,
  Aftermath = 92,
  Anticipation = 93,
  Forewarn = 94,
  Unaware = 95,
  TintedLens = 96,
  Filter = 97,
  Scrappy = 98,
  IceBody = 99,
  SolidRock = 100,
  SnowWarning = 101,
  HoneyGather = 102,
  Frisk = 103,
  Reckless = 104,
  Pickpocket = 105,
  SheerForce = 106,
  Contrary = 107,
  Unnerve = 108,
  Defiant = 109,
  CursedBody = 110,
  WeakArmor = 111,
  LightMetal = 112,
  Multiscale = 113,
  Harvest = 114,
  Moody = 115,
  Overcoat = 116,
  PoisonTouch = 117,
  Regenerator = 118,
  BigPecks = 119,
  SandRush = 120,
  WonderSkin = 121,
  Analytic = 122,
  Imposter = 123,
  Infiltrator = 124,
  Moxie = 125,
  Justified = 126,
  Rattled = 127,
  MagicBounce = 128,
  SapSipper = 129,
  Prankster = 130,
  SandForce = 131,
  FurCoat = 132,
  Bulletproof = 133,
  Competitive = 134,
  MegaLauncher = 135,
  ToughClaws = 136,
  Pixilate = 137,
  ParentalBond = 138,
  Berserk = 139,
  SlushRush = 140,
  Galvanize = 141,
  Corrosion = 142,
  TanglingHair = 143,
  ScreenCleaner = 144,
  SteelySpirit = 145,
  PerishBody = 146,
  GorillaTactics = 147,
  NeutralizingGas = 148,
  PastelVeil = 149,
  QuickDraw = 150,
  CudChew = 151,
  Sharpness = 152,
  ArmorTail = 153,
  MindsEye = 154,
}

impl PolishedAbility {
  pub fn to_global_ability_index(&self) -> AbilityIndexBounded {
    let mapping = POLISHED_TO_GLOBAL_ABILITIES_BIMAPPING;
    let corresponding_global = mapping.get_by_left(self).unwrap();
    let index : u16 = (*corresponding_global).into();
    AbilityIndexBounded::new(index).expect(format!(
      "The provided Polished ability index {} was out of bounds!", index.to_string()).as_str())
  }

  pub fn get_ability_from_species_and_form(species_and_form: PolishedPkmSpeciesAndForm, ability_index : u8) -> PolishedAbility {

    let form_dex = species_and_form.form;
    Self::get_ability_from_form(&form_dex, ability_index)
  }

  pub fn get_ability_from_form(form_dex: &PolishedPkmForm, ability_index: u8) -> PolishedAbility {
    POLISHED_PKM_FORM_TO_ABILITIES_MAPPING[&form_dex][ability_index as usize]
  }
}

impl From<GlobalAbility> for PolishedAbility {
  fn from(value: GlobalAbility) -> Self {
    *POLISHED_TO_GLOBAL_ABILITIES_BIMAPPING.get_by_right(&value).unwrap_or(&PolishedAbility::None)
  }
}

