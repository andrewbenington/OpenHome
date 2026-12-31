use num_enum::{FromPrimitive, IntoPrimitive};
use serde::Serialize;
use strum_macros::{Display, EnumProperty, EnumString};
use crate::polished_crystal::polished_abilities::PolishedAbility;
use crate::polished_crystal::polished_pkm_form_to_abilities_mapping::POLISHED_PKM_FORM_TO_ABILITIES_MAPPING;

#[derive(
  EnumString,
  Serialize,
  Display,
  Copy,
  Clone,
  PartialEq,
  Hash,
  Eq,
  EnumProperty,
  FromPrimitive,
IntoPrimitive,
  Debug,
  Default
)]
#[repr(u16)]
pub enum PolishedPkmForm {

  #[strum(props(hp = 45, atk = 49, def = 49, spa = 65, spd = 65, spe = 45))]
  Bulbasaur,

  #[strum(props(hp = 60, atk = 62, def = 63, spa = 80, spd = 80, spe = 60))]
  Ivysaur,

  #[strum(props(hp = 80, atk = 82, def = 83, spa = 100, spd = 100, spe = 80))]
  Venusaur,

  #[strum(props(hp = 39, atk = 52, def = 43, spa = 60, spd = 50, spe = 65))]
  Charmander,

  #[strum(props(hp = 58, atk = 64, def = 58, spa = 80, spd = 65, spe = 80))]
  Charmeleon,

  #[strum(props(hp = 78, atk = 94, def = 78, spa = 99, spd = 85, spe = 100))]
  Charizard,

  #[strum(props(hp = 44, atk = 48, def = 65, spa = 50, spd = 64, spe = 43))]
  Squirtle,

  #[strum(props(hp = 59, atk = 63, def = 80, spa = 65, spd = 80, spe = 58))]
  Wartortle,

  #[strum(props(hp = 79, atk = 83, def = 100, spa = 85, spd = 105, spe = 78))]
  Blastoise,

  #[strum(props(hp = 45, atk = 30, def = 35, spa = 20, spd = 20, spe = 45))]
  Caterpie,

  #[strum(props(hp = 50, atk = 20, def = 55, spa = 25, spd = 25, spe = 30))]
  Metapod,

  #[strum(props(hp = 60, atk = 45, def = 50, spa = 110, spd = 110, spe = 80))]
  Butterfree,

  #[strum(props(hp = 40, atk = 35, def = 30, spa = 20, spd = 20, spe = 50))]
  Weedle,

  #[strum(props(hp = 45, atk = 25, def = 50, spa = 25, spd = 25, spe = 35))]
  Kakuna,

  #[strum(props(hp = 65, atk = 100, def = 40, spa = 45, spd = 90, spe = 115))]
  Beedrill,

  #[strum(props(hp = 40, atk = 45, def = 40, spa = 35, spd = 35, spe = 56))]
  Pidgey,

  #[strum(props(hp = 63, atk = 60, def = 55, spa = 50, spd = 50, spe = 71))]
  Pidgeotto,

  #[strum(props(hp = 93, atk = 80, def = 75, spa = 90, spd = 70, spe = 102))]
  Pidgeot,

  #[strum(props(hp = 30, atk = 56, def = 35, spa = 25, spd = 35, spe = 72))]
  RattataAlolan,

  #[strum(props(hp = 30, atk = 56, def = 35, spa = 25, spd = 35, spe = 72))]
  Rattata,

  #[strum(props(hp = 85, atk = 81, def = 70, spa = 40, spd = 80, spe = 87))]
  RaticateAlolan,

  #[strum(props(hp = 65, atk = 91, def = 60, spa = 50, spd = 70, spe = 107))]
  Raticate,

  #[strum(props(hp = 40, atk = 60, def = 30, spa = 31, spd = 31, spe = 70))]
  Spearow,

  #[strum(props(hp = 75, atk = 99, def = 65, spa = 66, spd = 66, spe = 101))]
  Fearow,

  #[strum(props(hp = 35, atk = 60, def = 44, spa = 40, spd = 54, spe = 55))]
  Ekans,

  #[strum(props(hp = 60, atk = 95, def = 69, spa = 65, spd = 79, spe = 80))]
  ArbokKanto,

  #[strum(props(hp = 60, atk = 95, def = 69, spa = 65, spd = 79, spe = 80))]
  ArbokKoga,

  #[strum(props(hp = 60, atk = 95, def = 69, spa = 65, spd = 79, spe = 80))]
  ArbokAgatha,

  #[strum(props(hp = 60, atk = 95, def = 69, spa = 65, spd = 79, spe = 80))]
  ArbokAriana,

  #[strum(props(hp = 60, atk = 95, def = 69, spa = 65, spd = 79, spe = 80))]
  ArbokJohto,

  #[strum(props(hp = 35, atk = 65, def = 40, spa = 60, spd = 50, spe = 95))]
  PikachuFly,

  #[strum(props(hp = 35, atk = 65, def = 40, spa = 60, spd = 50, spe = 95))]
  PikachuSurf,

  #[strum(props(hp = 35, atk = 65, def = 40, spa = 60, spd = 50, spe = 95))]
  PikachuRed,

  #[strum(props(hp = 35, atk = 65, def = 40, spa = 60, spd = 50, spe = 95))]
  PikachuYellow,

  #[strum(props(hp = 35, atk = 65, def = 40, spa = 60, spd = 50, spe = 95))]
  PikachuSpark,

  #[strum(props(hp = 35, atk = 65, def = 40, spa = 60, spd = 50, spe = 95))]
  Pikachu,

  #[strum(props(hp = 60, atk = 95, def = 50, spa = 105, spd = 85, spe = 121))]
  RaichuAlolan,

  #[strum(props(hp = 60, atk = 100, def = 55, spa = 100, spd = 80, spe = 121))]
  Raichu,

  #[strum(props(hp = 50, atk = 75, def = 90, spa = 10, spd = 35, spe = 40))]
  SandshrewAlolan,

