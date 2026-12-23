use crate::result::Error;
pub use pb8::*;
use pkm_rs_resources::metadata_source::MetadataSource;
use pkm_rs_resources::ribbons::ModernRibbon;
use pkm_rs_resources::species::SpeciesForm;
use pkm_rs_resources::species::metadata_table::source_has_form_metadata;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;

mod bdsp_save;
mod bdsp_save_blocks;
mod pb8;

const MAX_BOX_COUNT: u8 = 40;
const BOX_ROWS: u8 = 5;
const BOX_COLS: u8 = 6;
pub const BOX_SLOTS: u8 = BOX_ROWS * BOX_COLS;
const BOX_NAME_LENGTH: usize = 34;
pub const MAX_RIBBON_BDSP: usize = ModernRibbon::TwinklingStar as usize;

type BoxIndex = pkm_rs_types::BoundedU8<{ MAX_BOX_COUNT - 1 }>;
type BoxSlot = pkm_rs_types::BoundedU8<{ BOX_SLOTS - 1 }>;

#[derive(Debug, Clone, Copy, Default)]
pub struct Pb8SpeciesAndForm(SpeciesForm);

impl Pb8SpeciesAndForm {
    pub fn try_new(species_and_form: SpeciesForm) -> Option<Self> {
        if source_has_form_metadata(
            MetadataSource::BrilliantDiamondShiningPearl,
            species_and_form.get_ndex() as u16,
            species_and_form.get_form_index(),
        ) {
            Some(Self(species_and_form))
        } else {
            None
        }
    }

    pub const fn into_inner(self) -> SpeciesForm {
        self.0
    }
}

impl serde::Serialize for Pb8SpeciesAndForm {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.0.serialize(serializer)
    }
}

#[cfg(feature = "randomize")]
impl Randomize for Pb8SpeciesAndForm {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        loop {
            if let Some(randomized) = Self::try_new(SpeciesForm::randomized(rng)) {
                return randomized;
            }
        }
    }
}

impl TryFrom<SpeciesForm> for Pb8SpeciesAndForm {
    type Error = Error;

    fn try_from(value: SpeciesForm) -> std::result::Result<Self, Self::Error> {
        Self::try_new(value).ok_or(Error::species_form(value))
    }
}

#[cfg(test)]
mod tests {
    use super::{BOX_SLOTS, BoxIndex, BoxSlot, MAX_BOX_COUNT};
    use crate::result::{Error, Result};

    #[test]
    fn all_boxes_valid() -> Result<()> {
        for index in 0..MAX_BOX_COUNT {
            BoxIndex::check_bound(index).or(Err(Error::BoxIndex(index)))?;
        }

        for slot in 0..BOX_SLOTS {
            BoxSlot::check_bound(slot).or(Err(Error::BoxSlot(slot)))?;
        }

        Ok(())
    }
}
