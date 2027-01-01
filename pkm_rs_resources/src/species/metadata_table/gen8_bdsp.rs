use crate::pkhex_bin::{BDSP_LEVELUP_PKL, BDSP_PERSONAL_FILE};
use crate::species::metadata_table::{BaseStats, GameMetadata, PersonalInfo};
use pkm_rs_types::{NationalDex, PkmType, Stats8};

pub const BDSP_ENTRY_SIZE: usize = 0x44;

pub type GameMetadataBdsp = GameMetadata<PersonalInfoBdsp, BDSP_ENTRY_SIZE>;

pub static METADATA_TABLE_BDSP: GameMetadataBdsp = GameMetadataBdsp::from_binary(
    BDSP_PERSONAL_FILE,
    Some(BDSP_LEVELUP_PKL),
    "Brilliant Diamond/Shining Pearl",
);

#[derive(Debug, Clone, Copy)]
pub struct PersonalInfoBdsp([u8; BDSP_ENTRY_SIZE]);

impl PersonalInfoBdsp {
    pub fn from_pkl_bytes(bytes: &[u8]) -> Self {
        Self(bytes.try_into().unwrap())
    }

    pub fn stats(&self) -> Stats8 {
        Stats8::from_bytes(self.0[0..6].try_into().unwrap())
    }

    pub fn forms_offset(&self) -> Option<u16> {
        let stored_index = i16::from_le_bytes(self.0[0x1e..0x20].try_into().unwrap());
        if stored_index == -1 {
            None
        } else {
            Some(stored_index as u16)
        }
    }

    pub fn game_index_for_form(&self, national_dex: u16, form_index: u16) -> Option<u16> {
        if !self.is_present_in_game() {
            return None;
        }
        if form_index == 0 {
            return Some(national_dex);
        }
        if let Some(forms_offset) = self.forms_offset()
            && form_index < self.form_count() as u16
        {
            Some(forms_offset + form_index - 1)
        } else {
            None
        }
    }

    pub const fn form_count(&self) -> u8 {
        self.0[0x20]
    }

    const fn is_present_in_game(&self) -> bool {
        ((self.0[0x21] >> 6) & 1) == 1
    }
}

impl PersonalInfo for PersonalInfoBdsp {
    const MAX_NATIONAL_DEX: NationalDex = NationalDex::Arceus;

    fn from_pkl_bytes(bytes: &'static [u8]) -> Self {
        Self::from_pkl_bytes(bytes)
    }

    fn stats(&self) -> BaseStats {
        BaseStats::Modern(self.stats())
    }

    fn types_fallible(&self) -> (Option<PkmType>, Option<PkmType>) {
        (PkmType::from_byte(self.0[6]), PkmType::from_byte(self.0[7]))
    }

    fn game_index_for_form(&self, national_dex: u16, form_index: u16) -> Option<u16> {
        self.game_index_for_form(national_dex, form_index)
    }

    fn source_name(&self) -> &'static str {
        "Brilliant Diamond/Shining Pearl"
    }

    fn form_is_present_in_game(&self, _national_dex: u16, _form_index: u16) -> bool {
        self.is_present_in_game()
    }
}

#[cfg(test)]
mod tests {
    use pkm_rs_types::form;

    use crate::species::metadata_table::MetadataTable;

    use super::*;

    #[test]
    fn cap_pikachu_not_present() {
        let index =
            METADATA_TABLE_BDSP.get_game_index(NationalDex::Pikachu as u16, form::PIKACHU_STARTER);

        assert!(index.is_none());

        assert!(
            !METADATA_TABLE_BDSP
                .form_is_present(NationalDex::Pikachu as u16, form::PIKACHU_STARTER)
        );
    }
}