  #[strum(props(hp = 50, atk = 75, def = 85, spa = 20, spd = 30, spe = 40))]
  Sandshrew,

  #[strum(props(hp = 75, atk = 100, def = 120, spa = 25, spd = 65, spe = 65))]
  SandslashAlolan,

  #[strum(props(hp = 75, atk = 100, def = 110, spa = 45, spd = 55, spe = 65))]
  Sandslash,

  #[strum(props(hp = 55, atk = 47, def = 52, spa = 40, spd = 40, spe = 41))]
  NidoranF,

  #[strum(props(hp = 70, atk = 62, def = 67, spa = 55, spd = 55, spe = 56))]
  Nidorina,

  #[strum(props(hp = 90, atk = 92, def = 87, spa = 75, spd = 85, spe = 76))]
  Nidoqueen,

  #[strum(props(hp = 46, atk = 57, def = 40, spa = 40, spd = 40, spe = 50))]
  NidoranM,

  #[strum(props(hp = 61, atk = 72, def = 57, spa = 55, spd = 55, spe = 65))]
  Nidorino,

  #[strum(props(hp = 81, atk = 102, def = 77, spa = 85, spd = 75, spe = 85))]
  Nidoking,

  #[strum(props(hp = 70, atk = 45, def = 48, spa = 60, spd = 65, spe = 35))]
  Clefairy,

  #[strum(props(hp = 95, atk = 70, def = 73, spa = 95, spd = 90, spe = 60))]
  Clefable,

  #[strum(props(hp = 38, atk = 41, def = 40, spa = 50, spd = 65, spe = 65))]
  VulpixAlolan,

  #[strum(props(hp = 38, atk = 41, def = 40, spa = 50, spd = 65, spe = 65))]
  Vulpix,

  #[strum(props(hp = 73, atk = 67, def = 75, spa = 81, spd = 100, spe = 109))]
  NinetalesAlolan,

  #[strum(props(hp = 73, atk = 76, def = 75, spa = 81, spd = 100, spe = 100))]
  Ninetales,

  #[strum(props(hp = 115, atk = 45, def = 20, spa = 45, spd = 25, spe = 20))]
  Jigglypuff,

  #[strum(props(hp = 148, atk = 70, def = 55, spa = 85, spd = 65, spe = 45))]
  Wigglytuff,

  #[strum(props(hp = 40, atk = 45, def = 35, spa = 30, spd = 40, spe = 55))]
  Zubat,

  #[strum(props(hp = 75, atk = 80, def = 70, spa = 65, spd = 75, spe = 90))]
  Golbat,

  #[strum(props(hp = 45, atk = 50, def = 55, spa = 75, spd = 65, spe = 30))]
  Oddish,

  #[strum(props(hp = 60, atk = 65, def = 70, spa = 85, spd = 75, spe = 40))]
  Gloom,

  #[strum(props(hp = 75, atk = 80, def = 85, spa = 120, spd = 100, spe = 50))]
  Vileplume,

  #[strum(props(hp = 35, atk = 70, def = 55, spa = 45, spd = 55, spe = 25))]
  Paras,

  #[strum(props(hp = 60, atk = 115, def = 100, spa = 60, spd = 80, spe = 30))]
  Parasect,

  #[strum(props(hp = 60, atk = 55, def = 50, spa = 40, spd = 55, spe = 45))]
  Venonat,

  #[strum(props(hp = 70, atk = 65, def = 60, spa = 115, spd = 75, spe = 90))]
  Venomoth,

  #[strum(props(hp = 10, atk = 55, def = 30, spa = 35, spd = 45, spe = 90))]
  DiglettAlolan,

  #[strum(props(hp = 10, atk = 55, def = 25, spa = 35, spd = 45, spe = 95))]
  Diglett,

  #[strum(props(hp = 35, atk = 100, def = 60, spa = 50, spd = 70, spe = 110))]
  DugtrioAlolan,

  #[strum(props(hp = 35, atk = 100, def = 50, spa = 50, spd = 70, spe = 120))]
  Dugtrio,

  #[strum(props(hp = 40, atk = 35, def = 35, spa = 50, spd = 40, spe = 90))]
  MeowthAlolan,

  #[strum(props(hp = 50, atk = 65, def = 65, spa = 40, spd = 40, spe = 40))]
  MeowthGalarian,

  #[strum(props(hp = 40, atk = 45, def = 35, spa = 40, spd = 40, spe = 90))]
  Meowth,

  #[strum(props(hp = 65, atk = 60, def = 60, spa = 75, spd = 65, spe = 115))]
  PersianAlolan,

  #[strum(props(hp = 65, atk = 70, def = 60, spa = 65, spd = 65, spe = 115))]
  Persian,

  #[strum(props(hp = 50, atk = 52, def = 48, spa = 65, spd = 50, spe = 55))]
  Psyduck,

  #[strum(props(hp = 80, atk = 82, def = 78, spa = 95, spd = 80, spe = 85))]
  Golduck,

  #[strum(props(hp = 40, atk = 80, def = 35, spa = 35, spd = 45, spe = 70))]
  Mankey,

  #[strum(props(hp = 65, atk = 105, def = 60, spa = 60, spd = 70, spe = 95))]
  Primeape,

  #[strum(props(hp = 60, atk = 75, def = 45, spa = 65, spd = 50, spe = 55))]
  GrowlitheHisuian,

  #[strum(props(hp = 55, atk = 70, def = 45, spa = 70, spd = 50, spe = 60))]
  Growlithe,

  #[strum(props(hp = 95, atk = 115, def = 80, spa = 95, spd = 80, spe = 90))]
  ArcanineHisuian,

  #[strum(props(hp = 90, atk = 110, def = 80, spa = 100, spd = 80, spe = 95))]
  Arcanine,

  #[strum(props(hp = 40, atk = 50, def = 40, spa = 40, spd = 40, spe = 90))]
  Poliwag,

  #[strum(props(hp = 65, atk = 65, def = 65, spa = 50, spd = 50, spe = 90))]
  Poliwhirl,

