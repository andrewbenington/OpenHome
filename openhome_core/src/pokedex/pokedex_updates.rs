use std::str::FromStr;

use pkm_rs::PluginIdentifier;
use pkm_rs::ohpkm::OhpkmV2;
use pkm_rs::traits::HasSpeciesFormMetadata;
use pkm_rs_resources::items::{Item as HeldItem, ItemIndex};
use pkm_rs_resources::moves::{MoveIndex, MoveSlot};
use pkm_rs_resources::species::mega_evolutions::mega_stone_for_form;
use pkm_rs_resources::species::{GetSpeciesMetadata, HasSpeciesForm, SpeciesForm};
use pkm_rs_types::form::{
    AEGISLASH_BLADE, CASTFORM_RAINY, CASTFORM_SNOWY, CASTFORM_SUNNY, CHERRIM_SUNSHINE,
    CRAMORANT_GORGING, CRAMORANT_GULPING, DARMANITAN_GALAR_BASE, DARMANITAN_GALAR_ZEN,
    DARMANITAN_ZEN, EISCUE_NOICE, GRENINJA_ASH, GRENINJA_BATTLE_BOND, GRENINJA_MEGA,
    GROUDON_PRIMAL, KELDEO_RESOLUTE, KORAIDON_GLIDE, KORAIDON_LIMITED, KORAIDON_SPRINT,
    KORAIDON_SWIM, KYOGRE_PRIMAL, MELOETTA_PIROUETTE, MIMIKYU_BUSTED, MIMIKYU_BUSTED_TOTEM,
    MIMIKYU_TOTEM, MIRAIDON_AQUATIC, MIRAIDON_DRIVE, MIRAIDON_GLIDE, MIRAIDON_LOW_POWER,
    MORPEKO_HANGRY, NECROZMA_DAWN_WINGS, NECROZMA_DUSK_MANE, NECROZMA_ULTRA, PALAFIN_HERO,
    RAYQUAZA_MEGA, TERAPAGOS_STELLAR, TERAPAGOS_TERASTAL, WISHIWASHI_SCHOOL, XERNEAS_ACTIVE,
    ZACIAN_CROWNED, ZAMAZENTA_CROWNED, ZYGARDE_10_POWER_CONSTRUCT, ZYGARDE_50_POWER_CONSTRUCT,
    ZYGARDE_COMPLETE, ZYGARDE_MEGA,
};
use pkm_rs_types::{JsResult, NationalDex, Origin, OriginGame, ShinyLeaves, ShinyLeavesUpdate};
use serde::{Deserialize, Serialize};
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

/// Every unlock condition refers to a valid species form:
///
/// ```
/// use openhome_core::pokedex::{all_species_unlock_conditions};
/// use pkm_rs_types::NationalDex;
/// use pkm_rs_resources::species::SpeciesForm;
///
/// for national_dex in NationalDex::all() {
///     for conditions in all_species_unlock_conditions(national_dex) {
///         SpeciesForm::assert_new(national_dex as u16, conditions.form_index());
///     }
/// }
/// ```
pub fn all_species_unlock_conditions(national_dex: NationalDex) -> Vec<FormUnlockConditions> {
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
        Dex::Mimikyu => vec![
            Form(MIMIKYU_BUSTED).unlocks_automatically(),
            Form(MIMIKYU_BUSTED_TOTEM).unlocks_with_other_form(MIMIKYU_TOTEM),
        ],
        Dex::Necrozma => vec![
            Form(NECROZMA_ULTRA)
                .unlocked_if(NECROZMA_DAWN_WINGS)
                .holds_item(Item::UltranecroziumZHeld),
            Form(NECROZMA_ULTRA)
                .unlocked_if(NECROZMA_DUSK_MANE)
                .holds_item(Item::UltranecroziumZHeld),
            Form(NECROZMA_ULTRA)
                .unlocked_if(NECROZMA_DAWN_WINGS)
                .holds_item(Item::UltranecroziumZKey),
            Form(NECROZMA_ULTRA)
                .unlocked_if(NECROZMA_DUSK_MANE)
                .holds_item(Item::UltranecroziumZKey),
            // Form(NECROZMA_ULTRA).unlocks_with_inventory_item(Item::UltranecroziumZHeld),
            // Form(NECROZMA_ULTRA).unlocks_with_inventory_item(Item::UltranecroziumZKey),
        ],

        Dex::Cramorant => vec![
            Form(CRAMORANT_GULPING).unlocks_automatically(),
            Form(CRAMORANT_GORGING).unlocks_automatically(),
        ],
        Dex::Eiscue => vec![Form(EISCUE_NOICE).unlocks_automatically()],
        Dex::Morpeko => vec![Form(MORPEKO_HANGRY).unlocks_automatically()],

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

    let unlocked_forms = all_species_unlock_conditions(source_mon.national_dex())
        .iter()
        .filter(|&cond| cond.is_unlocked_by(source_mon))
        .filter_map(|cond| {
            SpeciesForm::new_valid_ndex(source_mon.national_dex(), cond.form_index).ok()
        })
        .collect::<Vec<_>>();

    for unlocked_form in unlocked_forms {
        for update in &source_mon_updates {
            all_updates.push(update.copied_for(unlocked_form));
        }
    }

    all_updates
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

#[cfg_attr(
    feature = "desktop",
    derive(specta::Type, tsify::Tsify, Serialize, Deserialize)
)]
#[derive(Debug, Clone, Copy)]
pub struct FormUnlockConditions {
    form_index: u16,
    condition: UnlockCondition,
}

