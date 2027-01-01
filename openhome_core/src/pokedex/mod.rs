use crate::Result;
use crate::data_controller::{DataController, DataDir, JsonDataReader};

use std::collections::HashSet;
use std::str::FromStr;
use std::{collections::HashMap, ops::Deref, sync::Mutex};

use pkm_rs::PluginIdentifier;
use pkm_rs::ohpkm::OhpkmV2;
use pkm_rs_resources::species::SpeciesForm;
use pkm_rs_resources::variants::{acquirable_totem_base_form, is_acquirable_totem_form};
use pkm_rs_types::{OriginGame, ShinyLeaves};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::json;
use strum::Display;

mod pokedex_updates;
pub use pokedex_updates::{
    EntryUpdate, PokedexField, PokedexUpdatableMon, all_species_unlock_conditions,
    pokedex_updates_for_mon,
};
mod pokedex_flags;
pub use pokedex_flags::*;
mod storage_format;
#[cfg(feature = "desktop")]
pub mod updates_wasm;

const POKEDEX_FILENAME: &str = "pokedex.json";

#[derive(Default, Debug, Serialize)]
pub struct PokedexState(pub Mutex<Pokedex>);

impl PokedexState {
    pub fn load_from_storage(data_controller: &impl DataController) -> Result<Self> {
        let inner = Pokedex::load_from_storage(data_controller)?;
        Ok(Self(Mutex::new(inner)))
    }
}

impl Deref for PokedexState {
    type Target = Mutex<Pokedex>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

pub type DexNumber = u16;
pub type FormNumber = u16;

#[derive(
    Debug,
    Default,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    strum::EnumString,
    specta::Type,
    Display,
)]
pub enum PokedexLevel {
    #[default]
    Seen,
    Caught,
    #[strum(to_string = "Caught (Shiny)")]
    ShinyCaught,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize, specta::Type)]
pub struct FormEntry {
    pub level: PokedexLevel,
    // by preserving order, the first game registered for
    // a form can be reflected in the color of the origin mark
    pub games: Vec<OriginGame>,
    pub extra: HashSet<PluginIdentifier>,
    pub flags: HashSet<PokedexFlag>,
    pub shiny_leaves: ShinyLeaves,
}

impl FormEntry {
    fn updates_from(&self, other: &Self) -> Vec<PokedexField> {
        let mut updates = Vec::<PokedexField>::new();
        if other.level > self.level {
            updates.push(PokedexField::Level(other.level));
        }

        for game in other.games_set().difference(&self.games_set()) {
            updates.push(PokedexField::OfficialGame(*game));
        }

        for extra_game in other.extra.difference(&self.extra) {
            updates.push(PokedexField::ExtraGame(*extra_game));
        }

        for flag in other.flags.difference(&self.flags) {
            updates.push(PokedexField::Flag(*flag));
        }

        updates.extend(
            self.shiny_leaves
                .updates_from(&other.shiny_leaves)
                .into_iter()
                .map(PokedexField::ShinyLeaves),
        );

        updates
    }

    fn update_is_new(&self, event: PokedexField) -> bool {
        match event {
            PokedexField::Level(level) => level > self.level,
            PokedexField::OfficialGame(game) => !self.games_set().contains(&game),
            PokedexField::ExtraGame(id) => !self.extra.contains(&id),
            PokedexField::Flag(flag) => !self.flags.contains(&flag),
            PokedexField::ShinyLeaves(update) => self.shiny_leaves.update_is_new(update),
        }
    }

    pub fn update(&mut self, other: &Self) -> Vec<PokedexField> {
        let updates = self.updates_from(other);
        self.level = self.level.max(other.level);
        self.extra.extend(&other.extra);
        self.flags.extend(&other.flags);
        self.shiny_leaves.update_from(&other.shiny_leaves);

        self.games
            .extend(other.games_set().difference(&self.games_set()));

        updates
    }

    fn games_set(&self) -> HashSet<OriginGame> {
        self.games.iter().copied().collect()
    }

    pub fn from_ohpkm(ohpkm: &OhpkmV2, level: PokedexLevel) -> Self {
        Self {
            flags: PokedexFlag::get_all_from(ohpkm).collect(),
            shiny_leaves: ohpkm.shiny_leaves().unwrap_or_default(),
            ..Self::from_ohpkm_no_flags(ohpkm, level)
        }
    }

    pub fn from_ohpkm_no_flags(ohpkm: &OhpkmV2, level: PokedexLevel) -> Self {
        let (games, extra) = match ohpkm
            .plugin_origin()
            .and_then(|p_str| PluginIdentifier::from_str(&p_str).ok())
        {
            Some(extra_origin) => (Vec::new(), HashSet::from([extra_origin])),
            None => (vec![ohpkm.game_of_origin()], HashSet::new()),
        };

        Self {
            level,
            games,
            extra,
            flags: HashSet::new(),
            shiny_leaves: ShinyLeaves::new_empty(),
        }
    }

