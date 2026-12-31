use std::str::FromStr;

use pkm_rs::PluginIdentifier;
use pkm_rs::ohpkm::OhpkmV2;
use pkm_rs::traits::HasSpeciesFormMetadata;
use pkm_rs_resources::items::{Item as HeldItem, ItemIndex};
use pkm_rs_resources::moves::{MoveIndex, MoveSlot};
use pkm_rs_resources::species::mega_evolutions::{mega_forms_for_stone, mega_stone_for_form};
use pkm_rs_resources::species::{GetSpeciesMetadata, HasSpeciesForm, SpeciesForm};
use pkm_rs_types::form::{
    AEGISLASH_BLADE, CASTFORM_RAINY, CASTFORM_SNOWY, CASTFORM_SUNNY, CHERRIM_SUNSHINE,
    CRAMORANT_GORGING, CRAMORANT_GULPING, DARMANITAN_GALAR_BASE, DARMANITAN_GALAR_ZEN,
    DARMANITAN_ZEN, EISCUE_NOICE, GRENINJA_ASH, GRENINJA_BATTLE_BOND, GRENINJA_MEGA,
    GROUDON_PRIMAL, KELDEO_RESOLUTE, KORAIDON_GLIDE, KORAIDON_LIMITED, KORAIDON_SPRINT,
    KORAIDON_SWIM, KYOGRE_PRIMAL, MELOETTA_PIROUETTE, MIMIKYU_BUSTED, MIRAIDON_AQUATIC,
    MIRAIDON_DRIVE, MIRAIDON_GLIDE, MIRAIDON_LOW_POWER, MORPEKO_HANGRY, NECROZMA_DAWN_WINGS,
    NECROZMA_DUSK_MANE, NECROZMA_ULTRA, PALAFIN_HERO, RAYQUAZA_MEGA, TERAPAGOS_STELLAR,
    TERAPAGOS_TERASTAL, WISHIWASHI_SCHOOL, XERNEAS_ACTIVE, ZACIAN_CROWNED, ZAMAZENTA_CROWNED,
    ZYGARDE_10_POWER_CONSTRUCT, ZYGARDE_50_POWER_CONSTRUCT, ZYGARDE_COMPLETE, ZYGARDE_MEGA,
};
use pkm_rs_types::{JsResult, NationalDex, Origin, OriginGame, ShinyLeaves, ShinyLeavesUpdate};
use serde::Serialize;
use strum::Display;

use crate::updates_wasm::{PokedexUpdatableMonWasm, PokedexUpdatableMonWasmValidated};
use crate::{PokedexFlag, PokedexFlagSetter, PokedexLevel};

#[cfg_attr(feature = "desktop", derive(specta::Type))]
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

#[cfg_attr(feature = "desktop", derive(specta::Type, tsify::Tsify))]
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

pub trait PokedexUpdatableMon: HasSpeciesForm + PokedexFlagSetter + std::fmt::Debug {
    fn get_held_item(&self) -> Option<HeldItem>;
    fn get_moves(&self) -> impl IntoIterator<Item = MoveSlot>;
    fn get_origin(&self) -> Option<Origin>;
    fn get_is_shiny(&self) -> bool;
    fn get_shiny_leaves(&self) -> Option<ShinyLeaves>;
    fn get_level(&self) -> u8;
}

impl PokedexUpdatableMon for OhpkmV2 {
    fn get_held_item(&self) -> Option<HeldItem> {
        self.held_item()
    }

    fn get_moves(&self) -> impl IntoIterator<Item = MoveSlot> {
        self.moves().into_iter().map(|slot| slot.move_index)
    }

    fn get_origin(&self) -> Option<Origin> {
        Some(match self.plugin_origin() {
            Some(extra_game_string) => Origin::Extra(extra_game_string),
            None => Origin::Official(self.game_of_origin()),
        })
    }

    fn get_is_shiny(&self) -> bool {
        self.is_shiny()
    }

    fn get_shiny_leaves(&self) -> Option<ShinyLeaves> {
        self.shiny_leaves()
    }

    fn get_level(&self) -> u8 {
        self.calculate_level()
    }
}

fn entry_unlocked_via_item(species_form: SpeciesForm, held_item: HeldItem) -> Option<SpeciesForm> {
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
        (ND::Xerneas, _) => form_entry(XERNEAS_ACTIVE),
        (ND::Minior, 7..=13) => form_entry(form_index - 7), // meteor forms are battle only, first 7 are meteor forms
        (ND::Mimikyu, _) => form_entry(MIMIKYU_BUSTED),
        (ND::Eiscue, _) => form_entry(EISCUE_NOICE),
        (ND::Morpeko, _) => form_entry(MORPEKO_HANGRY),
        (ND::Palafin, _) => form_entry(PALAFIN_HERO),
        _ => None,
    }
}

