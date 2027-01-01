use crate::extra_form::{ExtraFormIndex, SpeciesFormExtra};
use crate::gen8::pk8_pb8_buffer::Pk8Pb8Buffer;
use crate::result::StdResult;
use crate::saves::IncompatibleMonError;
#[cfg(feature = "randomize")]
use rand::RngExt;
#[cfg(feature = "randomize")]
use rand::seq::IteratorRandom;
#[cfg(feature = "randomize")]
use strum::IntoEnumIterator;

use bimap::BiHashMap;
use pkm_rs_resources::metadata_source::MetadataSource;
use pkm_rs_resources::species::metadata_table::source_has_form_metadata;
use pkm_rs_resources::species::{BaseForm, SpeciesForm};
use pkm_rs_types::{NationalDex, form::PIKACHU_STARTER};
use std::ops::Deref;
use std::sync::LazyLock;

/* Luminescent Platinum adds extra forms that don't exist in the
 * official games. These forms are defined using unique form indices.
 *
 * This map only contains forms that don't line up with official form indices.
 */

type LumiPlatNdexAndForm = (u16, u16); // lumi ndex, lumi form

use ExtraFormIndex as Extra;

pub static LUMI_EXTRA_FORM_MAP: LazyLock<BiHashMap<LumiPlatNdexAndForm, LumiSpeciesForm>> =
    LazyLock::new(|| {
        BiHashMap::from_iter([
            ((3, 2), LumiSpeciesForm::assert_extra(Extra::VenusaurGiga)),
            ((3, 3), LumiSpeciesForm::assert_extra(Extra::VenusaurClone)),
            ((6, 3), LumiSpeciesForm::assert_extra(Extra::CharizardGiga)),
            ((6, 4), LumiSpeciesForm::assert_extra(Extra::CharizardClone)),
            ((9, 2), LumiSpeciesForm::assert_extra(Extra::BlastoiseGiga)),
            ((9, 3), LumiSpeciesForm::assert_extra(Extra::BlastoiseClone)),
            ((25, 15), LumiSpeciesForm::pikachu_starter()), // Starter Pikachu has a different form index in Lumi Platinum
            ((25, 16), LumiSpeciesForm::assert_extra(Extra::PikachuGiga)),
            ((25, 17), LumiSpeciesForm::assert_extra(Extra::PikachuClone)),
            ((94, 2), LumiSpeciesForm::assert_extra(Extra::GengarGiga)),
            (
                (94, 3),
                LumiSpeciesForm::assert_extra(Extra::GengarStitched),
            ),
            ((95, 1), LumiSpeciesForm::assert_extra(Extra::OnixCrystal)),
            ((133, 2), LumiSpeciesForm::assert_extra(Extra::EeveeGiga)),
            ((133, 3), LumiSpeciesForm::assert_extra(Extra::EeveeBandana)),
            (
                (150, 3),
                LumiSpeciesForm::assert_extra(Extra::MewtwoArmorMk2),
            ),
            (
                (150, 4),
                LumiSpeciesForm::assert_extra(Extra::MewtwoArmorMk1),
            ),
        ])
    });

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, Hash)]
pub struct LumiSpeciesForm(SpeciesFormExtra);

impl LumiSpeciesForm {
    pub fn new(
        species_form: SpeciesForm,
        extra: Option<ExtraFormIndex>,
    ) -> StdResult<Self, IncompatibleMonError> {
        if let Some(extra_form_index) = extra {
            if extra_form_index.in_luminescent() {
                Ok(Self(SpeciesFormExtra::Extra(extra_form_index)))
            } else {
                Err(IncompatibleMonError::Extra(extra_form_index))
            }
        } else {
            Self::from_official(species_form)
        }
    }

