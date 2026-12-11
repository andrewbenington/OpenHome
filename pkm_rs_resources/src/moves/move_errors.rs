use std::num::NonZeroU16;

use crate::Error;

#[derive(Debug, Clone, thiserror::Error)]
#[error("move index {0} is incompatible")]
pub struct MoveIncompatible(pub NonZeroU16);

#[derive(Debug, Clone, thiserror::Error)]
#[error("slot {slot_index} could not be converted")]
pub struct MoveConversionError {
    pub slot_index: u8,
    #[source]
    pub source: MoveIncompatible,
}

impl From<MoveConversionError> for Error {
    fn from(_value: MoveConversionError) -> Self {
        todo!()
    }
}