    pub fn from_level(level: PokedexLevel) -> Self {
        Self {
            level,
            ..Default::default()
        }
    }
}

type FormEntries = HashMap<FormNumber, FormEntry>;
#[derive(Default, Debug, Clone, Serialize, Deserialize, specta::Type)]
pub struct PokedexEntry {
    // for compatibility with v1.10.* and earlier
    #[serde(alias = "formes", with = "storage_format")]
    forms: FormEntries,
}

impl PokedexEntry {
    fn form_mut(&mut self, form_index: FormNumber) -> &mut FormEntry {
        self.forms.entry(form_index).or_default()
    }

    #[cfg(test)]
    fn form_dex_level(&self, form_index: FormNumber) -> Option<PokedexLevel> {
        self.forms.get(&form_index).map(|entry| entry.level)
    }
}

#[derive(Default, Debug, Serialize, Deserialize, Clone, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Pokedex {
    by_dex_number: HashMap<DexNumber, PokedexEntry>,
}

impl Pokedex {
    fn load_from_storage(data_reader: &impl JsonDataReader) -> Result<Self> {
        Ok(Self {
            by_dex_number: data_reader.read_file_json(DataDir::Storage, POKEDEX_FILENAME)?,
        })
    }

    pub fn write_to_storage(&self, data_controller: &impl DataController) -> Result<()> {
        data_controller.write_file_json(DataDir::Storage, POKEDEX_FILENAME, &self.by_dex_number)
    }

    pub fn update_from_entry(
        &mut self,
        national_dex: DexNumber,
        form_index: FormNumber,
        data: FormEntry,
    ) {
        let species_entry = self.by_dex_number.entry(national_dex).or_default();

        let updates = species_entry.form_mut(form_index).update(&data);
        for update in updates {
            if let Some(metadata) =
                pkm_rs_resources::species::metadata_lookup(national_dex, form_index)
            {
                let event = Some("pokedex_update");
                let ohpkm_id: Option<String> = None;
                let context = json! (
                {
                    "national_dex": national_dex,
                    "form_index": form_index,
                    "update": update
                })
                .to_string();

                tracing::info!(
                    event,
                    ohpkm_id,
                    context,
                    "Pokédex updated for {}: {update}",
                    metadata.form_name
                )
            }
        }

        // Totem forms have separate indexes, so the totem flag needs to be set for the form the
        // totem is based on.
        if let Ok(species_form) = SpeciesForm::new(national_dex, form_index)
            && is_acquirable_totem_form(species_form)
            && let Some(base_form) = acquirable_totem_base_form(species_form.get_ndex())
        {
            species_entry
                .form_mut(base_form.get_form_index())
                .flags
                .insert(PokedexFlag::Totem);
        }
    }

    fn apply_update(&mut self, update: EntryUpdate) -> bool {
        let (national_dex, form_index) = (update.get_national_dex(), update.get_form_index());
        let species_entry = self.by_dex_number.entry(national_dex as u16).or_default();

        let form_entry = species_entry.form_mut(form_index);
        if !form_entry.update_is_new(update.get_field()) {
            return false;
        }

        let Some(metadata) =
            pkm_rs_resources::species::metadata_lookup(national_dex as u16, form_index)
        else {
            return false;
        };

        let event = Some("pokedex_update");
        let ohpkm_id: Option<String> = None;
        let context = json! (
        {
            "national_dex": national_dex,
            "form_index": form_index,
            "update": update
        })
        .to_string();

        tracing::info!(
            event,
            ohpkm_id,
            context,
            "Pokédex updated for {}: {}",
            metadata.form_name,
            update.get_field()
        );

        true
    }

    fn apply_updates_get_new(&mut self, updates: &[EntryUpdate]) -> Vec<EntryUpdate> {
        let mut new_updates: Vec<EntryUpdate> = vec![];
        for &update in updates {
            let is_new = self.apply_update(update);
            if is_new {
                new_updates.push(update);
            }
        }

        new_updates
    }

    pub fn update_from_mon_data(
        &mut self,
        mon_data: &impl PokedexUpdatableMon,
    ) -> Vec<EntryUpdate> {
        self.apply_updates_get_new(&pokedex_updates_for_mon(mon_data))
    }

    #[cfg(test)]
    fn form_status(&self, national_dex: DexNumber, form_index: FormNumber) -> Option<PokedexLevel> {
        self.by_dex_number
            .get(&national_dex)?
            .form_dex_level(form_index)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, specta::Type)]