    pub fn from_buf<S: AsRef<[u8]>>(
        buf: &Pk8Pb8Buffer<S>,
    ) -> StdResult<Self, IncompatibleMonError> {
        let (national_dex, form_index) = (buf.species_ndex(), buf.form_index());
        if let Some(&lumi_species_form) =
            LUMI_EXTRA_FORM_MAP.get_by_left(&(national_dex, form_index))
        {
            Ok(lumi_species_form)
        } else {
            Self::from_official(SpeciesForm::new(national_dex, form_index).map_err(|_| {
                IncompatibleMonError::Official {
                    national_dex,
                    form_index,
                }
            })?)
        }
    }

    fn assert_extra(extra: ExtraFormIndex) -> Self {
        if !extra.in_luminescent() {
            panic!(
                "extra form incompatible with luminescent: {}",
                extra.display_name()
            )
        }
        Self(SpeciesFormExtra::Extra(extra))
    }

    const fn pikachu_starter() -> Self {
        Self(SpeciesFormExtra::Official(SpeciesForm::assert_new(
            NationalDex::Pikachu as u16,
            PIKACHU_STARTER,
        )))
    }

    fn from_official(species_form: SpeciesForm) -> StdResult<Self, IncompatibleMonError> {
        let (national_dex, form_index) = species_form.split_raw();
        if source_has_form_metadata(
            MetadataSource::LuminescentPlatinum,
            national_dex,
            form_index,
        ) {
            Ok(Self(SpeciesFormExtra::Official(species_form)))
        } else {
            Err(IncompatibleMonError::Official {
                national_dex,
                form_index,
            })
        }
    }

    pub fn drop_extra(&self) -> SpeciesForm {
        match self.0 {
            SpeciesFormExtra::Official(species_form) => species_form,
            SpeciesFormExtra::Extra(extra_form_index) => {
                extra_form_index.national_dex().base_form()
            }
        }
    }

    pub const fn national_dex(&self) -> NationalDex {
        match self.0 {
            SpeciesFormExtra::Official(species_form) => species_form.get_ndex(),
            SpeciesFormExtra::Extra(extra_form_index) => extra_form_index.national_dex(),
        }
    }

    pub const fn official_form_index(&self) -> u16 {
        match self.0 {
            SpeciesFormExtra::Official(species_form) => species_form.get_form_index(),
            SpeciesFormExtra::Extra(..) => 0,
        }
    }

    pub fn official_species_form(&self) -> SpeciesForm {
        match self.0 {
            SpeciesFormExtra::Official(species_form) => species_form,
            SpeciesFormExtra::Extra(extra_form_index) => {
                extra_form_index.national_dex().base_form()
            }
        }
    }

    pub const fn extra_form_index(&self) -> Option<ExtraFormIndex> {
        match self.0 {
            SpeciesFormExtra::Official(..) => None,
            SpeciesFormExtra::Extra(extra_form_index) => Some(extra_form_index),
        }
    }

    pub fn ndex_and_lumi_form(&self) -> (u16, u16) {
        if let Some(dex_and_form) = LUMI_EXTRA_FORM_MAP.get_by_right(self) {
            *dex_and_form
        } else {
            self.official_species_form().split_raw()
        }
    }
}

impl Deref for LumiSpeciesForm {
    type Target = SpeciesFormExtra;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;

#[cfg(feature = "randomize")]
impl Randomize for LumiSpeciesForm {
    fn randomized<R: rand::prelude::Rng>(rng: &mut R) -> Self {
        loop {
            // 20% chance to try an extra form
            if rng.random_range(0..5) == 0 {
                let extra_form_index = ExtraFormIndex::iter().choose(rng);
                if let Some(extra_form_index) = extra_form_index
                    && extra_form_index.in_luminescent()
                {
                    return Self(SpeciesFormExtra::Extra(extra_form_index));
                }
                continue;
            }

            // 80% chance to try an official form
            let species_form = SpeciesForm::randomized(rng);

            if let Ok(lumi_species_form) = Self::from_official(species_form) {
                return lumi_species_form;
            };
        }
    }
}