  #[strum(props(hp = 90, atk = 95, def = 100, spa = 70, spd = 90, spe = 70))]
  Poliwrath,

  #[strum(props(hp = 25, atk = 20, def = 15, spa = 105, spd = 55, spe = 90))]
  Abra,

  #[strum(props(hp = 40, atk = 35, def = 30, spa = 120, spd = 70, spe = 105))]
  Kadabra,

  #[strum(props(hp = 55, atk = 50, def = 45, spa = 135, spd = 95, spe = 120))]
  Alakazam,

  #[strum(props(hp = 70, atk = 80, def = 50, spa = 35, spd = 35, spe = 35))]
  Machop,

  #[strum(props(hp = 80, atk = 100, def = 70, spa = 50, spd = 60, spe = 45))]
  Machoke,

  #[strum(props(hp = 90, atk = 130, def = 80, spa = 65, spd = 85, spe = 55))]
  Machamp,

  #[strum(props(hp = 50, atk = 75, def = 35, spa = 70, spd = 30, spe = 40))]
  Bellsprout,

  #[strum(props(hp = 65, atk = 90, def = 50, spa = 85, spd = 45, spe = 55))]
  Weepinbell,

  #[strum(props(hp = 80, atk = 115, def = 65, spa = 110, spd = 70, spe = 70))]
  Victreebel,

  #[strum(props(hp = 40, atk = 40, def = 35, spa = 50, spd = 100, spe = 70))]
  Tentacool,

  #[strum(props(hp = 80, atk = 70, def = 65, spa = 80, spd = 120, spe = 100))]
  Tentacruel,

  #[strum(props(hp = 40, atk = 80, def = 100, spa = 30, spd = 30, spe = 20))]
  GeodudeAlolan,

  #[strum(props(hp = 40, atk = 80, def = 100, spa = 30, spd = 30, spe = 20))]
  Geodude,

  #[strum(props(hp = 55, atk = 95, def = 115, spa = 45, spd = 45, spe = 35))]
  GravelerAlolan,

  #[strum(props(hp = 55, atk = 95, def = 115, spa = 45, spd = 45, spe = 35))]
  Graveler,

  #[strum(props(hp = 80, atk = 120, def = 130, spa = 55, spd = 65, spe = 45))]
  GolemAlolan,

  #[strum(props(hp = 80, atk = 120, def = 130, spa = 55, spd = 65, spe = 45))]
  Golem,

  #[strum(props(hp = 50, atk = 85, def = 55, spa = 65, spd = 65, spe = 90))]
  PonytaGalarian,

  #[strum(props(hp = 50, atk = 85, def = 55, spa = 65, spd = 65, spe = 90))]
  Ponyta,

  #[strum(props(hp = 65, atk = 100, def = 70, spa = 80, spd = 80, spe = 105))]
  RapidashGalarian,

  #[strum(props(hp = 65, atk = 100, def = 70, spa = 80, spd = 80, spe = 105))]
  Rapidash,

  #[strum(props(hp = 90, atk = 65, def = 65, spa = 40, spd = 40, spe = 15))]
  SlowpokeGalarian,

  #[strum(props(hp = 90, atk = 65, def = 65, spa = 40, spd = 40, spe = 15))]
  Slowpoke,

  #[strum(props(hp = 95, atk = 100, def = 100, spa = 100, spd = 75, spe = 30))]
  SlowbroGalarian,

  #[strum(props(hp = 95, atk = 75, def = 120, spa = 100, spd = 80, spe = 30))]
  Slowbro,

  #[strum(props(hp = 25, atk = 35, def = 70, spa = 95, spd = 55, spe = 45))]
  Magnemite,

  #[strum(props(hp = 50, atk = 60, def = 95, spa = 120, spd = 70, spe = 70))]
  Magneton,

  #[strum(props(hp = 52, atk = 95, def = 55, spa = 58, spd = 62, spe = 55))]
  FarfetchDGalarian,

  #[strum(props(hp = 52, atk = 90, def = 55, spa = 58, spd = 62, spe = 60))]
  FarfetchD,

  #[strum(props(hp = 35, atk = 85, def = 45, spa = 35, spd = 35, spe = 75))]
  Doduo,

  #[strum(props(hp = 60, atk = 110, def = 70, spa = 60, spd = 60, spe = 110))]
  Dodrio,

  #[strum(props(hp = 65, atk = 45, def = 55, spa = 45, spd = 70, spe = 45))]
  Seel,

  #[strum(props(hp = 90, atk = 70, def = 80, spa = 80, spd = 95, spe = 70))]
  Dewgong,

  #[strum(props(hp = 80, atk = 80, def = 50, spa = 40, spd = 50, spe = 25))]
  GrimerAlolan,

  #[strum(props(hp = 80, atk = 80, def = 50, spa = 40, spd = 50, spe = 25))]
  Grimer,

  #[strum(props(hp = 105, atk = 105, def = 75, spa = 65, spd = 100, spe = 50))]
  MukAlolan,

  #[strum(props(hp = 105, atk = 105, def = 75, spa = 65, spd = 100, spe = 50))]
  Muk,

  #[strum(props(hp = 30, atk = 65, def = 100, spa = 45, spd = 25, spe = 40))]
  Shellder,

  #[strum(props(hp = 50, atk = 95, def = 180, spa = 85, spd = 45, spe = 70))]
  Cloyster,

  #[strum(props(hp = 30, atk = 35, def = 30, spa = 100, spd = 35, spe = 80))]
  Gastly,

  #[strum(props(hp = 45, atk = 50, def = 45, spa = 115, spd = 55, spe = 95))]
  Haunter,

  #[strum(props(hp = 60, atk = 65, def = 60, spa = 130, spd = 75, spe = 110))]
  Gengar,

  #[strum(props(hp = 35, atk = 80, def = 160, spa = 30, spd = 45, spe = 70))]
  Onix,

  #[strum(props(hp = 60, atk = 48, def = 45, spa = 43, spd = 90, spe = 42))]
  Drowzee,

  #[strum(props(hp = 85, atk = 73, def = 70, spa = 73, spd = 115, spe = 67))]
  Hypno,