const MINIOR_CORE_CONDITIONS: &[FormUnlockConditions; 7] = &{
    let mut minior_unlocks = [FormUnlockConditions::empty(); 7];

    let mut i: usize = 0;
    while i < 7 {
        let meteor_form_index = i as u16;
        let core_form_index = meteor_form_index + 7;

        minior_unlocks[i] = Form(core_form_index).unlocks_with_other_form(meteor_form_index);
        i += 1;
    }

    minior_unlocks
};

fn all_species_unlock_conditions(national_dex: NationalDex) -> Vec<FormUnlockConditions> {
    match national_dex {
        Dex::Castform => vec![
            Form(CASTFORM_SUNNY).unlocks_automatically(),
            Form(CASTFORM_RAINY).unlocks_automatically(),
            Form(CASTFORM_SNOWY).unlocks_automatically(),
        ],

        Dex::Groudon => vec![Form(GROUDON_PRIMAL).unlocks_with_held_item(Item::RedOrb)],
        Dex::Kyogre => vec![Form(KYOGRE_PRIMAL).unlocks_with_held_item(Item::BlueOrb)],
        Dex::Rayquaza => vec![Form(RAYQUAZA_MEGA).unlocks_with_move(DRAGON_ASCENT)],

        Dex::Cherrim => vec![Form(CHERRIM_SUNSHINE).unlocks_automatically()],

        Dex::Darmanitan => vec![
            Form(DARMANITAN_ZEN).unlocks_automatically(),
            Form(DARMANITAN_GALAR_ZEN).unlocks_with_other_form(DARMANITAN_GALAR_BASE),
        ],
        Dex::Keldeo => vec![Form(KELDEO_RESOLUTE).unlocks_automatically()],
        Dex::Meloetta => vec![Form(MELOETTA_PIROUETTE).unlocks_automatically()],

        Dex::Greninja => vec![
            Form(GRENINJA_ASH).unlocks_with_other_form(GRENINJA_BATTLE_BOND),
            Form(GRENINJA_MEGA).unlocks_with_held_item(Item::Greninjite),
        ],
        Dex::Aegislash => vec![Form(AEGISLASH_BLADE).unlocks_automatically()],
        Dex::Xerneas => vec![Form(XERNEAS_ACTIVE).unlocks_automatically()],
        Dex::Zygarde => vec![
            Form(ZYGARDE_COMPLETE).unlocks_with_other_form(ZYGARDE_10_POWER_CONSTRUCT),
            Form(ZYGARDE_COMPLETE).unlocks_with_other_form(ZYGARDE_50_POWER_CONSTRUCT),
            Form(ZYGARDE_MEGA)
                .unlocked_if(ZYGARDE_10_POWER_CONSTRUCT)
                .holds_item(Item::Zygardite),
            Form(ZYGARDE_MEGA)
                .unlocked_if(ZYGARDE_50_POWER_CONSTRUCT)
                .holds_item(Item::Zygardite),
        ],

        Dex::Wishiwashi => vec![Form(WISHIWASHI_SCHOOL).unlocks_with_level(20)],
        Dex::Minior => MINIOR_CORE_CONDITIONS.to_vec(),
        Dex::Mimikyu => vec![Form(MIMIKYU_BUSTED).unlocks_automatically()],

        Dex::Cramorant => vec![
            Form(CRAMORANT_GULPING).unlocks_automatically(),
            Form(CRAMORANT_GORGING).unlocks_automatically(),
        ],
        Dex::Eiscue => vec![Form(EISCUE_NOICE).unlocks_automatically()],
        Dex::Morpeko => vec![Form(MORPEKO_HANGRY).unlocks_automatically()],

        // two ultra necrozma unlock methods (either one is sufficient)
        Dex::Necrozma => vec![
            Form(NECROZMA_ULTRA)
                .unlocked_if(NECROZMA_DAWN_WINGS)
                .holds_item(Item::UltranecroziumZHeld),
            Form(NECROZMA_ULTRA)
                .unlocked_if(NECROZMA_DUSK_MANE)
                .holds_item(Item::UltranecroziumZHeld),
        ],

        // hero duo crowned forms
        Dex::Zacian => vec![Form(ZACIAN_CROWNED).unlocks_with_held_item(Item::RustedSword)],
        Dex::Zamazenta => vec![Form(ZAMAZENTA_CROWNED).unlocks_with_held_item(Item::RustedShield)],

        Dex::Palafin => vec![Form(PALAFIN_HERO).unlocks_automatically()],
        Dex::Koraidon => vec![
            Form(KORAIDON_LIMITED).unlocks_automatically(),
            Form(KORAIDON_SPRINT).unlocks_automatically(),
            Form(KORAIDON_SWIM).unlocks_automatically(),
            Form(KORAIDON_GLIDE).unlocks_automatically(),
        ],
        Dex::Miraidon => vec![
            Form(MIRAIDON_LOW_POWER).unlocks_automatically(),
            Form(MIRAIDON_DRIVE).unlocks_automatically(),
            Form(MIRAIDON_AQUATIC).unlocks_automatically(),
            Form(MIRAIDON_GLIDE).unlocks_automatically(),
        ],
        Dex::Terapagos => vec![
            Form(TERAPAGOS_TERASTAL).unlocks_automatically(),
            Form(TERAPAGOS_STELLAR).unlocks_automatically(),
        ],

        _ => mega_unlock_conditions(national_dex),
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
        Some(Origin::Official(origin_game)) => Some(Field::OfficialGame(origin_game)),
        Some(Origin::Extra(id_str))
            if let Ok(extra_game_id) = PluginIdentifier::from_str(&id_str) =>
        {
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
    for unlocked_entry in single_entry_auto_unlocks(source_species_form)
        .into_iter()
        .chain(multi_entry_auto_unlocks(source_species_form))
    {
        for update in &source_mon_updates {
            all_updates.push(update.copied_for(unlocked_entry));
        }
    }

    if let Some(held_item) = source_mon.get_held_item()
        && let Some(unlocked_entry) = entry_unlocked_via_item(source_species_form, held_item)
    {
        for update in &source_mon_updates {
            all_updates.push(update.copied_for(unlocked_entry));
        }
    }

    let national_dex = source_mon.national_dex();
    for unlocked_entry in unlockable_entries(national_dex)
        .forms_unlocked_by(source_mon)
        .iter()
        .map(|&form| SpeciesForm::assert_with_ndex(national_dex, form))
    {
        for update in &source_mon_updates {
            all_updates.push(update.copied_for(unlocked_entry));
        }
    }

    all_updates
}
#[cfg(feature = "desktop")]
use pkm_rs_types::TryIntoTs;
#[cfg(feature = "desktop")]
use tsify::Ts;
#[cfg(feature = "desktop")]
use wasm_bindgen::prelude::*;

#[cfg_attr(feature = "desktop", wasm_bindgen(js_name = pokedexUpdatesForMonWasm))]
pub fn pokedex_updates_for_mon_wasm(
    source_mon: &Ts<PokedexUpdatableMonWasm>,
) -> JsResult<Vec<Ts<EntryUpdate>>> {
    let validated: PokedexUpdatableMonWasmValidated =
        PokedexUpdatableMonWasmValidated::try_from(source_mon.to_rust()?)?;

    pokedex_updates_for_mon(&validated)
        .into_iter()
        .map(|update| update.try_into_ts())
        .collect()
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

pub fn mega_unlock_conditions(national_dex: NationalDex) -> Vec<FormUnlockConditions> {
    national_dex
        .get_species_metadata()
        .forms
        .iter()
        .filter(|form| form.is_mega)
        .filter_map(|form| {
            mega_stone_for_form(&form.species_form())
                .map(|item_idx| (Form(form.form_index), item_idx))
        })
        .flat_map(|(form, mega_stone)| vec![form.unlocks_with_held_item_raw(mega_stone)])
        .collect()
}

#[derive(Debug, Clone, Copy)]
pub struct FormUnlockConditions {
    form_index: u16,
    condition: UnlockCondition,
}

impl FormUnlockConditions {
    fn is_unlocked_by(&self, mon: &impl PokedexUpdatableMon) -> bool {
        self.condition.satisfied_by_mon(mon)
    }

    const fn empty() -> Self {
        Self {
            form_index: 0,
            condition: UnlockCondition::Automatic,
        }
    }
}

impl From<FormUnlockConditions> for Conditions {
    fn from(value: FormUnlockConditions) -> Self {
        Conditions::One(value)
    }
}

#[derive(Debug, Clone, Copy)]
enum UnlockCondition {
    Automatic,
    HeldItem(HeldItemCondition),
    BagItem(ItemIndex),
    Move(MoveCondition),
    Level(u8),
    OtherForm(u16),
}

impl UnlockCondition {
    const fn held_item(required_form: Option<u16>, item: u16) -> Self {
        Self::HeldItem(HeldItemCondition {
            required_form,
            item,
        })
    }

    fn satisfied_by_mon(&self, mon: &impl PokedexUpdatableMon) -> bool {
        match self {
            Self::HeldItem(condition) => condition.is_satisifed_by(mon),
            Self::BagItem(..) => false, // unlocked via item bag, mon will never unlock
            Self::Move(condition) => condition.is_satisfied_by(mon),
            Self::Automatic => true,
            Self::OtherForm(form_index) => mon.form_index() == *form_index,
            Self::Level(level) => mon.get_level() >= *level,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct HeldItemCondition {
    required_form: Option<u16>,
    item: u16,
}

impl HeldItemCondition {
    fn is_satisifed_by(&self, mon: &impl PokedexUpdatableMon) -> bool {
        mon.get_held_item().is_some_and(|i| i.get() == self.item)
            && self.required_form.is_none_or(|rf| rf == mon.form_index())
    }
}

#[derive(Debug, Clone, Copy)]
struct MoveCondition(MoveIndex);

impl MoveCondition {
    fn is_satisfied_by(&self, mon: &impl PokedexUpdatableMon) -> bool {
        mon.get_moves()
            .into_iter()
            .any(|move_slot| move_slot.index().is_some_and(|index| index == self.0))
    }
}

#[derive(Debug, Clone, Copy)]
struct LevelCondition(u8);

impl LevelCondition {
    fn is_satisfied_by(&self, mon: &impl PokedexUpdatableMon) -> bool {
        mon.get_level() >= self.0
    }
}

use ItemIndex as Item;
use NationalDex as Dex;

type FormIndex = u16;
struct Form(FormIndex);

impl Form {
    const fn unlocks_with_held_item(self, item: ItemIndex) -> FormUnlockConditions {
        FormUnlockConditions {
            form_index: self.0,
            condition: UnlockCondition::held_item(None, item as u16),
        }
    }

    const fn unlocks_with_held_item_raw(self, item: u16) -> FormUnlockConditions {
        FormUnlockConditions {
            form_index: self.0,
            condition: UnlockCondition::held_item(None, item),
        }
    }

    const fn unlocks_with_inventory_item(self, item: ItemIndex) -> FormUnlockConditions {
        FormUnlockConditions {
            form_index: self.0,
            condition: UnlockCondition::BagItem(item),
        }
    }

    const fn unlocked_if(self, required_form: FormIndex) -> FormPrerequisite {
        FormPrerequisite {
            will_register: self,
            required_form,
        }
    }

    const fn unlocks_with_move(self, m: MoveIndex) -> FormUnlockConditions {
        FormUnlockConditions {
            form_index: self.0,
            condition: UnlockCondition::Move(MoveCondition(m)),
        }
    }

    const fn unlocks_automatically(self) -> FormUnlockConditions {
        FormUnlockConditions {
            form_index: self.0,
            condition: UnlockCondition::Automatic,
        }
    }

    const fn unlocks_with_other_form(self, required_form: FormIndex) -> FormUnlockConditions {
        FormUnlockConditions {
            form_index: self.0,
            condition: UnlockCondition::OtherForm(required_form),
        }
    }

    const fn unlocks_with_level(self, level: u8) -> FormUnlockConditions {
        FormUnlockConditions {
            form_index: self.0,
            condition: UnlockCondition::Level(level),
        }
    }
}

struct FormPrerequisite {
    will_register: Form,
    required_form: FormIndex,
}

impl FormPrerequisite {
    const fn holds_item(self, item: Item) -> FormUnlockConditions {
        let Form(form_index) = self.will_register;
        FormUnlockConditions {
            form_index,
            condition: UnlockCondition::held_item(Some(self.required_form), item as u16),
        }
    }
}

pub enum Conditions {
    Automatic,
    One(FormUnlockConditions),
    Any(&'static [FormUnlockConditions]),
}

impl Conditions {
    fn forms_unlocked_by(&self, mon: &impl PokedexUpdatableMon) -> Vec<u16> {
        let form_if_unlocked =
            |entry: &FormUnlockConditions| entry.is_unlocked_by(mon).then_some(entry.form_index);
        match self {
            Self::Automatic => vec![],
            Self::One(entry) => form_if_unlocked(entry).into_iter().collect(),
            Self::Any(entries) => entries.iter().filter_map(form_if_unlocked).collect(),
        }
    }
}

const NECROZMA_UNLOCKS: &[FormUnlockConditions] = &[
    Form(NECROZMA_ULTRA)
        .unlocked_if(NECROZMA_DAWN_WINGS)
        .holds_item(Item::UltranecroziumZHeld),
    Form(NECROZMA_ULTRA)
        .unlocked_if(NECROZMA_DUSK_MANE)
        .holds_item(Item::UltranecroziumZHeld),
];

const DRAGON_ASCENT: MoveIndex = MoveIndex::from_u16(620).expect("620 is a valid move");

pub const fn unlockable_entries(national_dex: NationalDex) -> Conditions {
    match national_dex {
        Dex::Groudon => Conditions::One(Form(GROUDON_PRIMAL).unlocks_with_held_item(Item::RedOrb)),
        Dex::Kyogre => Conditions::One(Form(KYOGRE_PRIMAL).unlocks_with_held_item(Item::BlueOrb)),
        Dex::Rayquaza => Conditions::One(Form(RAYQUAZA_MEGA).unlocks_with_move(DRAGON_ASCENT)),
        //
        // two ultra necrozma unlock methods
        Dex::Necrozma => Conditions::Any(NECROZMA_UNLOCKS),
        //
        // hero duo crowned forms
        Dex::Zacian => {
            Conditions::One(Form(ZACIAN_CROWNED).unlocks_with_held_item(Item::RustedSword))
        }
        Dex::Zamazenta => {
            Conditions::One(Form(ZAMAZENTA_CROWNED).unlocks_with_held_item(Item::RustedShield))
        }
        _ => Conditions::Automatic,
    }
}

#[cfg(test)]
mod tests {
    use pkm_rs_resources::species::GetSpeciesMetadata;

    use crate::Result;

    use super::*;

    fn ohpkm_with_item(
        national_dex: NationalDex,
        form_index: u16,
        item: ItemIndex,
    ) -> Result<OhpkmV2> {
        let mut ohpkm = OhpkmV2::default_with_species(national_dex as u16, form_index)?;
        ohpkm.set_held_item_index(item as u16);

        Ok(ohpkm)
    }

    fn ohpkm_base_with_item(national_dex: NationalDex, item: ItemIndex) -> Result<OhpkmV2> {
        let mut ohpkm = OhpkmV2::default_with_species(national_dex as u16, 0)?;
        ohpkm.set_held_item_index(item as u16);

        Ok(ohpkm)
    }

    fn unlocks_dex_form(mon: &OhpkmV2, form_index: u16) -> bool {
        all_species_unlock_conditions(mon.national_dex())
            .iter()
            .any(|cond| cond.form_index == form_index && cond.is_unlocked_by(mon))
    }

    #[test]
    fn expected_items_and_forms_unlock() -> Result<()> {
        use ItemIndex as I;
        use NationalDex as ND;

        let castform = OhpkmV2::default_with_species(ND::Castform as u16, 0)?;
        assert!(unlocks_dex_form(&castform, CASTFORM_SNOWY));

        let groudon_orb = ohpkm_base_with_item(ND::Groudon, I::RedOrb)?;
        assert!(unlocks_dex_form(&groudon_orb, GROUDON_PRIMAL));

        let necrozma_dawn =
            ohpkm_with_item(ND::Necrozma, NECROZMA_DAWN_WINGS, I::UltranecroziumZHeld)?;
        assert!(unlocks_dex_form(&necrozma_dawn, NECROZMA_ULTRA));

        let necrozma_dusk =
            ohpkm_with_item(ND::Necrozma, NECROZMA_DUSK_MANE, I::UltranecroziumZHeld)?;
        assert!(unlocks_dex_form(&necrozma_dusk, NECROZMA_ULTRA));

        Ok(())
    }

    #[test]
    fn all_battle_forms_have_conditions() -> Result<()> {
        for national_dex in NationalDex::all() {
            for form in national_dex.get_species_metadata().forms {
                if !form.is_battle_only {
                    continue;
                }

                dbg!(form.form_name);
                if !dbg!(all_species_unlock_conditions(national_dex))
                    .iter()
                    .any(|conds| conds.form_index == form.form_index)
                {
                    panic!("Battle form has no unlock conditions: {}", form.form_name)
                }
            }
        }

        Ok(())
    }
}
