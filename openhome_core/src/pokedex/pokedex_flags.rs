use pkm_rs::{ohpkm::OhpkmV2, traits::HasSpeciesFormMetadata};
use pkm_rs_types::Gender;
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    strum::EnumIter,
    specta::Type,
    strum::Display,
)]
pub enum PokedexFlag {
    Male,
    Female,
    #[strum(to_string = "N's Pokémon")]
    NsPokemon,
    Totem,
    Gigantamax,
    Alpha,
    Titan,
}

fn is_true(v: bool) -> bool {
    v
}

impl PokedexFlag {
    pub fn matches(self, setter: &impl PokedexFlagSetter) -> bool {
        match self {
            PokedexFlag::Male => setter.get_gender() == Some(Gender::Male),
            PokedexFlag::Female => setter.get_gender() == Some(Gender::Female),
            PokedexFlag::NsPokemon => setter.get_is_ns_pokemon(),
            PokedexFlag::Totem => setter.get_is_totem_form(),
            PokedexFlag::Gigantamax => setter.get_can_gigantamax(),
            PokedexFlag::Alpha => setter.get_is_alpha(),
            PokedexFlag::Titan => setter.get_is_titan(),
        }
    }

    pub fn get_all_from(setter: &impl PokedexFlagSetter) -> impl Iterator<Item = Self> {
        PokedexFlag::iter().filter(|flag| flag.matches(setter))
    }
}

pub trait PokedexFlagSetter {
    fn get_gender(&self) -> Option<Gender>;
    fn get_is_ns_pokemon(&self) -> bool;
    fn get_is_totem_form(&self) -> bool;
    fn get_can_gigantamax(&self) -> bool;
    fn get_is_alpha(&self) -> bool;
    fn get_is_titan(&self) -> bool;
}

impl PokedexFlagSetter for OhpkmV2 {
    fn get_gender(&self) -> Option<Gender> {
        Some(self.gender())
    }

    fn get_is_ns_pokemon(&self) -> bool {
        self.is_ns_pokemon().is_some_and(is_true)
    }

    fn get_is_totem_form(&self) -> bool {
        self.get_form_metadata().is_totem_form()
    }

    fn get_can_gigantamax(&self) -> bool {
        self.can_gigantamax().is_some_and(is_true)
    }

    fn get_is_alpha(&self) -> bool {
        self.is_alpha()
    }

    fn get_is_titan(&self) -> bool {
        use pkm_rs_resources::ribbons::ModernRibbon;
        self.ribbons().includes(ModernRibbon::TitanMark)
    }
}
