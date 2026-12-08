use std::str::FromStr;

use pkm_rs::PluginIdentifier;
use pkm_rs::ohpkm::OhpkmV2;
use pkm_rs_resources::items::{Item, ItemIndex};
use pkm_rs_resources::moves::MoveSlot;
use pkm_rs_resources::species::mega_evolutions::mega_forms_for_stone;
use pkm_rs_resources::species::{HasSpeciesForm, SpeciesForm};
use pkm_rs_types::form::{
    AEGISLASH_BLADE, CASTFORM_RAINY, CASTFORM_SNOWY, CASTFORM_SUNNY, CHERRIM_SUNSHINE,
    CRAMORANT_GORGING, CRAMORANT_GULPING, EISCUE_NOICE, GROUDON_PRIMAL, KELDEO_RESOLUTE,
    KORAIDON_GLIDE, KORAIDON_LIMITED, KORAIDON_SPRINT, KORAIDON_SWIM, KYOGRE_PRIMAL,
    MIMIKYU_BUSTED, MIRAIDON_AQUATIC, MIRAIDON_DRIVE, MIRAIDON_GLIDE, MIRAIDON_LOW_POWER,
    MORPEKO_HANGRY, NECROZMA_DAWN_WINGS, NECROZMA_DUSK_MANE, NECROZMA_ULTRA, PALAFIN_HERO,
    TERAPAGOS_STELLAR, TERAPAGOS_TERASTAL, ZACIAN_CROWNED, ZAMAZENTA_CROWNED,
};
use pkm_rs_types::{NationalDex, OriginGame, ShinyLeaves, ShinyLeavesUpdate};
use serde::Serialize;
use strum::Display;

use crate::{PokedexFlag, PokedexFlagSetter, PokedexLevel};

#[derive(Debug, Clone, Copy, Serialize, Display)]
pub enum PokedexField {
    #[strum(to_string = "Level increased to {0}")]
    Level(PokedexLevel),
    #[strum(to_string = "Registered for {0}")]
    OfficialGame(OriginGame),
    #[strum(to_string = "Registered for {0}")]
    ExtraGame(PluginIdentifier),
    #[strum(to_string = "{0} variant registered")]
    Flag(PokedexFlag),
    #[strum(transparent)]
    ShinyLeaves(ShinyLeavesUpdate),
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct EntryUpdate {
    national_dex: NationalDex,
    form_index: u16,
    field: PokedexField,
}

impl EntryUpdate {
    pub fn new(species_form: SpeciesForm, field: PokedexField) -> Self {
        let (national_dex, form_index) = species_form.split();
        Self {
            national_dex,
            form_index,
            field,
        }
    }

    pub fn copied_for(&self, species_form: SpeciesForm) -> Self {
        let (national_dex, form_index) = species_form.split();
        Self {
            national_dex,
            form_index,
            ..*self
        }
    }

    pub fn get_national_dex(&self) -> NationalDex {
        self.national_dex
    }

    pub fn get_form_index(&self) -> u16 {
        self.form_index
    }

    pub fn get_field(&self) -> PokedexField {
        self.field
    }
}

type ExtraGameString = String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    Official(OriginGame),
    Extra(ExtraGameString),
}

pub trait PokedexUpdatableMon: HasSpeciesForm + PokedexFlagSetter {
    fn get_held_item(&self) -> Option<Item>;
    fn get_moves(&self) -> impl IntoIterator<Item = MoveSlot>;
    fn get_origin(&self) -> Origin;
    fn get_is_shiny(&self) -> bool;
    fn get_shiny_leaves(&self) -> Option<ShinyLeaves>;
}

impl PokedexUpdatableMon for OhpkmV2 {
    fn get_held_item(&self) -> Option<Item> {
        self.held_item()
    }

    fn get_moves(&self) -> impl IntoIterator<Item = MoveSlot> {
        self.moves().into_iter().map(|slot| slot.move_index)
    }

    fn get_origin(&self) -> Origin {
        match self.plugin_origin() {
            Some(extra_game_string) => Origin::Extra(extra_game_string),
            None => Origin::Official(self.game_of_origin()),
        }
    }

    fn get_is_shiny(&self) -> bool {
        self.is_shiny()
    }

    fn get_shiny_leaves(&self) -> Option<ShinyLeaves> {
        self.shiny_leaves()
    }
}

fn entry_unlocked_via_item(species_form: SpeciesForm, held_item: Item) -> Option<SpeciesForm> {
    let item_index = ItemIndex::try_from(held_item.get()).ok()?;
    let (national_dex, form_index) = species_form.split();

    let form_entry =
        |form_for_entry: u16| Some(SpeciesForm::assert_with_ndex(national_dex, form_for_entry));

    use ItemIndex as I;
    use NationalDex as ND;

    match (national_dex, form_index, item_index) {
        (ND::Groudon, _, I::RedOrb) => form_entry(GROUDON_PRIMAL),
        (ND::Kyogre, _, I::BlueOrb) => form_entry(KYOGRE_PRIMAL),
        (ND::Necrozma, NECROZMA_DAWN_WINGS, I::UltranecroziumZHeld) => form_entry(NECROZMA_ULTRA),
        (ND::Necrozma, NECROZMA_DUSK_MANE, I::UltranecroziumZHeld) => form_entry(NECROZMA_ULTRA),
        (ND::Zacian, _, I::RustedSword) => form_entry(ZACIAN_CROWNED),
        (ND::Zamazenta, _, I::RustedShield) => form_entry(ZAMAZENTA_CROWNED),
        _ => None,
    }
}