  #[strum(props(hp = 30, atk = 105, def = 90, spa = 25, spd = 25, spe = 50))]
  Krabby,

  #[strum(props(hp = 55, atk = 130, def = 115, spa = 50, spd = 50, spe = 75))]
  Kingler,

  #[strum(props(hp = 40, atk = 30, def = 50, spa = 55, spd = 55, spe = 100))]
  VoltorbHisuian,

  #[strum(props(hp = 40, atk = 30, def = 50, spa = 55, spd = 55, spe = 100))]
  Voltorb,

  #[strum(props(hp = 60, atk = 50, def = 70, spa = 80, spd = 80, spe = 150))]
  ElectrodeHisuian,

  #[strum(props(hp = 60, atk = 50, def = 70, spa = 80, spd = 80, spe = 150))]
  Electrode,

  #[strum(props(hp = 60, atk = 40, def = 80, spa = 60, spd = 45, spe = 40))]
  Exeggcute,

  #[strum(props(hp = 95, atk = 105, def = 85, spa = 125, spd = 75, spe = 45))]
  ExeggutorAlolan,

  #[strum(props(hp = 95, atk = 95, def = 85, spa = 125, spd = 75, spe = 55))]
  Exeggutor,

  #[strum(props(hp = 50, atk = 50, def = 95, spa = 40, spd = 50, spe = 35))]
  Cubone,

  #[strum(props(hp = 60, atk = 80, def = 110, spa = 50, spd = 80, spe = 70))]
  MarowakAlolan,

  #[strum(props(hp = 60, atk = 80, def = 110, spa = 50, spd = 80, spe = 70))]
  Marowak,

  #[strum(props(hp = 50, atk = 120, def = 53, spa = 35, spd = 110, spe = 87))]
  Hitmonlee,

  #[strum(props(hp = 50, atk = 105, def = 79, spa = 35, spd = 110, spe = 76))]
  Hitmonchan,

  #[strum(props(hp = 90, atk = 55, def = 75, spa = 60, spd = 75, spe = 30))]
  Lickitung,

  #[strum(props(hp = 40, atk = 65, def = 95, spa = 60, spd = 45, spe = 35))]
  Koffing,

  #[strum(props(hp = 65, atk = 90, def = 120, spa = 85, spd = 70, spe = 60))]
  WeezingGalarian,

  #[strum(props(hp = 65, atk = 90, def = 120, spa = 85, spd = 70, spe = 60))]
  Weezing,

  #[strum(props(hp = 80, atk = 85, def = 95, spa = 30, spd = 30, spe = 25))]
  Rhyhorn,

  #[strum(props(hp = 110, atk = 130, def = 120, spa = 45, spd = 50, spe = 40))]
  Rhydon,

  #[strum(props(hp = 250, atk = 5, def = 5, spa = 35, spd = 105, spe = 50))]
  Chansey,

  #[strum(props(hp = 65, atk = 55, def = 115, spa = 100, spd = 40, spe = 60))]
  Tangela,

  #[strum(props(hp = 105, atk = 95, def = 80, spa = 40, spd = 80, spe = 90))]
  Kangaskhan,

  #[strum(props(hp = 30, atk = 40, def = 70, spa = 70, spd = 25, spe = 60))]
  Horsea,

  #[strum(props(hp = 55, atk = 65, def = 95, spa = 95, spd = 45, spe = 85))]
  Seadra,

  #[strum(props(hp = 45, atk = 67, def = 60, spa = 35, spd = 50, spe = 63))]
  Goldeen,

  #[strum(props(hp = 80, atk = 102, def = 65, spa = 65, spd = 80, spe = 88))]
  Seaking,

  #[strum(props(hp = 30, atk = 45, def = 55, spa = 70, spd = 55, spe = 85))]
  Staryu,

  #[strum(props(hp = 60, atk = 75, def = 85, spa = 100, spd = 85, spe = 115))]
  Starmie,

  #[strum(props(hp = 50, atk = 65, def = 65, spa = 90, spd = 90, spe = 100))]
  MrMimeGalarian,

  #[strum(props(hp = 40, atk = 45, def = 65, spa = 100, spd = 120, spe = 90))]
  MrMime,

  #[strum(props(hp = 70, atk = 110, def = 80, spa = 55, spd = 80, spe = 105))]
  Scyther,

  #[strum(props(hp = 70, atk = 60, def = 40, spa = 120, spd = 100, spe = 95))]
  Jynx,

  #[strum(props(hp = 65, atk = 88, def = 57, spa = 95, spd = 85, spe = 105))]
  Electabuzz,

  #[strum(props(hp = 65, atk = 95, def = 57, spa = 100, spd = 85, spe = 93))]
  Magmar,

  #[strum(props(hp = 65, atk = 125, def = 100, spa = 55, spd = 70, spe = 85))]
  Pinsir,

  #[strum(props(hp = 75, atk = 110, def = 105, spa = 30, spd = 70, spe = 100))]
  TaurosPaldean,

  #[strum(props(hp = 75, atk = 110, def = 105, spa = 30, spd = 70, spe = 100))]
  TaurosPaldeanFire,

  #[strum(props(hp = 75, atk = 110, def = 105, spa = 30, spd = 70, spe = 100))]
  TaurosPaldeanWater,

  #[strum(props(hp = 75, atk = 100, def = 95, spa = 40, spd = 70, spe = 110))]
  Tauros,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpSkelly,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpCalico1,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpCalico2,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpCalico3,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpTwoTone,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpOrca,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpDapples,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpTiger,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpZebra,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpStripe,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpBubbles,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpDiamonds,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpPatches,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpForehead1,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpMask1,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpForehead2,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpMask2,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpSaucy,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  MagikarpRaindrop,

  #[strum(props(hp = 20, atk = 10, def = 55, spa = 15, spd = 20, spe = 80))]
  Magikarp,

  #[strum(props(hp = 95, atk = 125, def = 79, spa = 60, spd = 100, spe = 81))]
  GyaradosRed,

