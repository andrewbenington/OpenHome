use pkm_rs_types::NationalDex;

use crate::extra_form::ExtraFormIndex;

#[derive(Debug, Clone, thiserror::Error)]
pub enum IncompatibleMonError {
    #[error(
        "unsupported form: {}",
        display_unsupported_official_form(national_dex, form_index)
    )]
    Official { national_dex: u16, form_index: u16 },
    #[error("unsupported extra form: {0}")]
    Extra(ExtraFormIndex),
}

fn display_unsupported_official_form(national_dex: &u16, form_index: &u16) -> String {
    match pkm_rs_resources::species::get_form_identifier(*national_dex, *form_index) {
        Some(identifier) => identifier.to_owned(),
        None => {
            if let Ok(national_dex) = NationalDex::new(*national_dex) {
                let species_name_en = pkm_rs_resources::species_name_en(national_dex);
                format!("{species_name_en} (unknown form index {form_index})")
            } else {
                format!("(invalid national dex/form {national_dex} / {form_index})")
            }
        }
    }
}