impl FormUnlockConditions {
    pub fn is_unlocked_by(&self, mon: &impl PokedexUpdatableMon) -> bool {
        self.condition.satisfied_by_mon(mon)
    }

    const fn empty() -> Self {
        Self {
            form_index: 0,
            condition: UnlockCondition::Automatic,
        }
    }

    pub fn form_index(&self) -> u16 {
        self.form_index
    }
}

#[cfg_attr(
    feature = "desktop",
    derive(specta::Type, tsify::Tsify, Serialize, Deserialize)
)]
#[derive(Debug, Clone, Copy)]
enum UnlockCondition {
    Automatic,
    HeldItem(HeldItemCondition),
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
            Self::Move(condition) => condition.is_satisfied_by(mon),
            Self::Automatic => true,
            Self::OtherForm(form_index) => mon.form_index() == *form_index,
            Self::Level(level) => mon.get_level() >= *level,
        }
    }
}

#[cfg_attr(
    feature = "desktop",
    derive(specta::Type, tsify::Tsify, Serialize, Deserialize)
)]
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

#[cfg_attr(
    feature = "desktop",
    derive(specta::Type, tsify::Tsify, Serialize, Deserialize)
)]
#[derive(Debug, Clone, Copy)]
struct MoveCondition(MoveIndex);

impl MoveCondition {
    fn is_satisfied_by(&self, mon: &impl PokedexUpdatableMon) -> bool {
        mon.get_moves()
            .into_iter()
            .any(|move_slot| move_slot.index().is_some_and(|index| index == self.0))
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

    // const fn unlocks_with_inventory_item(self, item: ItemIndex) -> FormUnlockConditions {
    //     FormUnlockConditions {
    //         form_index: self.0,
    //         condition: UnlockCondition::BagItem(item),
    //     }
    // }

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

const DRAGON_ASCENT: MoveIndex = MoveIndex::from_u16(620).expect("620 is a valid move");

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

#[cfg_attr(feature = "desktop", wasm_bindgen(js_name = allSpeciesUnlockConditions))]
pub fn all_species_unlock_conditions_wasm(
    national_dex: NationalDex,
) -> JsResult<Vec<Ts<FormUnlockConditions>>> {
    all_species_unlock_conditions(national_dex)
        .into_iter()
        .map(|update| update.try_into_ts())
        .collect()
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
    fn all_dex_condition_species_forms_valid() -> Result<()> {
        for national_dex in NationalDex::all() {
            for conditions in all_species_unlock_conditions(national_dex) {
                SpeciesForm::assert_new(national_dex as u16, conditions.form_index);
            }
        }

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
