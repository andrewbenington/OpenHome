use crate::ohpkm::extra_form::ExtraFormIndex;

use bimap::BiHashMap;
use std::sync::LazyLock;

/* Luminescent Platinum adds extra forms that don't exist in the
 * official games. These forms are defined using unique form indices.
 *
 * This map only contains forms that don't line up with official form indices.
 */

type LumiPlatNdexAndForm = (u16, u16); // lumi ndex, lumi form
type OpenHomeNdexAndForm = (u16, u16, Option<ExtraFormIndex>); // ndex, form, extra form index

pub static LUMI_EXTRA_FORM_MAP: LazyLock<BiHashMap<LumiPlatNdexAndForm, OpenHomeNdexAndForm>> =
    LazyLock::new(|| {
        BiHashMap::from_iter([
            ((3, 2), (3, 0, Some(ExtraFormIndex::VenusaurGiga))),
            ((3, 3), (3, 0, Some(ExtraFormIndex::VenusaurClone))),
            ((6, 3), (6, 0, Some(ExtraFormIndex::CharizardGiga))),
            ((6, 4), (6, 0, Some(ExtraFormIndex::CharizardClone))),
            ((9, 2), (9, 0, Some(ExtraFormIndex::BlastoiseGiga))),
            ((9, 3), (9, 0, Some(ExtraFormIndex::BlastoiseClone))),
            ((25, 15), (25, 8, None)), // Starter Pikachu
            ((25, 16), (25, 0, Some(ExtraFormIndex::PikachuGiga))),
            ((25, 17), (25, 0, Some(ExtraFormIndex::PikachuClone))),
            ((94, 2), (94, 0, Some(ExtraFormIndex::GengarGiga))),
            ((94, 3), (94, 0, Some(ExtraFormIndex::GengarStitched))),
            ((95, 1), (95, 0, Some(ExtraFormIndex::OnixCrystal))),
            ((133, 2), (133, 0, Some(ExtraFormIndex::EeveeGiga))),
            ((133, 3), (133, 0, Some(ExtraFormIndex::EeveeBandana))),
            ((150, 3), (150, 0, Some(ExtraFormIndex::MewtwoArmorMk2))),
            ((150, 4), (150, 0, Some(ExtraFormIndex::MewtwoArmorMk1))),
        ])
    });
