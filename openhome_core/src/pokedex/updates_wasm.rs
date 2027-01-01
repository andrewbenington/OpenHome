use crate::{PokedexFlagSetter, PokedexUpdatableMon};
use pkm_rs_resources::moves::MoveSlot;
use pkm_rs_resources::species::SpeciesForm;
use pkm_rs_resources::{items::Item, species::HasSpeciesForm};
use pkm_rs_types::{Gender, Origin, ShinyLeaves};

#[derive(Debug, Clone, specta::Type, tsify::Tsify, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokedexUpdateFieldsWasm {
    gender: Option<Gender>,
    held_item_index: Option<u16>,
    moves: Vec<MoveSlot>,
    level: u8,
    origin: Option<Origin>,
    is_shiny: bool,
    is_alpha: bool,
    can_gigantamax: bool,
    is_ns_pokemon: bool,
    is_titan: bool,
    shiny_leaves: Option<ShinyLeaves>,
}

#[derive(Debug, Clone, specta::Type, tsify::Tsify, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PokedexUpdatableMonWasm {
    national_dex: u16,
    form_index: u16,
    fields: PokedexUpdateFieldsWasm,
}

#[derive(Debug, Clone)]
pub struct PokedexUpdatableMonWasmValidated(SpeciesForm, PokedexUpdateFieldsWasm);

impl HasSpeciesForm for PokedexUpdatableMonWasmValidated {
    fn species_form(&self) -> pkm_rs_resources::species::SpeciesForm {
        self.0
    }
}

impl TryFrom<PokedexUpdatableMonWasm> for PokedexUpdatableMonWasmValidated {
    type Error = pkm_rs_resources::Error;

    fn try_from(value: PokedexUpdatableMonWasm) -> Result<Self, Self::Error> {
        let species_form = SpeciesForm::new(value.national_dex, value.form_index)?;

        Ok(Self(species_form, value.fields))
    }
}

impl PokedexFlagSetter for PokedexUpdatableMonWasmValidated {
    fn get_gender(&self) -> Option<Gender> {
        self.1.gender
    }

    fn get_is_ns_pokemon(&self) -> bool {
        self.1.is_ns_pokemon
    }

    fn get_is_totem_form(&self) -> bool {
        self.0.get_form_metadata().is_totem_form()
    }

    fn get_can_gigantamax(&self) -> bool {
        self.1.can_gigantamax
    }

    fn get_is_alpha(&self) -> bool {
        self.1.is_alpha
    }

    fn get_is_titan(&self) -> bool {
        self.1.is_titan
    }
}

impl PokedexUpdatableMon for PokedexUpdatableMonWasmValidated {
    fn get_held_item(&self) -> Option<Item> {
        self.1.held_item_index.and_then(Item::from_index)
    }

    fn get_moves(&self) -> impl IntoIterator<Item = MoveSlot> {
        self.1.moves.iter().cloned()
    }

    fn get_origin(&self) -> Option<Origin> {
        self.1.origin.clone()
    }

    fn get_is_shiny(&self) -> bool {
        self.1.is_shiny
    }

    fn get_shiny_leaves(&self) -> Option<ShinyLeaves> {
        self.1.shiny_leaves
    }

    fn get_level(&self) -> u8 {
        self.1.level
    }
}
