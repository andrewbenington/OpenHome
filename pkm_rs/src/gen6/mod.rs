mod pk6;

mod pk6_buffer;
use std::num::NonZeroU8;

use pk6_buffer::Pk6Buffer;

mod gen6_save;
pub use gen6_save::Gen6Save;
use pkm_rs_resources::metadata_source::MetadataSource;

use crate::ohpkm::extra_form::{ExtraFormIndex, oras_form_index_if_supported};
use crate::result::{Error, Result, StdResult};
pub use pk6::*;
use pkm_rs_resources;
use pkm_rs_resources::abilities::AbilityIndexBounded;
use pkm_rs_resources::ribbons::ModernRibbon;
use pkm_rs_resources::species::SpeciesForm;
use pkm_rs_resources::species::metadata_table::source_has_form_metadata;
use pkm_rs_types::NationalDex;
#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;

use serde::Serialize;

pub(crate) const BOX_SIZE: usize = 232;
pub(crate) const PARTY_SIZE: usize = 260;

pub const BOX_COUNT: u8 = 30;
pub const BOX_ROWS: u8 = 5;
pub const BOX_COLS: u8 = 6;
pub const BOX_SLOTS: u8 = BOX_ROWS * BOX_COLS;

const MAX_RIBBON_GEN6: usize = ModernRibbon::ToughnessMaster as usize;

const DELTA_STREAM: u16 = 191;
pub type Pk6AbilityIndex = AbilityIndexBounded<DELTA_STREAM>;

#[derive(Debug, Clone, Copy)]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub enum Pk6SpeciesForm {
    Standard(SpeciesForm),
    CosplayPikachu(NonZeroU8),
}

impl Pk6SpeciesForm {
    fn from_pk6(ndex_raw: u16, form_index: u16) -> Option<Self> {
        if !source_has_form_metadata(MetadataSource::OmegaRubyAlphaSapphire, ndex_raw, form_index) {
            return None;
        }

        let national_dex = NationalDex::new(ndex_raw).ok()?;

        if national_dex == NationalDex::Pikachu
            && let Some(nonzero_u8) = NonZeroU8::new(form_index as u8)
        {
            Some(Self::CosplayPikachu(nonzero_u8))
        } else {
            SpeciesForm::new(ndex_raw, form_index)
                .ok()
                .map(Self::Standard)
        }
    }

    fn try_new(
        national_dex: NationalDex,
        modern_form_index: u16,
        extra_form_index: Option<ExtraFormIndex>,
    ) -> Result<Self> {
        let gen6_form_index = if let Some(extra_form) = extra_form_index {
            oras_form_index_if_supported(extra_form).unwrap_or(0u16)
        } else {
            modern_form_index
        };

        if !source_has_form_metadata(
            MetadataSource::OmegaRubyAlphaSapphire,
            national_dex as u16,
            gen6_form_index,
        ) {
            return Err(Error::form_index(national_dex as u16, modern_form_index));
        }

        if let Some(extra_form_index) = extra_form_index
            && extra_form_index.is_cosplay_pikachu_form()
            && let Some(nonzero_index) = NonZeroU8::new(extra_form_index as u8)
        {
            Ok(Self::CosplayPikachu(nonzero_index))
        } else if let Ok(species_form) =
            SpeciesForm::new_valid_ndex(national_dex, modern_form_index)
        {
            Ok(Self::Standard(species_form))
        } else {
            Err(Error::form_index(national_dex as u16, modern_form_index))
        }
    }

    pub fn from_species_form_extra(
        species_form: SpeciesForm,
        extra_form_index: Option<ExtraFormIndex>,
    ) -> Result<Self> {
        let (national_dex, modern_form_index) = species_form.split();
        Self::try_new(national_dex, modern_form_index, extra_form_index)
    }

    pub fn to_modern_species_form(self) -> (SpeciesForm, Option<ExtraFormIndex>) {
        match self {
            Self::Standard(species_form) => (species_form, None),
            Self::CosplayPikachu(index) => (
                SpeciesForm::base_form(NationalDex::Pikachu),
                ExtraFormIndex::try_from(index.get() as u64).ok(),
            ),
        }
    }

    pub const fn get_ndex(&self) -> NationalDex {
        match self {
            Self::Standard(species_form) => species_form.get_ndex(),
            Self::CosplayPikachu(_) => NationalDex::Pikachu,
        }
    }

    pub const fn get_gen6_form_index(&self) -> u8 {
        match self {
            Pk6SpeciesForm::Standard(species_form) => species_form.get_form_index() as u8,
            Pk6SpeciesForm::CosplayPikachu(extra_form_index) => extra_form_index.get(),
        }
    }
}

impl Serialize for Pk6SpeciesForm {
    fn serialize<S>(&self, serializer: S) -> StdResult<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Pk6SpeciesForm::Standard(species_form) => species_form.serialize(serializer),
            Pk6SpeciesForm::CosplayPikachu(extra_form_index) => {
                extra_form_index.serialize(serializer)
            }
        }
    }
}

#[cfg(feature = "randomize")]
impl Randomize for Pk6SpeciesForm {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        loop {
            let species_form = SpeciesForm::randomized(rng);

            if let (NationalDex::Pikachu, form_index) = species_form.split()
                && let Some(nonzero_u8) = NonZeroU8::new(form_index as u8)
                && form_index <= ExtraFormIndex::PikachuCosplay as u16
            {
                return Self::CosplayPikachu(nonzero_u8);
            }

            if let Ok(randomized) = Self::from_species_form_extra(species_form, None) {
                return randomized;
            }
        }
    }
}

type BoxIndex = pkm_rs_types::BoundedU8<{ BOX_COUNT - 1 }>;
type BoxSlot = pkm_rs_types::BoundedU8<{ BOX_SLOTS - 1 }>;

#[cfg(test)]
mod tests {
    use pkm_rs_types::NationalDex;

    use super::*;
    use crate::result::{Error, Result};

    #[test]
    fn all_boxes_valid() -> Result<()> {
        for index in 0..BOX_COUNT {
            BoxIndex::check_bound(index).or(Err(Error::BoxIndex(index)))?;
        }

        for slot in 0..BOX_SLOTS {
            BoxSlot::check_bound(slot).or(Err(Error::BoxSlot(slot)))?;
        }

        Ok(())
    }

    #[test]
    fn vivillon_valid() -> Result<()> {
        Pk6SpeciesForm::try_new(NationalDex::Vivillon, 7, None).expect("vivillon is valid");
        Ok(())
    }
}