  #[strum(props(hp = 95, atk = 125, def = 79, spa = 60, spd = 100, spe = 81))]
  Gyarados,

  #[strum(props(hp = 130, atk = 85, def = 80, spa = 85, spd = 95, spe = 60))]
  Lapras,

  #[strum(props(hp = 78, atk = 28, def = 48, spa = 28, spd = 48, spe = 108))]
  Ditto,

  #[strum(props(hp = 55, atk = 55, def = 50, spa = 45, spd = 65, spe = 55))]
  Eevee,

  #[strum(props(hp = 130, atk = 65, def = 60, spa = 110, spd = 95, spe = 65))]
  Vaporeon,

  #[strum(props(hp = 65, atk = 65, def = 60, spa = 110, spd = 95, spe = 130))]
  Jolteon,

  #[strum(props(hp = 65, atk = 130, def = 60, spa = 95, spd = 110, spe = 65))]
  Flareon,

  #[strum(props(hp = 65, atk = 60, def = 70, spa = 85, spd = 75, spe = 40))]
  Porygon,

  #[strum(props(hp = 35, atk = 40, def = 100, spa = 90, spd = 55, spe = 35))]
  Omanyte,

  #[strum(props(hp = 70, atk = 60, def = 125, spa = 115, spd = 70, spe = 55))]
  Omastar,

  #[strum(props(hp = 30, atk = 80, def = 90, spa = 55, spd = 45, spe = 55))]
  Kabuto,

  #[strum(props(hp = 60, atk = 115, def = 105, spa = 65, spd = 70, spe = 80))]
  Kabutops,

  #[strum(props(hp = 80, atk = 105, def = 65, spa = 60, spd = 75, spe = 130))]
  Aerodactyl,

  #[strum(props(hp = 160, atk = 110, def = 65, spa = 65, spd = 110, spe = 30))]
  Snorlax,

  #[strum(props(hp = 90, atk = 85, def = 85, spa = 125, spd = 100, spe = 95))]
  ArticunoGalarian,

  #[strum(props(hp = 90, atk = 85, def = 100, spa = 95, spd = 125, spe = 85))]
  Articuno,

  #[strum(props(hp = 90, atk = 125, def = 90, spa = 85, spd = 90, spe = 100))]
  ZapdosGalarian,

  #[strum(props(hp = 90, atk = 90, def = 85, spa = 125, spd = 90, spe = 100))]
  Zapdos,

  #[strum(props(hp = 90, atk = 85, def = 90, spa = 100, spd = 125, spe = 90))]
  MoltresGalarian,

  #[strum(props(hp = 90, atk = 100, def = 90, spa = 125, spd = 85, spe = 90))]
  Moltres,

  #[strum(props(hp = 41, atk = 64, def = 45, spa = 50, spd = 50, spe = 50))]
  Dratini,

  #[strum(props(hp = 61, atk = 84, def = 65, spa = 70, spd = 70, spe = 70))]
  Dragonair,

  #[strum(props(hp = 91, atk = 134, def = 95, spa = 100, spd = 100, spe = 80))]
  Dragonite,

  #[strum(props(hp = 106, atk = 110, def = 100, spa = 134, spd = 100, spe = 130))]
  MewtwoArmored,

  #[strum(props(hp = 106, atk = 110, def = 90, spa = 154, spd = 90, spe = 130))]
  Mewtwo,

  #[strum(props(hp = 100, atk = 100, def = 100, spa = 100, spd = 100, spe = 100))]
  Mew,

  #[strum(props(hp = 45, atk = 49, def = 65, spa = 49, spd = 65, spe = 45))]
  Chikorita,

  #[strum(props(hp = 60, atk = 62, def = 80, spa = 63, spd = 80, spe = 60))]
  Bayleef,

  #[strum(props(hp = 80, atk = 82, def = 100, spa = 83, spd = 100, spe = 80))]
  Meganium,

  #[strum(props(hp = 39, atk = 52, def = 43, spa = 60, spd = 50, spe = 65))]
  Cyndaquil,

  #[strum(props(hp = 58, atk = 64, def = 58, spa = 80, spd = 65, spe = 80))]
  Quilava,

  #[strum(props(hp = 73, atk = 84, def = 78, spa = 119, spd = 85, spe = 95))]
  TyphlosionHisuian,

  #[strum(props(hp = 78, atk = 84, def = 78, spa = 109, spd = 85, spe = 100))]
  Typhlosion,

  #[strum(props(hp = 50, atk = 65, def = 64, spa = 44, spd = 48, spe = 43))]
  Totodile,

  #[strum(props(hp = 65, atk = 80, def = 80, spa = 59, spd = 63, spe = 58))]
  Croconaw,

  #[strum(props(hp = 85, atk = 105, def = 100, spa = 79, spd = 83, spe = 78))]
  Feraligatr,

  #[strum(props(hp = 35, atk = 46, def = 34, spa = 35, spd = 45, spe = 20))]
  Sentret,

  #[strum(props(hp = 85, atk = 86, def = 64, spa = 45, spd = 55, spe = 108))]
  Furret,

  #[strum(props(hp = 60, atk = 30, def = 30, spa = 36, spd = 56, spe = 50))]
  Hoothoot,

  #[strum(props(hp = 100, atk = 50, def = 50, spa = 96, spd = 96, spe = 70))]
  Noctowl,

  #[strum(props(hp = 40, atk = 40, def = 30, spa = 20, spd = 80, spe = 55))]
  Ledyba,

  #[strum(props(hp = 55, atk = 95, def = 50, spa = 35, spd = 110, spe = 85))]
  Ledian,

  #[strum(props(hp = 40, atk = 60, def = 40, spa = 40, spd = 40, spe = 30))]
  Spinarak,

  #[strum(props(hp = 70, atk = 90, def = 70, spa = 60, spd = 70, spe = 80))]
  Ariados,

  #[strum(props(hp = 85, atk = 90, def = 80, spa = 70, spd = 80, spe = 130))]
  Crobat,

