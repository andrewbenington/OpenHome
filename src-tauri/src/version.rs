use crate::deprecated;
use crate::util;
use openhome_core::data_controller::{DataController, DataDir, MONS_V2_DIR};
use openhome_core::lookup::GEN12_FILENAME;
use openhome_core::lookup::GEN345_FILENAME;
use openhome_core::lookup::LookupState;
use openhome_core::pkm_storage::{Bank, StoredBankData};
use openhome_core::{Error, Result};
use pkm_rs::ohpkm::OpenHomeId;
use pkm_rs::ohpkm::{OhpkmV2, v1::OhpkmV1};
use semver::Version;
use serde::Serialize;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs::DirEntry;
use std::{fs, path::PathBuf};
use strum::{self, EnumIter, IntoEnumIterator};
use tracing::{debug, error, info, warn};

const VERSION_FILE: &str = "version.txt";

pub fn get_version_last_used(data_controller: &impl DataController) -> Result<Option<String>> {
    match data_controller.read_file_text(DataDir::OpenHomeRoot, VERSION_FILE) {
        Ok(version) => Ok(Some(version.trim().to_owned())),
        Err(Error::FileMissing { .. }) => Ok(None),
        Err(e) => Err(e),
    }
}

#[cfg(debug_assertions)]
const SKIP_LAST_USED_UPDATE: bool = false;

pub fn update_version_last_used(
    data_controller: &impl DataController,
    current_version: &Version,
) -> Result<()> {
    #[cfg(debug_assertions)]
    if SKIP_LAST_USED_UPDATE {
        return Ok(());
    }

    let last_version_path = data_controller.absolute_path(DataDir::OpenHomeRoot, VERSION_FILE)?;

    // Create OpenHome directory if it doesn't exist
    if let Some(parent) = last_version_path.parent() {
        util::create_directory(parent)?;
    }

    util::write_file_contents(&last_version_path, current_version.to_string())
        .map_err(|err| Error::file_write(&last_version_path, err))?;

    util::create_directory(data_controller.get_config_folder()?)?;
    let cfg_path = data_controller.get_data_folder()?.join(VERSION_FILE);

    util::write_file_contents(&cfg_path, current_version.to_string())
        .map_err(|err| Error::file_write(&cfg_path, err))
}

pub fn handle_updates_get_features(
    data_controller: &impl DataController,
    current_version: &Version,
    ignore_version_error: bool,
) -> Result<Vec<UpdateFeatures>> {
    if !appdata_dir_exists(data_controller)? {
        return Ok(vec![]);
    }

    let last_used_version = get_version_last_used(data_controller)?;
    match last_used_version {
        Some(ref from_file) => info!("User last used OpenHome version {from_file}"),
        None => info!("User last used OpenHome version 1.4.13 or earlier"),
    }

    let last_version_or_1_4_13 = match last_used_version {
        Some(ref version) => version,
        None => "1.4.13",
    };

    let Ok(last_used_semver) = Version::parse(last_version_or_1_4_13) else {
        return Err(Error::other(&format!(
            "Invalid version number: {last_version_or_1_4_13}"
        )));
    };

    if current_version < &last_used_semver && !ignore_version_error {
        return Err(Error::outdated_version(
            last_used_semver,
            current_version.clone(),
        ));
    }

    let mut all_update_features: Vec<UpdateFeatures> = vec![];

    if current_version == &last_used_semver && !cfg!(debug_assertions) {
        info!("Version has not changed since last launch")
    } else {
        if &last_used_semver != current_version {
            info!(
                "This version ({current_version}) is newer than last used version ({last_used_semver})"
            );
        }
        let significant_updates = get_significant_updates(&last_used_semver, current_version);
        if significant_updates.is_empty() {
            debug!("No significant updates since last launch");
        } else {
            info!("Significant updates: {significant_updates:?}");
        }

        let mut prev_o: Option<UpdateFeatures> = None;

        for update in significant_updates {
            info!("Running migration for {update}...");
            update.do_migration(data_controller)?;
            info!("Migration complete");

            if last_used_version.is_none() {
                // don't display new features if user is new to OpenHome
                continue;
            }

            if let Some(update_features) = update.get_features() {
                if let Some(prev) = &mut prev_o {
                    if prev.version_matches(update.version()) {
                        prev.add_feature_messages(&update_features);
                    } else {
                        all_update_features.push(prev.clone());
                        prev_o = Some(UpdateFeatures::new(update.version(), update_features))
                    }
                } else {
                    prev_o = Some(UpdateFeatures::new(update.version(), update_features));
                }
            }
        }

        if let Some(prev) = prev_o {
            all_update_features.push(prev);
        }
    }

    Ok(all_update_features)
}