#[serde(rename_all = "camelCase")]
#[specta(rename = "PokedexUpdate")]
pub struct PokedexUpdateWasm {
    pub national_dex: DexNumber,
    pub form_index: FormNumber,
    pub data: FormEntry,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{Error, Result, data_controller::MockSingleJsonFile};

    #[test]
    fn serialize_deserialize() -> Result<()> {
        let mut pokedex = Pokedex::default();
        pokedex.update_from_entry(25, 0, FormEntry::from_level(PokedexLevel::Caught));
        pokedex.update_from_entry(26, 1, FormEntry::from_level(PokedexLevel::Seen));

        let serialized = serde_json::to_string(&pokedex)
            .map_err(|err| Error::other_with_source("serialize Pokedex", err))?;

        let deserialized: Pokedex = serde_json::from_str(&serialized)
            .map_err(|err| Error::other_with_source("deserialize Pokedex", err))?;

        let pikachu_base_form_status = deserialized
            .form_status(25, 0)
            .expect("pikachu base form is present in pokedex");
        assert_eq!(pikachu_base_form_status, PokedexLevel::Caught);

        let raichu_alolan_form_status = deserialized
            .form_status(26, 1)
            .expect("raichu alolan form is present in pokedex");
        assert_eq!(raichu_alolan_form_status, PokedexLevel::Seen);

        Ok(())
    }

    #[test]
    fn serializes_to_forms() -> Result<()> {
        let mut pokedex = Pokedex::default();
        pokedex.update_from_entry(25, 0, FormEntry::from_level(PokedexLevel::Caught));

        let serialized = serde_json::to_string(&pokedex)
            .map_err(|err| Error::other_with_source("serialize Pokédex", err))?;

        if !serialized.contains("forms") {
            if serialized.contains("formes") {
                Err(Error::other(
                    "expected pokédex to serialize forms field to 'forms', but instead found 'formes'",
                ))
            } else {
                Err(Error::other(
                    "expected pokédex to serialize forms field to 'forms', but 'forms' was not found in output",
                ))
            }
        } else {
            Ok(())
        }
    }

    #[test]
    fn entry_deserializes_from_forms() -> Result<()> {
        let pokedex_json = json!({"forms":{"0":"Seen"}});
        let pikachu_entry: PokedexEntry = serde_json::from_value(pokedex_json)
            .map_err(|e| Error::other_with_source("deserialize pokedex entry", e))?;

        let base_form_status = pikachu_entry
            .form_dex_level(0)
            .expect("base form present in pokedex");

        assert_eq!(base_form_status, PokedexLevel::Seen);

        Ok(())
    }

    #[test]
    fn entry_deserializes_from_formes() -> Result<()> {
        let pokedex_json = json!({"formes":{"0":"Seen"}});
        let pikachu_entry: PokedexEntry = serde_json::from_value(pokedex_json)
            .map_err(|e| Error::other_with_source("deserialize pokedex entry", e))?;

        let base_form_status = pikachu_entry
            .form_dex_level(0)
            .expect("base form present in pokedex");

        assert_eq!(base_form_status, PokedexLevel::Seen);

        Ok(())
    }

    #[test]
    fn dex_deserializes_from_forms_level_only() -> Result<()> {
        let pokedex_json = json!({"25": {"forms":{"0":"Seen"}}});
        let mock_reader = MockSingleJsonFile::from_value(pokedex_json);
        let pokedex: Pokedex = Pokedex::load_from_storage(&mock_reader)?;

        let pikachu_base_form_status = pokedex
            .form_status(25, 0)
            .expect("pikachu base form is present in pokedex");

        assert_eq!(pikachu_base_form_status, PokedexLevel::Seen);

        Ok(())
    }

    #[test]
    fn dex_deserializes_from_forms_full() -> Result<()> {
        let pokedex_json = json!({"25": {"forms":{"0":"Seen"}}});
        let mock_reader = MockSingleJsonFile::from_value(pokedex_json);
        let pokedex: Pokedex = Pokedex::load_from_storage(&mock_reader)?;

        let pikachu_base_form_status = pokedex
            .form_status(25, 0)
            .expect("pikachu base form is present in pokedex");

        assert_eq!(pikachu_base_form_status, PokedexLevel::Seen);

        Ok(())
    }

    #[test]
    fn dex_deserializes_from_formes() -> Result<()> {
        let pokedex_json = json!({"25": {"formes":{"0":"Seen"}}});
        let mock_reader = MockSingleJsonFile::from_value(pokedex_json);
        let pokedex: Pokedex = Pokedex::load_from_storage(&mock_reader)?;

        let pikachu_base_form_status = pokedex
            .form_status(25, 0)
            .expect("pikachu base form is present in pokedex");

        assert_eq!(pikachu_base_form_status, PokedexLevel::Seen);

        Ok(())
    }
}