  #[strum(props(hp = 75, atk = 38, def = 38, spa = 56, spd = 56, spe = 67))]
  Chinchou,

  #[strum(props(hp = 125, atk = 58, def = 58, spa = 86, spd = 86, spe = 67))]
  Lanturn,

  #[strum(props(hp = 20, atk = 40, def = 15, spa = 35, spd = 35, spe = 60))]
  PichuSpikyEared,

  #[strum(props(hp = 20, atk = 40, def = 15, spa = 35, spd = 35, spe = 60))]
  Pichu,

  #[strum(props(hp = 50, atk = 25, def = 28, spa = 45, spd = 55, spe = 15))]
  Cleffa,

  #[strum(props(hp = 90, atk = 30, def = 15, spa = 40, spd = 20, spe = 15))]
  Igglybuff,

  #[strum(props(hp = 35, atk = 20, def = 65, spa = 40, spd = 65, spe = 20))]
  Togepi,

  #[strum(props(hp = 55, atk = 40, def = 85, spa = 80, spd = 105, spe = 40))]
  Togetic,

  #[strum(props(hp = 40, atk = 50, def = 45, spa = 70, spd = 45, spe = 70))]
  Natu,

  #[strum(props(hp = 65, atk = 75, def = 70, spa = 100, spd = 70, spe = 100))]
  Xatu,

  #[strum(props(hp = 55, atk = 40, def = 40, spa = 65, spd = 45, spe = 35))]
  Mareep,

  #[strum(props(hp = 70, atk = 60, def = 60, spa = 85, spd = 65, spe = 50))]
  Flaaffy,

  #[strum(props(hp = 95, atk = 75, def = 90, spa = 125, spd = 95, spe = 65))]
  Ampharos,

  #[strum(props(hp = 75, atk = 80, def = 95, spa = 100, spd = 110, spe = 50))]
  Bellossom,

  #[strum(props(hp = 70, atk = 20, def = 50, spa = 20, spd = 50, spe = 40))]
  Marill,

  #[strum(props(hp = 100, atk = 50, def = 80, spa = 90, spd = 80, spe = 50))]
  Azumarill,

  #[strum(props(hp = 75, atk = 115, def = 130, spa = 30, spd = 80, spe = 30))]
  Sudowoodo,

  #[strum(props(hp = 90, atk = 75, def = 80, spa = 90, spd = 100, spe = 80))]
  Politoed,

  #[strum(props(hp = 35, atk = 35, def = 40, spa = 35, spd = 55, spe = 50))]
  Hoppip,

  #[strum(props(hp = 65, atk = 45, def = 50, spa = 45, spd = 65, spe = 80))]
  Skiploom,

  #[strum(props(hp = 95, atk = 55, def = 70, spa = 55, spd = 95, spe = 110))]
  Jumpluff,

  #[strum(props(hp = 55, atk = 70, def = 55, spa = 40, spd = 55, spe = 80))]
  Aipom,

  #[strum(props(hp = 30, atk = 30, def = 30, spa = 30, spd = 30, spe = 30))]
  Sunkern,

  #[strum(props(hp = 75, atk = 55, def = 75, spa = 105, spd = 85, spe = 85))]
  Sunflora,

  #[strum(props(hp = 65, atk = 65, def = 45, spa = 75, spd = 45, spe = 95))]
  Yanma,

  #[strum(props(hp = 55, atk = 45, def = 45, spa = 25, spd = 25, spe = 15))]
  WooperPaldean,

  #[strum(props(hp = 55, atk = 45, def = 45, spa = 25, spd = 25, spe = 15))]
  Wooper,

  #[strum(props(hp = 95, atk = 95, def = 95, spa = 65, spd = 65, spe = 35))]
  Quagsire,

  #[strum(props(hp = 65, atk = 65, def = 60, spa = 130, spd = 95, spe = 110))]
  Espeon,

  #[strum(props(hp = 95, atk = 65, def = 110, spa = 60, spd = 130, spe = 65))]
  Umbreon,

  #[strum(props(hp = 60, atk = 85, def = 42, spa = 85, spd = 42, spe = 91))]
  Murkrow,

  #[strum(props(hp = 95, atk = 65, def = 80, spa = 110, spd = 120, spe = 30))]
  SlowkingGalarian,

  #[strum(props(hp = 95, atk = 75, def = 80, spa = 100, spd = 120, spe = 30))]
  Slowking,

  #[strum(props(hp = 60, atk = 60, def = 60, spa = 85, spd = 85, spe = 85))]
  Misdreavus,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownB,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownC,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownD,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownE,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownF,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownG,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownH,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownI,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownJ,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownK,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownL,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownM,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownN,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownO,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownP,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownQ,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownR,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownS,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownT,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownU,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownV,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownW,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownX,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownY,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownZ,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownExclamation,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownQuestion,

  #[strum(props(hp = 48, atk = 72, def = 48, spa = 72, spd = 48, spe = 48))]
  UnownA,

  #[strum(props(hp = 190, atk = 33, def = 58, spa = 33, spd = 58, spe = 33))]
  Wobbuffet,

  #[strum(props(hp = 70, atk = 80, def = 65, spa = 100, spd = 65, spe = 95))]
  Girafarig,

  #[strum(props(hp = 50, atk = 65, def = 90, spa = 35, spd = 35, spe = 15))]
  Pineco,

  #[strum(props(hp = 75, atk = 90, def = 140, spa = 60, spd = 60, spe = 40))]
  Forretress,

  #[strum(props(hp = 100, atk = 70, def = 70, spa = 65, spd = 65, spe = 45))]
  Dunsparce,

  #[strum(props(hp = 65, atk = 75, def = 105, spa = 35, spd = 65, spe = 85))]
  Gligar,

  #[strum(props(hp = 75, atk = 90, def = 200, spa = 55, spd = 65, spe = 30))]
  Steelix,

  #[strum(props(hp = 60, atk = 80, def = 50, spa = 40, spd = 40, spe = 30))]
  Snubbull,

