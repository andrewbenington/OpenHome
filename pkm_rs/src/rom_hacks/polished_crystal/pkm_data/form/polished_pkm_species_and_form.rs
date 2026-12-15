use crate::result::MoveErrorSource::NationalIndex;
use crate::rom_hacks::polished_crystal::pkm_data::form::global_to_polished_form_index_mapping::GLOBAL_TO_POLISHED_FORM_INDEX_MAPPING;
use crate::rom_hacks::polished_crystal::pkm_data::form::polished_pkm_form::PolishedPkmForm;
use crate::rom_hacks::polished_crystal::pkm_data::pkm::polished_pkm_species::PolishedPkmSpecies;
use crate::rom_hacks::polished_crystal::pkm_data::form::polished_species_to_form_mapping::get_form_data;
use crate::rom_hacks::polished_crystal::pkm_data::form::polished_to_global_form_index_mapping::POLISHED_TO_GLOBAL_FORM_INDEX_MAPPING;
use crate::rom_hacks::polished_crystal::pkm_data::form::polished_form_index::{
  NationalFormIndex, PolishedFormIndex,
};
use num::ToPrimitive;
use pkm_rs_resources::species::FormMetadata;
use pkm_rs_resources::species::SpeciesForm as NationalSpeciesForm;
use pkm_rs_resources::species::SpeciesMetadata;
use pkm_rs_resources::species::get_ndex_species_metadata;
use pkm_rs_types::NationalDex;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
use rand::RngExt;
use serde::Serialize;

#[derive(Debug, Clone, Copy, Default, Serialize, Eq, PartialEq)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub struct PolishedPkmSpeciesAndForm {
  pub species: PolishedPkmSpecies,
  pub form: PolishedPkmForm,
  pub form_index: PolishedFormIndex,
}

impl PolishedPkmSpeciesAndForm {
  pub fn convert_to_national_species_and_form(&self) -> NationalSpeciesForm {
    // Change the indexing scheme of this species to its national form.
    let national_species = NationalDex::from(self.species);
    let result = NationalSpeciesForm::new(
      u16::from(national_species),
      convert_to_national_form_index(&self.species, self.form_index).0,
    );
    result
      .unwrap()
  }

  pub(crate) fn get_species_metadata(&self) -> &SpeciesMetadata {
    get_ndex_species_metadata(NationalDex::from(self.species))
  }

  pub(crate) fn get_form_metadata(&self) -> &FormMetadata {
    let metadata = self.get_species_metadata();
    let national_form_index =
      convert_to_national_form_index(&self.species, self.get_polished_form_index());

    // Unique case if a genderless mon has a regional form:
    if (national_form_index.0 < 1) {
      return &metadata.forms[(national_form_index.0) as usize]
    }

    if (national_form_index.0 - 1 >= (metadata.forms.len() as u16)) {
      println!("{:?}", national_form_index);
    }

    &metadata.forms[(national_form_index.0 - 1u16) as usize]

  }
  pub fn new(polished_species: PolishedPkmSpecies, form_index: PolishedFormIndex) -> Self {
    Self {
      species: polished_species,
      form_index,
      form: get_form_data(&polished_species, form_index),
    }
  }

  fn get_polished_form_index(&self) -> PolishedFormIndex {
    self.form_index
  }

  pub(crate) fn to_nat_dex(&self) -> NationalDex {
    NationalDex::from(self.species)
  }

  // fn try_new(species_and_form: SpeciesForm) -> Option<Self> {
  //   let global_nat_dex = species_and_form.get_ndex();
  //   let global_form_index = species_and_form.get_form_index();
  //
  //   // Convert the global National Dex to a Polished Dex entry.
  //   let polished_dex_entry = POLISHED_TO_GLOBAL_DEX_BIMAPPING
  //     .get_by_right(&global_nat_dex)
  //     .unwrap();
  //
  //   // Next, determine if we have an entry for this Pokémon and this form.
  //   let entry_size = POLISHED_SPECIES_TO_FORM_MAPPING[polished_dex_entry].len();
  //
  //   if ((global_form_index) as usize <= entry_size - 1) {
  //     Some(Self(species_and_form))
  //   }else {
  //     None
  //   }
  // }

  // pub const fn into_inner(self) -> SpeciesForm {
  //   self.0
  // }
}


#[cfg(feature = "randomize")]
impl Randomize for PolishedPkmSpeciesAndForm {
  fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
    let polished_species = PolishedPkmSpecies::from(
      PolishedPkmSpecies::randomized_pokemon_index()
        .unwrap()
        .to_u16()
        .unwrap(),
    );
    println!("randomized polished Pokemon species: {}", polished_species);

    let form_count = polished_species.get_species_metadata().forms().len();
    let form_index = rng.random_range(0..form_count) as u8;
    println!("randomized form: {}", form_index);

    PolishedPkmSpeciesAndForm::new(polished_species, form_index.into())
  }
}

pub fn convert_to_polished_form_index(
  polished_dex: &PolishedPkmSpecies,
  national_form_index: NationalFormIndex,
) -> PolishedFormIndex {
  if (GLOBAL_TO_POLISHED_FORM_INDEX_MAPPING.contains_key(polished_dex) &&
    GLOBAL_TO_POLISHED_FORM_INDEX_MAPPING[polished_dex].contains_key(&(national_form_index.0))

  ) {
    PolishedFormIndex::from(
      GLOBAL_TO_POLISHED_FORM_INDEX_MAPPING[polished_dex][&(national_form_index.0)],
    )
  } else {
    PolishedFormIndex::from((national_form_index.0 + 1) as u8)
  }
}

pub fn convert_to_national_form_index(
  polished_dex: &PolishedPkmSpecies,
  polished_form_index: PolishedFormIndex,
) -> NationalFormIndex {
  if POLISHED_TO_GLOBAL_FORM_INDEX_MAPPING.contains_key(polished_dex)
    && POLISHED_TO_GLOBAL_FORM_INDEX_MAPPING[polished_dex]
    .contains_key(&(polished_form_index.0))
  {
    let form = POLISHED_TO_GLOBAL_FORM_INDEX_MAPPING[polished_dex][&(polished_form_index.0)];
    NationalFormIndex::from(form as u16)
  } else {
    // The national and polished indices of the form for this Pokémon are the same, so just
    // return the provided form index.
    NationalFormIndex::from((polished_form_index.0 - 1) as u16)
  }
}
