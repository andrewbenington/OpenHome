use super::conversion::species::pokemon_index::SpeciesEmeraldExpn;
use super::pk3expn::Pk3Expn;

use crate::ohpkm::extra_form::ExtraFormIndex;
use crate::result::{Error, Result};
#[cfg(feature = "wasm")]
use crate::strings::{Gen3Encoding, Gen3String};
use pkm_rs_resources::natures::NatureIndex;
use pkm_rs_resources::{items::types_extra::ItemEmeraldExpn, ribbons::Gen3RibbonSet};
use pkm_rs_types::{
    AbilityNumber, ContestStats, JsResult, MarkingsFourShapes, NationalDex, Stats16Le, TryIntoTs,
    TsResult,
};

#[cfg(feature = "wasm")]
use tsify::Ts;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg(feature = "wasm")]
#[wasm_bindgen(js_class = Pk3ExpnWasm)]
#[allow(clippy::missing_const_for_fn)]
impl Pk3Expn {
    #[wasm_bindgen(getter = nationalDex)]
    pub fn national_dex_wasm(&self) -> NationalDex {
        self.get_national_dex()
    }
    #[wasm_bindgen(setter = nationalDex)]
    pub fn set_national_dex_wasm(
        &mut self,
        ndex: NationalDex,
        form: u16,
        form_arg: u32,
        extra_form: Option<ExtraFormIndex>,
    ) -> Result<()> {
        self.pokemon_index = SpeciesEmeraldExpn::from_ndex_form(ndex, form, form_arg, extra_form)?;
        Ok(())
    }

    #[wasm_bindgen(getter = formIndex)]
    pub fn form_index_wasm(&self) -> u16 {
        self.species_and_form().get_form_index()
    }

    #[wasm_bindgen(getter = isNicknamed)]
    pub fn is_nicknamed_wasm(&self) -> bool {
        self.is_nicknamed()
    }

    #[wasm_bindgen(getter = isShiny)]
    pub fn is_shiny_wasm(&self) -> bool {
        self.is_shiny
    }

    #[wasm_bindgen(getter = heldItemIndex)]
    pub fn held_item_index_wasm(&self) -> u16 {
        match self.modern_held_item() {
            Some(item) => item.get(),
            None => 0,
        }
    }
    #[wasm_bindgen(setter = heldItemIndex)]
    pub fn set_held_item_index_wasm(&mut self, v: u16) {
        self.held_item_index = ItemEmeraldExpn::from_modern_index(v)
    }

    #[wasm_bindgen(getter = heldItemName)]
    pub fn held_item_name_wasm(&self) -> Option<String> {
        self.held_item_index.map(|item| item.get_metadata().name())
    }

    #[wasm_bindgen(getter = ivs)]
    pub fn ivs_wasm(&self) -> TsResult<Stats16Le> {
        Stats16Le::from(self.ivs).try_into_ts()
    }

    #[wasm_bindgen(getter = abilityNum)]
    pub fn ability_num_wasm(&self) -> AbilityNumber {
        self.ability_num
    }
    #[wasm_bindgen(setter = abilityNum)]
    pub fn set_ability_num_wasm(&mut self, v: AbilityNumber) {
        self.ability_num = v
    }

    #[wasm_bindgen(getter = evs)]
    pub fn evs_wasm(&self) -> TsResult<Stats16Le> {
        Stats16Le::from(self.evs).try_into_ts()
    }
    #[wasm_bindgen(setter = evs)]
    pub fn set_evs_wasm(&mut self, v: Ts<Stats16Le>) -> JsResult<()> {
        self.evs = v.to_rust()?.to_stats8_truncated();

        Ok(())
    }

    #[wasm_bindgen(getter = nature)]
    pub fn nature_wasm(&self) -> NatureIndex {
        self.nature()
    }

    #[wasm_bindgen(getter)]
    pub fn move_indices(&self) -> Vec<u16> {
        self.moves.indices()
    }
    #[wasm_bindgen(setter)]
    pub fn set_move_indices(&mut self, value: &[u16]) {
        self.moves.set_indices(value);
    }

    #[wasm_bindgen(getter)]
    pub fn move_pp(&self) -> Vec<u8> {
        self.moves.pp()
    }
    #[wasm_bindgen(setter)]
    pub fn set_move_pp(&mut self, value: &[u8]) {
        self.moves.set_pp(value);
    }

    #[wasm_bindgen(getter)]
    pub fn move_pp_ups(&self) -> Vec<u8> {
        self.moves.pp_ups()
    }
    #[wasm_bindgen(setter)]
    pub fn set_move_pp_ups(&mut self, value: &[u8]) {
        self.moves.set_pp_ups(value);
    }

    #[wasm_bindgen(getter)]
    pub fn ribbons(&self) -> Vec<String> {
        self.ribbons
            .get_ribbons()
            .iter()
            .map(|ribbon| ribbon.to_string())
            .collect()
    }
    #[wasm_bindgen(setter = ribbons)]
    pub fn set_ribbons_wasm(&mut self, v: Vec<String>) {
        self.ribbons = Gen3RibbonSet::from_names(v);
    }

    #[wasm_bindgen(getter = nickname)]
    pub fn nickname_wasm(&self) -> String {
        self.nickname.convert_to_string()
    }
    #[wasm_bindgen(setter = nickname)]
    pub fn set_nickname_wasm(&mut self, v: String) {
        self.nickname = Gen3String::from_stringlike(v, Gen3Encoding::from_language(self.language))
    }

    #[wasm_bindgen(getter = trainerName)]
    pub fn trainer_name_wasm(&self) -> String {
        self.trainer_name.convert_to_string()
    }
    #[wasm_bindgen(setter = trainerName)]
    pub fn set_trainer_name_wasm(&mut self, v: String) {
        self.trainer_name =
            Gen3String::from_stringlike(v, Gen3Encoding::from_language(self.language))
    }

    #[wasm_bindgen(getter = languageString)]
    pub fn language_string(&self) -> String {
        self.language.as_str().to_owned()
    }

    #[wasm_bindgen(getter = contest)]
    pub fn contest_stats_wasm(&self) -> TsResult<ContestStats> {
        self.contest.try_into_ts()
    }
    #[wasm_bindgen(setter = contest)]
    pub fn set_contest_stats_wasm(&mut self, v: Ts<ContestStats>) -> JsResult<()> {
        self.contest = v.to_rust()?;

        Ok(())
    }

    #[wasm_bindgen(getter = markings)]
    pub fn markings_wasm(&self) -> TsResult<MarkingsFourShapes> {
        self.markings.try_into_ts()
    }

    #[wasm_bindgen(js_name = toJson)]
    pub fn to_json(&self) -> Result<String> {
        Ok(serde_json::to_value(self)
            .map_err(|e| Error::Other(e.to_string()))?
            .to_string())
    }
}