  #[strum(props(hp = 90, atk = 120, def = 75, spa = 60, spd = 60, spe = 45))]
  Granbull,

  #[strum(props(hp = 65, atk = 95, def = 85, spa = 55, spd = 55, spe = 85))]
  QwilfishHisuian,

  #[strum(props(hp = 65, atk = 95, def = 85, spa = 55, spd = 55, spe = 85))]
  Qwilfish,

  #[strum(props(hp = 70, atk = 130, def = 100, spa = 55, spd = 80, spe = 65))]
  Scizor,

  #[strum(props(hp = 20, atk = 10, def = 230, spa = 10, spd = 230, spe = 5))]
  Shuckle,

  #[strum(props(hp = 80, atk = 125, def = 75, spa = 40, spd = 95, spe = 85))]
  Heracross,

  #[strum(props(hp = 55, atk = 95, def = 55, spa = 35, spd = 75, spe = 115))]
  SneaselHisuian,

  #[strum(props(hp = 55, atk = 95, def = 55, spa = 35, spd = 75, spe = 115))]
  Sneasel,

  #[strum(props(hp = 60, atk = 80, def = 50, spa = 50, spd = 50, spe = 40))]
  Teddiursa,

  #[strum(props(hp = 90, atk = 130, def = 75, spa = 75, spd = 75, spe = 55))]
  Ursaring,

  #[strum(props(hp = 40, atk = 40, def = 40, spa = 70, spd = 40, spe = 20))]
  Slugma,

  #[strum(props(hp = 60, atk = 50, def = 135, spa = 115, spd = 115, spe = 30))]
  Magcargo,

  #[strum(props(hp = 50, atk = 50, def = 40, spa = 30, spd = 30, spe = 50))]
  Swinub,

  #[strum(props(hp = 100, atk = 100, def = 80, spa = 60, spd = 60, spe = 50))]
  Piloswine,

  #[strum(props(hp = 60, atk = 55, def = 100, spa = 65, spd = 100, spe = 30))]
  CorsolaGalarian,

  #[strum(props(hp = 65, atk = 55, def = 95, spa = 65, spd = 95, spe = 35))]
  Corsola,

  #[strum(props(hp = 35, atk = 65, def = 35, spa = 65, spd = 35, spe = 65))]
  Remoraid,

  #[strum(props(hp = 75, atk = 105, def = 75, spa = 105, spd = 75, spe = 45))]
  Octillery,

  #[strum(props(hp = 55, atk = 85, def = 55, spa = 95, spd = 55, spe = 105))]
  Delibird,

  #[strum(props(hp = 85, atk = 40, def = 70, spa = 80, spd = 140, spe = 70))]
  Mantine,

  #[strum(props(hp = 85, atk = 80, def = 140, spa = 40, spd = 70, spe = 70))]
  Skarmory,

  #[strum(props(hp = 45, atk = 60, def = 30, spa = 80, spd = 50, spe = 65))]
  Houndour,

  #[strum(props(hp = 75, atk = 90, def = 50, spa = 110, spd = 80, spe = 95))]
  Houndoom,

  #[strum(props(hp = 75, atk = 95, def = 95, spa = 95, spd = 95, spe = 85))]
  Kingdra,

  #[strum(props(hp = 90, atk = 60, def = 60, spa = 40, spd = 40, spe = 40))]
  Phanpy,

  #[strum(props(hp = 90, atk = 120, def = 120, spa = 60, spd = 60, spe = 50))]
  Donphan,

  #[strum(props(hp = 85, atk = 80, def = 90, spa = 105, spd = 95, spe = 60))]
  Porygon2,

  #[strum(props(hp = 73, atk = 100, def = 62, spa = 85, spd = 65, spe = 85))]
  Stantler,

  #[strum(props(hp = 55, atk = 20, def = 35, spa = 20, spd = 45, spe = 100))]
  Smeargle,

  #[strum(props(hp = 35, atk = 35, def = 35, spa = 35, spd = 35, spe = 35))]
  Tyrogue,

  #[strum(props(hp = 50, atk = 95, def = 95, spa = 35, spd = 110, spe = 70))]
  Hitmontop,

  #[strum(props(hp = 45, atk = 30, def = 15, spa = 85, spd = 65, spe = 65))]
  Smoochum,

  #[strum(props(hp = 50, atk = 63, def = 37, spa = 65, spd = 55, spe = 100))]
  Elekid,

  #[strum(props(hp = 50, atk = 75, def = 37, spa = 70, spd = 55, spe = 83))]
  Magby,

  #[strum(props(hp = 95, atk = 80, def = 105, spa = 40, spd = 70, spe = 100))]
  Miltank,

  #[strum(props(hp = 255, atk = 10, def = 10, spa = 75, spd = 135, spe = 55))]
  Blissey,

  #[strum(props(hp = 90, atk = 85, def = 75, spa = 115, spd = 100, spe = 115))]
  Raikou,

  #[strum(props(hp = 115, atk = 115, def = 85, spa = 90, spd = 75, spe = 100))]
  Entei,

  #[strum(props(hp = 100, atk = 75, def = 115, spa = 90, spd = 115, spe = 85))]
  Suicune,

  #[strum(props(hp = 50, atk = 64, def = 50, spa = 45, spd = 50, spe = 41))]
  Larvitar,

  #[strum(props(hp = 70, atk = 84, def = 70, spa = 65, spd = 70, spe = 51))]
  Pupitar,

  #[strum(props(hp = 100, atk = 134, def = 110, spa = 95, spd = 100, spe = 61))]
  Tyranitar,

  #[strum(props(hp = 106, atk = 90, def = 130, spa = 90, spd = 154, spe = 110))]
  Lugia,

  #[strum(props(hp = 106, atk = 130, def = 90, spa = 110, spd = 154, spe = 90))]
  HoOh,

  #[strum(props(hp = 100, atk = 100, def = 100, spa = 100, spd = 100, spe = 100))]
  Celebi,

  #[strum(props(hp = 50, atk = 20, def = 40, spa = 20, spd = 40, spe = 20))]
  Azurill,