fn single_entry_auto_unlocks(species_form: SpeciesForm) -> Option<SpeciesForm> {
    let (national_dex, form_index) = species_form.split();

    let form_entry =
        |form_for_entry: u16| Some(SpeciesForm::assert_with_ndex(national_dex, form_for_entry));

    use NationalDex as ND;
    match (national_dex, form_index) {
        (ND::Cherrim, _) => form_entry(CHERRIM_SUNSHINE),
        (ND::Darmanitan, 0 | 2) => form_entry(form_index + 1),
        (ND::Keldeo, _) => form_entry(KELDEO_RESOLUTE),
        (ND::Meloetta, _) => form_entry(KELDEO_RESOLUTE),
        (ND::Aegislash, _) => form_entry(AEGISLASH_BLADE),
        (ND::Minior, 7..=13) => form_entry(form_index - 7), // meteor forms are battle only, first 7 are meteor forms
        (ND::Mimikyu, _) => form_entry(MIMIKYU_BUSTED),
        (ND::Eiscue, _) => form_entry(EISCUE_NOICE),
        (ND::Morpeko, _) => form_entry(MORPEKO_HANGRY),
        (ND::Palafin, _) => form_entry(PALAFIN_HERO),
        _ => None,
    }
}

fn multi_entry_auto_unlocks(species_form: SpeciesForm) -> Vec<SpeciesForm> {
    let (national_dex, form_index) = species_form.split();

    let form_entry =
        |form_for_entry: u16| SpeciesForm::assert_with_ndex(national_dex, form_for_entry);

    use NationalDex as ND;
    match (national_dex, form_index) {
        (ND::Castform, _) => vec![
            form_entry(CASTFORM_SUNNY),
            form_entry(CASTFORM_RAINY),
            form_entry(CASTFORM_SNOWY),
        ],
        (ND::Cramorant, _) => vec![form_entry(CRAMORANT_GULPING), form_entry(CRAMORANT_GORGING)],
        (ND::Koraidon, _) => vec![
            form_entry(KORAIDON_LIMITED),
            form_entry(KORAIDON_SPRINT),
            form_entry(KORAIDON_SWIM),
            form_entry(KORAIDON_GLIDE),
        ],
        (ND::Miraidon, _) => vec![
            form_entry(MIRAIDON_LOW_POWER),
            form_entry(MIRAIDON_DRIVE),
            form_entry(MIRAIDON_AQUATIC),
            form_entry(MIRAIDON_GLIDE),
        ],
        (ND::Terapagos, _) => vec![
            form_entry(TERAPAGOS_TERASTAL),
            form_entry(TERAPAGOS_STELLAR),
        ],
        _ => vec![],
    }
}

pub fn pokedex_updates_for_mon(source_mon: &impl PokedexUpdatableMon) -> Vec<EntryUpdate> {
    use PokedexField as Field;

    let source_species_form = source_mon.species_form();

    // build updates for passed mon
    let source_mon_dex_level = match source_mon.get_is_shiny() {
        true => PokedexLevel::ShinyCaught,
        false => PokedexLevel::Caught,
    };

    // if no extra game id is present use the origin game, otherwise try and use the extra game id
    // if it is recognized. if unrecognized, do nothing.
    let game_field = match source_mon.get_origin() {
        Origin::Official(origin_game) => Some(Field::OfficialGame(origin_game)),
        Origin::Extra(id_str) if let Ok(extra_game_id) = PluginIdentifier::from_str(&id_str) => {
            Some(Field::ExtraGame(extra_game_id))
        }
        _ => None,
    };

    let flag_fields = PokedexFlag::get_all_from(source_mon).map(Field::Flag);

    let shiny_leaves_fields = match source_mon.get_shiny_leaves() {
        Some(leaves) => leaves.into_updates().map(Field::ShinyLeaves).collect(),
        None => vec![],
    };

    let source_mon_updates: Vec<EntryUpdate> = [Field::Level(source_mon_dex_level)]
        .into_iter()
        .chain(game_field)
        .chain(flag_fields)
        .chain(shiny_leaves_fields)
        .map(|field| EntryUpdate::new(source_species_form, field))
        .collect();

    let mut all_updates: Vec<EntryUpdate> = source_mon_updates.clone();

    for mega_update in mega_form_updates(source_mon, source_mon_dex_level) {
        all_updates.push(mega_update);
    }

    // if one or more forms are automatically unlocked from this form, those should all
    // be updated with the pokedex data from this form
    for auto_unlock in single_entry_auto_unlocks(source_species_form)
        .into_iter()
        .chain(multi_entry_auto_unlocks(source_species_form))
    {
        for update in &source_mon_updates {
            all_updates.push(update.copied_for(auto_unlock));
        }
    }

    if let Some(held_item) = source_mon.get_held_item()
        && let Some(item_unlock) = entry_unlocked_via_item(source_species_form, held_item)
    {
        for update in &source_mon_updates {
            all_updates.push(update.copied_for(item_unlock));
        }
    }

    all_updates
}

pub fn mega_form_updates(
    source_mon: &impl PokedexUpdatableMon,
    source_mon_dex_level: PokedexLevel,
) -> Vec<EntryUpdate> {
    let mut updates: Vec<EntryUpdate> = vec![];

    let held_item = match source_mon.get_held_item() {
        Some(item) if item.is_mega_stone() => item,
        _ => return updates,
    };

    for mega_species_form in mega_forms_for_stone(held_item.get()) {
        let mega_dex_level = if mega_species_form.get_ndex() == source_mon.national_dex() {
            source_mon_dex_level
        } else {
            PokedexLevel::Caught
        };

        updates.push(EntryUpdate::new(
            *mega_species_form,
            PokedexField::Level(mega_dex_level),
        ));
    }

    updates
}