fn appdata_dir_exists(data_controller: &impl DataController) -> Result<bool> {
    data_controller
        .absolute_dir_path(DataDir::OpenHomeRoot)?
        .try_exists()
        .map_err(|error| Error::DataFolderAccess(Box::new(error)))
}

#[derive(EnumIter, Clone, Copy, strum::Display, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum SignificantUpdate {
    V1_5_0AlphaMultipleBanks,
    V1_8_0AlphaOhpkmV2,
    V1_8_0AlphaFeatureMessages,
    V1_8_1,
    V1_8_2,
    V1_9_0,
    V1_9_1,
    V1_9_2,
    V1_10_0,
    V1_10_1,
    V1_10_2,
    V1_10_3,
    V1_10_5,
    V1_11_0,
    V1_11_1,
    V1_11_2,
    V1_11_3,
    V1_11_4,
    V1_12_0,
    V1_12_1,
    V1_12_3,
    V1_12_4,
    V1_13_1,
    V1_13_2,
    V1_13_3,
    V1_14_1,
    V1_14_2,
    V1_15_0,
    V1_15_1,
    V1_15_2,
    V1_16_0,
    V1_17_0,
    V1_17_1,
    V1_18_0,
    V1_18_1,
    V1_19_0,
    V1_19_1,
    V1_19_2,
    V1_20_0,
}

impl SignificantUpdate {
    pub fn version(&self) -> Version {
        match self {
            Self::V1_5_0AlphaMultipleBanks => Version::parse("1.5.0-alpha-multiple-banks"),
            Self::V1_8_0AlphaOhpkmV2 => Version::parse("1.8.0-alpha-ohpkm-v2"),
            Self::V1_8_0AlphaFeatureMessages => Version::parse("1.8.0-x-alpha.1.feature-messages"),
            Self::V1_8_1 => Version::parse("1.8.1"),
            Self::V1_8_2 => Version::parse("1.8.2"),
            Self::V1_9_0 => Version::parse("1.9.0"),
            Self::V1_9_1 => Version::parse("1.9.1"),
            Self::V1_9_2 => Version::parse("1.9.2"),
            Self::V1_10_0 => Version::parse("1.10.0"),
            Self::V1_10_1 => Version::parse("1.10.1"),
            Self::V1_10_2 => Version::parse("1.10.2"),
            Self::V1_10_3 => Version::parse("1.10.3"),
            Self::V1_10_5 => Version::parse("1.10.5"),
            Self::V1_11_0 => Version::parse("1.11.0"),
            Self::V1_11_1 => Version::parse("1.11.1"),
            Self::V1_11_2 => Version::parse("1.11.2"),
            Self::V1_11_3 => Version::parse("1.11.3"),
            Self::V1_11_4 => Version::parse("1.11.4"),
            Self::V1_12_0 => Version::parse("1.12.0"),
            Self::V1_12_1 => Version::parse("1.12.1"),
            Self::V1_12_3 => Version::parse("1.12.3"),
            Self::V1_12_4 => Version::parse("1.12.4"),
            Self::V1_13_1 => Version::parse("1.13.1"),
            Self::V1_13_2 => Version::parse("1.13.2"),
            Self::V1_13_3 => Version::parse("1.13.3"),
            Self::V1_14_1 => Version::parse("1.14.1"),
            Self::V1_14_2 => Version::parse("1.14.2"),
            Self::V1_15_0 => Version::parse("1.15.0"),
            Self::V1_15_1 => Version::parse("1.15.1"),
            Self::V1_15_2 => Version::parse("1.15.2"),
            Self::V1_16_0 => Version::parse("1.16.0"),
            Self::V1_17_0 => Version::parse("1.17.0"),
            Self::V1_17_1 => Version::parse("1.17.1"),
            Self::V1_18_0 => Version::parse("1.18.0"),
            Self::V1_18_1 => Version::parse("1.18.1"),
            Self::V1_19_0 => Version::parse("1.19.0"),
            Self::V1_19_1 => Version::parse("1.19.1"),
            Self::V1_19_2 => Version::parse("1.19.2"),
            Self::V1_20_0 => Version::parse("1.20.0-test.4+rc-0"),
        }
        .expect("all versions are valid semver")
    }

    pub fn do_migration(&self, data_controller: &impl DataController) -> Result<()> {
        match self {
            Self::V1_5_0AlphaMultipleBanks => do_migration_1_5_0(data_controller),
            Self::V1_8_0AlphaOhpkmV2 => do_migration_1_8_0(data_controller),
            Self::V1_8_0AlphaFeatureMessages => Ok(()),
            Self::V1_8_1 => handle_old_mons_directories_for_ohpkm_v2(data_controller),
            Self::V1_14_1 => update_convert_strat_json_dot_keys(data_controller),
            Self::V1_17_0 => update_ohpkm_filenames_standard_format(data_controller),
            _ => Ok(()),
        }
    }