  #[strum(props(hp = 95, atk = 23, def = 48, spa = 23, spd = 48, spe = 23))]
  Wynaut,

  #[strum(props(hp = 75, atk = 100, def = 66, spa = 60, spd = 66, spe = 115))]
  Ambipom,

  #[strum(props(hp = 10, atk = 10, def = 10, spa = 10, spd = 10, spe = 10))]
  Egg,

  #[strum(props(hp = 10, atk = 10, def = 10, spa = 10, spd = 10, spe = 10))]
  Null,

  #[strum(props(hp = 60, atk = 60, def = 60, spa = 110, spd = 110, spe = 110))]
  Mismagius,

  #[strum(props(hp = 105, atk = 125, def = 52, spa = 105, spd = 52, spe = 71))]
  Honchkrow,

  #[strum(props(hp = 50, atk = 80, def = 95, spa = 10, spd = 45, spe = 10))]
  Bonsly,

  #[strum(props(hp = 20, atk = 25, def = 45, spa = 70, spd = 90, spe = 60))]
  MimeJr,

  #[strum(props(hp = 100, atk = 5, def = 5, spa = 15, spd = 65, spe = 30))]
  Happiny,

  #[strum(props(hp = 135, atk = 85, def = 45, spa = 40, spd = 85, spe = 5))]
  Munchlax,

  #[strum(props(hp = 45, atk = 20, def = 50, spa = 60, spd = 120, spe = 50))]
  Mantyke,

  #[strum(props(hp = 70, atk = 120, def = 65, spa = 45, spd = 85, spe = 125))]
  Weavile,

  #[strum(props(hp = 70, atk = 70, def = 115, spa = 130, spd = 90, spe = 60))]
  Magnezone,

  #[strum(props(hp = 110, atk = 85, def = 95, spa = 80, spd = 95, spe = 50))]
  Lickilicky,

  #[strum(props(hp = 120, atk = 140, def = 130, spa = 55, spd = 60, spe = 40))]
  Rhyperior,

  #[strum(props(hp = 100, atk = 100, def = 125, spa = 110, spd = 50, spe = 50))]
  Tangrowth,

  #[strum(props(hp = 75, atk = 123, def = 67, spa = 95, spd = 85, spe = 105))]
  Electivire,

  #[strum(props(hp = 75, atk = 95, def = 67, spa = 125, spd = 95, spe = 93))]
  Magmortar,

  #[strum(props(hp = 85, atk = 50, def = 95, spa = 120, spd = 115, spe = 80))]
  Togekiss,

  #[strum(props(hp = 86, atk = 76, def = 86, spa = 116, spd = 56, spe = 95))]
  Yanmega,

  #[strum(props(hp = 65, atk = 110, def = 130, spa = 60, spd = 65, spe = 95))]
  Leafeon,

  #[strum(props(hp = 65, atk = 60, def = 110, spa = 130, spd = 95, spe = 65))]
  Glaceon,

  #[strum(props(hp = 75, atk = 95, def = 125, spa = 45, spd = 75, spe = 95))]
  Gliscor,

  #[strum(props(hp = 110, atk = 130, def = 80, spa = 70, spd = 60, spe = 80))]
  Mamoswine,

  #[strum(props(hp = 85, atk = 80, def = 70, spa = 135, spd = 75, spe = 90))]
  PorygonZ,

  #[strum(props(hp = 95, atk = 65, def = 65, spa = 110, spd = 130, spe = 60))]
  Sylveon,

  #[strum(props(hp = 70, atk = 110, def = 100, spa = 50, spd = 60, spe = 50))]
  Perrserker,

  #[strum(props(hp = 60, atk = 95, def = 50, spa = 145, spd = 130, spe = 30))]
  Cursola,

  #[strum(props(hp = 62, atk = 135, def = 95, spa = 68, spd = 82, spe = 65))]
  Sirfetchd,

  #[strum(props(hp = 80, atk = 85, def = 75, spa = 110, spd = 100, spe = 70))]
  MrRime,

  #[strum(props(hp = 103, atk = 105, def = 72, spa = 105, spd = 75, spe = 65))]
  Wyrdeer,

  #[strum(props(hp = 70, atk = 130, def = 95, spa = 45, spd = 75, spe = 85))]
  Kleavor,

  #[strum(props(hp = 113, atk = 70, def = 120, spa = 135, spd = 65, spe = 52))]
  UrsalunaBloodmoon,

  #[strum(props(hp = 130, atk = 140, def = 105, spa = 45, spd = 80, spe = 50))]
  Ursaluna,

  #[strum(props(hp = 80, atk = 130, def = 60, spa = 40, spd = 80, spe = 120))]
  Sneasler,

  #[strum(props(hp = 85, atk = 115, def = 95, spa = 65, spd = 65, spe = 85))]
  Overqwil,

  #[strum(props(hp = 125, atk = 100, def = 80, spa = 85, spd = 75, spe = 55))]
  DudunsparceThreeSegment,

  #[strum(props(hp = 125, atk = 100, def = 80, spa = 85, spd = 75, spe = 55))]
  DudunsparceTwoSegment,

  #[strum(props(hp = 120, atk = 90, def = 70, spa = 120, spd = 70, spe = 70))]
  Farigiraf,

  #[strum(props(hp = 130, atk = 85, def = 70, spa = 45, spd = 100, spe = 20))]
  Clodsire,

  #[strum(props(hp = 110, atk = 115, def = 80, spa = 50, spd = 90, spe = 90))]
  Annihilape,

  #[strum(props(hp = 0, atk = 0, def = 0, spa = 0, spd = 0, spe = 0))]
  #[default]
  None,

  // Placeholder for forms that have empty indices
  #[strum(props(hp = 0, atk = 0, def = 0, spa = 0, spd = 0, spe = 0))]
  Placeholder,
}

impl PolishedPkmForm {

  pub fn get_ability(&self) -> &[PolishedAbility; 3] {
    POLISHED_PKM_FORM_TO_ABILITIES_MAPPING.get(self).unwrap()
  }

}