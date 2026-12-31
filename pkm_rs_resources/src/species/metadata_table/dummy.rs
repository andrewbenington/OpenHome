use crate::pkhex_bin::{LZA_LEVELUP_PKL, LZA_PERSONAL_FILE};

// DUMMY VALUE PROVIDED SO PROGRAM DOESN'T CRASH
pub static METADATA_TABLE_POLISHED_CRYSTAL: crate::species::metadata_table::gen9_za::GameMetadataLza =
  crate::species::metadata_table::gen9_za::GameMetadataLza::from_binary(LZA_PERSONAL_FILE, LZA_LEVELUP_PKL, "Legends Z-A");