    pub fn get_features(&self) -> Option<Vec<&'static str>> {
        match self {
            Self::V1_8_0AlphaOhpkmV2 => Some(vec![
                "Tracked Pokémon may now have associated notes, using the 'Notes' tab in the Pokémon details popup",
                "Multiple past trainers' data are persisted, meaning friendship, etc can be independently tracked across many games for the same Pokémon",
            ]),
            Self::V1_8_0AlphaFeatureMessages => Some(vec![
                "Right clicking on some elements now offers actions in a context menu",
            ]),
            Self::V1_8_1 => Some(vec!["A bug present when launching v1.8.0 has been fixed"]),
            Self::V1_8_2 => Some(vec![
                "Pokémon can optionally display extra information on the top-right of box view icons. This can be changed using the \"Display\" tab on the right panel of the home screen",
                "A bug preventing new users from launching v1.8.0 or v1.8.1 has been fixed",
            ]),
            Self::V1_9_0 => Some(vec![
                "Save files and Pokémon from Pokémon Legends: Z-A are now supported",
                "Tools for finding and recovering tracked Pokémon have been added to the \"Tracked Pokémon\" tab",
            ]),
            Self::V1_9_1 => Some(vec![
                "Bugs related to form updates, the item bag, and Pokédex display have been fixed",
            ]),
            Self::V1_9_2 => Some(vec!["Fixed a regression causing some Pokémon to 'devolve'"]),
            Self::V1_10_0 => Some(vec![
                "Multi-select/drag is now supported in OpenHome boxes. Use the button in the Home boxes to the top right (next to the name edit button) to toggle multi-select",
                "Support for Pokémon Luminescent Platinum has been added",
                "Cosplay Pikachu and Pokémon with forms exclusive to ROM hacks can now be moved into OpenHome and to supported save files",
                "Using the Display tab in the Pokémon details modal, you can assign tags and background colors to your Pokémon",
                "Image resources have been replaced to reduce bundle size and loading times",
            ]),
            Self::V1_10_1 => Some(vec![
                "All newly tracked Pokémon will now keep a backup copy of their original data in its raw byte format. This should increase the chance of data recovery in case of future bugs or oversights. Backup data can be viewed via the toggle in the bottom left of that Pokémon details modal, but Pokémon tracked from before version 1.10.1 will not have backup data or this toggle.",
                "More columns have been added to the \"Tracked Pokémon\" tab, including stats, types, gender, shiny status, and moves",
            ]),
            Self::V1_10_2 => Some(vec![
                "Some PKM format conversion options have been added to the Settings page. These settings will be used whenever you move a Pokémon from OpenHome into a save file.",
                "A Pokémon's level-up moveset and compatible games are now viewable in the Pokédex.",
                "If a Pokémon is moved into a game where none of its known moves are present, it will instead be assigned the four most recent moves from its level-up learnset.",
                "A bug caused by moving a Pokémon into Legends Arceus when it has no compatible moves has been fixed.",
                "A bug causing certain Pokémon to keep their pre-evolution's species name has been fixed (English names only). This will be fixed for other languages soon.",
            ]),
            Self::V1_10_3 => Some(vec![
                "An issue with move filtering, which caused issues with some Pokémon transferred to Legends Arceus, has been fixed.",
            ]),
            Self::V1_10_5 => Some(vec![
                "A bug causing Bad Eggs to appear in empty box slots in Gen 4 has been fixed.",
                "Hisui Poké balls are now converted to regular Poké balls when moving into Radical Red or Unbound. These games do not support Hisui balls and glitched/crashed when trying to display them.",
            ]),
            Self::V1_11_0 => Some(vec![
                "The data folder location can now be changed under Settings.",
                "The UI tabs have been moved to the left side of the window for a cleaner look.",
                "Fixed bug removing Alpha status when transferring to Legends Z-A.",
                "Fixed bug causing bad eggs to appear in empty slots in Gen 7 save files.",
                "The nickname flag should be set correctly for all Pokémon regardless of language.",
                "Sword/Shield boxes 31-32 are now visible.",
            ]),
            Self::V1_11_1 => Some(vec![
                "Extra forms, such as Cosplay Pikachu and ROM hack exclusives, are now viewable in the Pokédex.",
                "PK3 code has been rewritten in Rust, and should now be lossless when converting to and from OHPKM. Previously, nickname and trainer name garbage bytes were not preserved, although this is not visible in-game.",
                "Control over PID changes when converting to PK3 is now available through the Settings. This includes the ability to automatically alter the PID to preserve nature, gender, etc. By default these fields are preserved. The PID is always reverted to the original when going back to OHPKM.",
                "Generation 3 Pokémon and save files in the Japanese language now use the correct character encoding.",
                "Fixed bug in level calculation for PK7.",
                "Fixed visual bug in boxes on Linux.",
            ]),
            Self::V1_11_2 => Some(vec![
                "The UI can now be zoomed via the View menu (or keyboard shortcuts).",
            ]),
            Self::V1_11_3 => Some(vec![
                "Various bugs relating to PID conversion have been fixed.",
                "Image plugins no longer break after changing the data directory.",
            ]),
            Self::V1_11_4 => Some(vec![
                "Fixed a bug causing changes in Alola games to not be tracked.",
            ]),
            Self::V1_12_0 => Some(vec![
                "Added support for Pokémon Compass.",
                "Added structured logging and a new tab to view logs.",
                "The Pokémon details modal has a tab for Pokémon-specific logs, including when fields are updated.",
            ]),
            Self::V1_12_1 => Some(vec![
                "Abilities for mega evolutions added in Pokémon Champions v1.10.0 have been added.",
                "Missing box icons and Home sprites have been fixed.",
                "Vivillon and Alcremie now have the correct box icons and Home sprites for their forms.",
            ]),
            Self::V1_12_3 => Some(vec![
                "An issue affecting platforms not yet compliant with the ES2025 Uint8Array API been fixed.",
                "Files now write correctly again.",
                "Window position + size should now persist between app launches.",
                "Natures are now generated correctly for gen 1 + 2 Pokémon.",
            ]),
            Self::V1_12_4 => Some(vec![
                "The \"is nicknamed\" flag is no longer reversed in gen 3.",
                "Croagunk and Toxicroak are no longer erroneously restricted from Scarlet/Violet.",
            ]),
            Self::V1_13_1 => Some(vec![
                "Level can now be displayed in the top-right indicator",
                "Top-right indicator is now color-coded based on its value and the max possible value",
                "Box cell size has been adjusted to make Pokémon icons more visible with indicators present.",
                "Fixed various species gender ratios. Affected Pokémon should have been fixed at startup.",
            ]),
            Self::V1_13_2 => Some(vec![
                "Ribbons can now be affixed/unaffixed by double-clicking on them in the Ribbons tab.",
                "Fixed a bug preventing the Partner Ribbon from being sent to Scarlet/Violet.",
                "Fixed a bug where Pokémon met at level 64 or higher would crash the app when being converted to a PK2.",
                "Window state preservation has been restored.",
            ]),
            Self::V1_13_3 => Some(vec![
                "Fixed a bug with moving Pokémon to Gen 7 (3DS) save files.",
            ]),
            Self::V1_14_1 => Some(vec![
                "Fixed a bug affecting users with convert strategy settings from a few versions back.",
                "Fixed the missing convert strategies page.",
            ]),
            Self::V1_14_2 => Some(vec![
                "Fixed a bug preventing Gen 7 3DS saves from opening.",
                "Gen 7 3DS saves now show the correct box names.",
            ]),
            Self::V1_15_0 => Some(vec![
                "Pokérus status is now displayed in the Pokémon details view, and can be viewed in the top-right indicator if selected.",
                "Hyper training is now displayed in the Pokémon stats view, and can be viewed in the top-right indicator if selected.",
                "Fixed bugs preventing some transfers to Radical Red.",
                "PK9 logic has been rewritten in Rust. Loading them should be faster.",
                "Added a tool for manually re-associating a Pokémon with tracking data. You can do this by right clicking a Pokémon in a box, and selecting 'Fix tracking data' or 'Merge/Recover tracking data'.",
                "Fixed a bug where tracking data was not properly re-associated with Pokémon in gen 3-5 save files. Pokémon affected by this can be fixed using the previously mentioned tool.",
            ]),
            Self::V1_15_1 => Some(vec![
                "A bug preventing Pokémon data from being re-associated has been fixed. If your Pokémon have been affected by this bug, you can fix them by right clicking on each, choosing 'Merge/Recover Tracking Data', finding and selecting the lost data in the dialog that appears, and confirming the recovery. Please take care to check whether the data you are looking for is the correct data!",
            ]),
            Self::V1_15_2 => Some(vec![
                "A bug preventing saving an open Scarlet/Violet save has been fixed",
                "Binaries more compatible with Arch-based Linux distributions are now now build built with each release.",
            ]),
            Self::V1_16_0 => Some(vec![
                "Support for Japanese Gen 1 and Gen 2 games has been added.",
                "Via the new Moves tab in the Pokémon details modal, moves can now be changed to any moves the Pokémon remembers. This includes TR/TM/Tutor moves from some recent games.",
                "Plus Moves and Legends Arceus mastered moves now have a visual indicator, and should be set correctly based on the Pokémon's level",
                "Legends Z-A Plus Moves and TMs are now tracked properly.",
            ]),
            Self::V1_17_0 => Some(vec![
                "GameBoy games (except INT Blue/JPN Green) now all show logos instead of box art on the saves screen.",
                "The top-right indicator can now display a count of different types of in-game move flags (SwSh TRs, LA Tutor Moves, and S/V + LZA TMs.",
                "Users can now switch data directories without needing to move the data inside. This can be done via the settings page. Note that Pokémon tracking data will only be retrieved from the currently used directory.",
                "A significant performance issues affecting users with many tracked Pokémon has been fixed. More performance fixes are being worked on.",
                "Some conversion/legality issues when sending Pokémon to Legends Arceus have been fixed.",
                "Various other bugs have been fixed.",
            ]),
            Self::V1_17_1 => Some(vec![
                "A bug preventing new users from launching the app has been fixed.",
                "A bug where Arceus' Legend form caused a crash has been fixed.",
                "A affecting Dark- and Steel- type Pokémon in the Gen 2 format has bene fixed.",
            ]),
            Self::V1_18_0 => Some(vec![
                "OHPKM storage has been made asynchronous and dynamically loaded. This should make the app perform better for users with thousands of tracked mons.",
                "Shiny box icons have been added for the newest additions to Pokémon Champions.",
                "Gender differences are now shown in the box icons (when gendered icons exist).",
                "Gender differences can be viewed in the Pokédex via a new toggle.",
                "Box icons can now show Home sprites instead of Home box icons via Settings > General.",
                "Various missing box icons and Home sprites have been fixed.",
                "A bug causing markings to display incorrectly has been fixed.",
                "A bug with gen 4 met levels has been fixed.",
                "Bugs with Gen 1/2 stat and level calculation have been fixed.",
                "A bug causing some Pokémon to be missing their ability in Gen 3 been fixed.",
                "A bug preventing moves from syncing immediately has been fixed.",
                "A bug causing Pokémon to revert from an extra form has been fixed.",
            ]),
            Self::V1_18_1 => Some(vec![
                "The Pokédex now tracks whether certain Pokémon variants have been tracked: Gigantamax Factor, Alpha Pokémon, Totem Pokémon, Titan Pokémon, and Pokémon formerly owned by N. Icons for these variants will show up under the Pokédex image for appropriate forms.",
                "The Pokédex now tracks the games in which each form has been caught. Currently this is displayed as Origin Marks colored in for caught mons, and will be used in the future for game-specific Pokédexes.",
                "Support has been added for the Nintendo Switch versions of FireRed and LeafGreen.",
                "Issues with DLC plus moves have been fixed for Legends: Z-A Pokémon.",
                "Issues with Radical Red/Unbound mons not showing up or having incorrect genders has been fixed.",
                "Some awkwardly worded met locations have been fixed.",
                "Error indicators will now show when a Pokémon is considered malformed in a PC box for the following save files: Gen 3 (GBA), Radical Red, and Unbound.",
                "A bug in preserving shininess when going to Gameboy formats has been fixed.",
                "A bug causing bugged empty slots in Gen 5 games has been fixed.",
            ]),
            Self::V1_19_0 => Some(vec![
                "You can now access the Bag in Scarlet and Violet, Sword and Shield, and Compass, and move items between those games' Bags and OpenHome's Item Bag. More games will support this feature in the future.",
                "A button has been added to view extra data about a save file. (This could already be done by right-clicking, but a button is more obvious.)",
                "You can now view (but not withdraw) the ride Koraidon/Miraidon in Scarlet and Violet.",
                "You can now drag-and-drop Pokémon dumped from Pokémon HOME in .ph4 format. All data for that Pokémon is saved, including its per-game movesets.",
                "Pokémon caught in the Gen 4 games now describe how they were encountered in the Met tab (e.g. \"Resurrected\" for fossil Pokémon) when viewed in the OpenHome format.",
                "Pokémon caught in the Game Boy games now show special text in the Met tab for supported formats.",
                "Certain Pokémon met in the GameCube games (starters and Duking's trades) now have special text in the Met tab when viewed in OpenHome format.",
                "Save reading code for Scarlet and Violet and Compass have been fully migrated to Rust, improving performance.",
                "Fixed moves not visually updating after being changed.",
                "Fixed Hisuian Pokémon being incompatible with Legends: Arceus.",
                "Fixed some Pokémon being incorrectly considered compatible with Legends: Arceus.",
                "Hisuian Pokémon now have the Alpha indicator in the Pokédex. This was just a visual issue; if you obtained that Pokémon's Alpha variant in a previous version, it should now show as registered.",
                "Fixed Arceus's forms not being tagged as Mythical, and showing the Alpha indicator in the Pokédex.",
                "Fixed Mega Evolutions not being registered in the Pokédex when a Pokémon holding a Mega Stone is detected.",
                "Fixed the Japanese character \"ー\" not being encoded correctly.",
                "Pokémon from the Game Boy games that don't have a met location now show what region they're from in the Met tab.",
                "Pokémon that were migrated to other games using Pal Park or Poké Transfer now have a \"default\" met location set.",
                "Fixed Pokémon met in Legends: Z-A displaying as being met \"in the Lumiose region\".",
                "Further improvements to overall system stability and other minor adjustments have been made to enhance the user experience.",
            ]),
            Self::V1_19_1 => Some(vec![
                "A performance issue caused by the Pokédex in v1.19.0 has been fixed.",
                "The OHPKM count display has been temporarily removed until an issue with it is fixed.",
            ]),
            Self::V1_19_2 => Some(vec![
                "The 'Met Data' tab has been merged with the 'Summary' tab, and the 'Summary' tab has been made more visually pleasing.",
                "When transferring items, clicking the total count will set the transfer count to that number. This makes it easier to transfer all instances of an item.",
                "A bug that allowed moving more items than are present in the source save has been fixed.",
                "A bug preventing toggle buttons from turning red has been fixed.",
                "The Pokédex now registers mega evolutions if the corresponding mega stone is held by a Pokémon in the Home boxes.",
                "Certain origin icons in the Pokédex no longer show for forms that are unobtainable with those origins.",
                "Fixed a bug preventing 'Reveal in File Explorer' from working on Linux and Windows.",
                "Nicknames and OT names are now truncated correctly for games with shorter character limits",
                "Fixed a bug causing Gen 1/2 Pokémon from having identical generated personality values, which caused them to be incorrectly treated as clones.",
                "Fixed an itermittent bug that would occur when saving after modifying a Gen 7 save file.",
                "Optimizations have been made to prevent excess rerendering + lag.",
            ]),
            Self::V1_20_0 => Some(vec![
                "You can now access the Bag in Sun, Moon, Ultra Sun, Ultra Moon, and Legends: Z-A, and move items between those games and the OpenHome Item Bag.",
                "Added box sprites and data for Pokémon newly introduced in Pokémon Champions with Regulation M-D.",
                "You can now select multiple Pokémon at once by holding shift. Hold down shift and click a boxed Pokémon to enter multi-select mode and select that mon. Like many file explorers, you can then hold down shift and click elsewhere in the same box and all mons in between will also be selected.",
                "The macOS version now has a liquid glass icon.",
                "Fixed a bug in Japanese Gen 1 save file parsing that caused an out-of-bounds error message.",
                "Fixed an issue where navigating between Pokémon with the arrow keys caused the PKM dropdown to change values",
                "Fixed the zoom hotkeys not working on Windows",
                "Fixed GBA saves being read incorrectly the first time a new game is saved if there had already been a previous save.",
                "Fixed Pokémon with an invalid Ball not being put in a Poke Ball when moved to a GBA game.",
                "Fixed Pokémon and Trainer names from the Japanese Game Boy games being saved incorrectly.",
                "Fixed a bug preventing the shiny forms of Pokémon in boxes from being registered to the Pokédex",
                "Fixed a bug preventing markings from visually updating after being toggled",
                "Fixed the Last Save column not rendering correctly.",
                "Mega Rayquaza now unlocks in the Pokédex when a Rayquaza is registered knowing Dragon Ascent.",
                "The Gen 1 (Intl/Jp), Gen 6, and Legends Z-A PKM/Save code has been ported to Rust.",
            ]),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct UpdateFeatures {
    version: String,
    feature_messages: Vec<&'static str>,
}

impl UpdateFeatures {
    pub fn new(version: Version, feature_messages: Vec<&'static str>) -> Self {
        Self {
            version: version.to_string(),
            feature_messages,
        }
    }

    pub fn add_feature_messages(&mut self, feature_messages: &[&'static str]) {
        self.feature_messages.extend_from_slice(feature_messages);
    }

    pub fn version_matches(&self, other: Version) -> bool {
        self.version == other.to_string()
    }
}

pub fn get_significant_updates(
    last_launch_version: &Version,
    current_version: &Version,
) -> Vec<SignificantUpdate> {
    SignificantUpdate::iter()
        .filter(|m| &m.version() > last_launch_version && &m.version() <= current_version)
        .collect()
}

pub fn do_migration_1_5_0(data_controller: &impl DataController) -> Result<()> {
    let Some(old_boxes_r) = data_controller
        .read_file_json_if_exists::<_, Vec<deprecated::BoxPreV1_5_0>>(
            DataDir::Storage,
            deprecated::BOXDATA_FILE,
        )
    else {
        // Skip migration logic if no box data file exists
        return Ok(());
    };

    let mut old_boxes = old_boxes_r?;

    old_boxes.sort_by_key(|b| b.index);

    let mut new_bank = Bank::default();

    for old_box in old_boxes {
        new_bank.add_box(old_box.upgrade());
    }

    data_controller.write_file_json(
        DataDir::Storage,
        "banks.json",
        StoredBankData::from_banks(vec![new_bank]),
    )
}

pub fn do_migration_1_8_0(data_controller: &impl DataController) -> Result<()> {
    let mon_bytes = deprecated::get_all_ohpkm_v1_bytes(data_controller)?;
    for (path, bytes) in mon_bytes {
        let ohpkm_v1 = OhpkmV1::from_bytes(&bytes).map_err(|e| {
            Error::other(&format!(
                "Failed to parse OHPKM file during migration: {path}: {e}"
            ))
        })?;

        let v2_dir = data_controller.absolute_path(DataDir::Storage, MONS_V2_DIR)?;
        fs::create_dir_all(&v2_dir).map_err(|e| Error::file_write(&v2_dir, e))?;

        let ohpkm_v2 = OhpkmV2::from_v1(ohpkm_v1);
        let bytes_v2 = ohpkm_v2.to_bytes();

        if let Some(filename) = PathBuf::from(&path).file_name() {
            let v2_path = data_controller
                .absolute_path(DataDir::Storage, MONS_V2_DIR)?
                .join(filename);
            util::write_file_contents(v2_path, bytes_v2)?;
        }
    }

    Ok(())
}

const MONS_DIR_OLD: &str = "mons";
const MONS_V1_DIR: &str = "mons_v1";

pub fn handle_old_mons_directories_for_ohpkm_v2(
    data_controller: &impl DataController,
) -> Result<()> {
    let old_mons_dir = data_controller.absolute_path(DataDir::Storage, MONS_DIR_OLD)?;

    if !fs::exists(&old_mons_dir).map_err(|e| Error::file_access(&old_mons_dir, e))? {
        return Ok(());
    }

    let v1_dir = data_controller.absolute_path(DataDir::Storage, MONS_V1_DIR)?;

    if fs::exists(&v1_dir).map_err(|e| Error::file_access(&v1_dir, e))? {
        fs::remove_dir_all(&v1_dir).map_err(|e| Error::file_access(&v1_dir, e))?;
    }

    fs::rename(&old_mons_dir, &v1_dir).map_err(|e| Error::file_access(&v1_dir, e))
}

pub fn update_convert_strat_json_dot_keys(data_controller: &impl DataController) -> Result<()> {
    use openhome_core::convert_strategies::{DATA_DIR, JSON_FILENAME};
    let convert_strats_json =
        match data_controller.read_file_text_if_exists(DATA_DIR, JSON_FILENAME) {
            Some(read_result) => read_result?,
            None => {
                return Ok(());
            }
        };

    let fixed_json = convert_strats_json.replace(".", "__");

    data_controller.write_file_text(DATA_DIR, JSON_FILENAME, &fixed_json)
}

fn update_ohpkm_filenames_standard_format(data_controller: &impl DataController) -> Result<()> {
    if !data_controller.file_or_dir_exists(DataDir::Storage, MONS_V2_DIR)? {
        return Ok(());
    }

    let gen12_lookup_old: HashMap<String, String> = data_controller
        .read_file_json_if_exists(DataDir::Storage, GEN12_FILENAME)
        .transpose()?
        .unwrap_or_default();

    let gen345_lookup_old: HashMap<String, String> = data_controller
        .read_file_json_if_exists(DataDir::Storage, GEN345_FILENAME)
        .transpose()?
        .unwrap_or_default();

    let gen12_id_by_old_openhome_id: HashMap<String, String> = gen12_lookup_old
        .into_iter()
        .map(|(key, value)| (value, key))
        .collect();

    let gen345_id_by_old_openhome_id: HashMap<String, String> = gen345_lookup_old
        .into_iter()
        .map(|(key, value)| (value, key))
        .collect();

    let mut new_gen12_lookup: HashMap<String, OpenHomeId> = HashMap::new();
    let mut new_gen345_lookup: HashMap<String, OpenHomeId> = HashMap::new();

    for dir_entry in data_controller.list_directory(DataDir::Storage, MONS_V2_DIR)? {
        let path = dir_entry.path();
        if path.extension().is_none_or(|ext| !ext.eq("ohpkm")) {
            warn!(
                "skipping file {}: no .ohpkm extension",
                path.as_os_str().to_string_lossy()
            );
            continue;
        }

        let mon = OhpkmV2::from_bytes(&util::read_file_bytes(&path)?)
            .map_err(|e| Error::file_malformed(&path, e))?;

        if let Some(existing_openhome_id) = PathBuf::from(dir_entry.file_name())
            .file_stem()
            .and_then(OsStr::to_str)
        {
            if let Some(gen12_id) = gen12_id_by_old_openhome_id.get(existing_openhome_id) {
                new_gen12_lookup.insert(gen12_id.clone(), mon.openhome_id());
            }
            if let Some(gen345_id) = gen345_id_by_old_openhome_id.get(existing_openhome_id) {
                new_gen345_lookup.insert(gen345_id.clone(), mon.openhome_id());
            }
        }

        if let Err(err) = standardize_ohpkm_filename(&dir_entry) {
            error!(
                "error renaming {}: {}",
                dir_entry
                    .file_name()
                    .into_string()
                    .unwrap_or("(cannot decode filename)".to_owned()),
                err
            )
        }
    }

    LookupState::from_lookups(new_gen12_lookup, new_gen345_lookup)
        .write_to_files(data_controller)?;

    Ok(())
}

fn standardize_ohpkm_filename(dir_entry: &DirEntry) -> Result<()> {
    let path = dir_entry.path();
    let mon = OhpkmV2::from_bytes(&util::read_file_bytes(&path)?)
        .map_err(|e| Error::file_malformed(&path, e))?;

    let openhome_id_str = mon.openhome_id().to_string();
    let filename = PathBuf::from(dir_entry.file_name());

    if let Some(stem) = filename.file_stem()
        && let Some(stem) = stem.to_str()
        && stem == openhome_id_str
    {
        return Ok(());
    }

    fs::rename(
        &path,
        path.with_file_name(format!("{openhome_id_str}.ohpkm")),
    )
    .map_err(|e| Error::file_access(&path, e))
}

#[cfg(test)]
mod tests {
    use pkm_rs::convert_strategy::NicknameCapitalization;
    use std::assert_matches;
    use std::path::PathBuf;
    use uuid::Uuid;

    use crate::Result;
    use crate::data_controller::tests::TestDataController;
    use openhome_core::convert_strategies::{self, ConvertStrategies};
    use openhome_core::data_controller::DataController;

    const WITH_DOTS: &str = r#"{
        "strategies_by_id":{
            "00000000-0000-0000-0000-000000000000":{
                "name":"Updated",
                "strategy":{
                    "nickname.capitalization":"Modern",
                    "metData.originAndLocation":"MaximizeLegality",
                    "ivs.maxIfHyperTrained":true,
                    "personalityValue.preserveShiny":false,
                    "personalityValue.preserveGender":true,
                    "personalityValue.preserveNature":"KeepMintNature",
                    "personalityValue.preserveUnownForm":true
                }
            }
        },
        "default_strategy_id":"00000000-0000-0000-0000-000000000000"
    }"#;

    #[test]
    fn version_1_14_0_migration() -> Result<()> {
        let file_path = PathBuf::from(
            convert_strategies::DATA_DIR
                .get_relative_path()
                .unwrap_or_default(),
        )
        .join(convert_strategies::JSON_FILENAME);

        // ensure a default file is created and loaded successfully
        let without_file = TestDataController::default();
        super::update_convert_strat_json_dot_keys(&without_file)?;
        ConvertStrategies::load(&without_file)?;

        // a file from an older version of OpenHome with dots in the
        // keys should be fixed and loaded successfully
        let with_dot_format_file =
            TestDataController::single_file(&file_path, WITH_DOTS.as_bytes());
        with_dot_format_file.write_file_text(
            convert_strategies::DATA_DIR,
            convert_strategies::JSON_FILENAME,
            WITH_DOTS,
        )?;
        super::update_convert_strat_json_dot_keys(&with_dot_format_file)?;
        let strategies = ConvertStrategies::load(&with_dot_format_file)?;
        let default = strategies
            .get(&Uuid::nil())
            .expect("Default strategy is missing after converting old conv. strategy format");

        assert_matches!(
            default.inner().nickname_capitalization,
            NicknameCapitalization::Modern
        );
        assert!(!default.inner().preserve_pid_shiny);

        Ok(())
    }
}
