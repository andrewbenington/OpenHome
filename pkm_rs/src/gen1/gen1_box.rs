use std::mem::offset_of;

use pkm_rs_types::{Language, OriginGame};
use static_assertions::const_assert_eq;

use crate::gen1::gen1_constants::{MAX_BOX_SLOT_INTL, MAX_BOX_SLOT_JP, STRING_LENGTH_JP};
use crate::gen1::pk1_list::{
    Pk1BoxListIntl, Pk1BoxListRaw, Pk1SingleBoxList, Pk1SingleBoxListIntl, Pk1SingleBoxListJp,
};
use crate::gen1::pk1_stored::Pk1SingleList;
use crate::gen1::{
    BOX_SLOTS_INTL, BoxFull, BoxSlot, BoxSlotIntl, BoxSlotJp, Gen1SaveContext, Pk1Intl,
    STRING_LENGTH_INTL,
};
use crate::result::{Error, Result, StdResult};

type Gen1BoxIntlRaw = Pk1BoxListRaw<BOX_SLOTS_INTL, STRING_LENGTH_INTL>;
type PikachuFriendship = u8;

#[derive(Debug)]
pub struct BoxReaderIntl<'a> {
    raw: &'a Pk1BoxListIntl,
    game: Option<OriginGame>,
    language: Language,
    pikachu_friendship: PikachuFriendship,
    save_trainer_id: u16,
}

impl<'a> BoxReaderIntl<'a> {
    pub(crate) const fn new(
        raw: &'a Pk1BoxListIntl,
        game: Option<OriginGame>,
        language: Language,
        pikachu_friendship: u8,
        save_trainer_id: u16,
    ) -> Self {
        Self {
            raw,
            game,
            language,
            pikachu_friendship,
            save_trainer_id,
        }
    }

    pub(crate) const fn slot_is_empty(&self, box_slot: BoxSlotIntl) -> bool {
        self.raw.slot_is_empty(box_slot.to_usize())
    }

    fn pk1_from_stored(&self, stored: &Pk1SingleBoxListIntl) -> Result<Option<Pk1Intl>> {
        Pk1Intl::from_stored_intl(stored, self)
    }

    pub(crate) fn try_load_pk1_at(&self, box_slot: BoxSlotIntl) -> Result<Option<Pk1Intl>> {
        let slot_data = self.raw.get_pk1_at(box_slot.to_usize());
        if slot_data.is_empty_slot() {
            Ok(None)
        } else {
            self.pk1_from_stored(&self.raw.get_pk1_at(box_slot.to_usize()))
        }
    }
}

impl<'a> Gen1SaveContext for BoxReaderIntl<'a> {
    fn game(&self) -> Option<OriginGame> {
        self.game
    }

    fn language(&self) -> Language {
        self.language
    }

    fn pikachu_friendship(&self) -> u8 {
        self.pikachu_friendship
    }

    fn trainer_id(&self) -> u16 {
        self.save_trainer_id
    }
}

#[derive(Debug)]
pub struct BoxWriterIntl<'a> {
    raw: &'a mut Pk1BoxListIntl,
    game: Option<OriginGame>,
    language: Language,
    pikachu_friendship: PikachuFriendship,
    save_trainer_id: u16,
}

impl<'a> BoxWriterIntl<'a> {
    pub(crate) const fn new(
        raw: &'a mut Pk1BoxListIntl,
        game: Option<OriginGame>,
        language: Language,
        pikachu_friendship: u8,
        save_trainer_id: u16,
    ) -> Self {
        Self {
            raw,
            game,
            language,
            pikachu_friendship,
            save_trainer_id,
        }
    }

    pub fn insert_pk1_at(&mut self, box_slot: BoxSlotIntl, mon: &Pk1Intl) -> Result<()> {
        Ok(self
            .raw
            .insert_pk1_at(box_slot.to_usize(), &mon.to_stored_intl()?)?)
    }

    pub fn replace_pk1_at(
        &mut self,
        box_slot: BoxSlotIntl,
        mon: &Pk1Intl,
    ) -> Result<Option<Pk1Intl>> {
        let replaced = self
            .raw
            .replace_pk1_at(box_slot.to_usize(), &mon.to_stored_intl()?);
        self.pk1_from_stored(&replaced)
    }

    fn pk1_from_stored(&self, stored: &Pk1SingleBoxListIntl) -> Result<Option<Pk1Intl>> {
        Pk1Intl::from_stored_intl(stored, self)
    }

    pub fn remove_pk1_at(&mut self, box_slot: BoxSlotIntl) {
        self.raw.remove_mon_at(box_slot.to_usize());
    }
}

impl<'a> Gen1SaveContext for BoxWriterIntl<'a> {
    fn game(&self) -> Option<OriginGame> {
        self.game
    }

    fn language(&self) -> Language {
        self.language
    }

    fn pikachu_friendship(&self) -> u8 {
        self.pikachu_friendship
    }

    fn trainer_id(&self) -> u16 {
        self.save_trainer_id
    }
}

const BOX_PKM_DATA_OFFSET: usize = 0x16;
const BOX_TRAINER_NAME_OFFSET: usize = 0x2aa;
const BOX_NICKNAME_OFFSET: usize = 0x386;

const_assert_eq!(offset_of!(Gen1BoxIntlRaw, box_data), BOX_PKM_DATA_OFFSET);
const_assert_eq!(
    offset_of!(Gen1BoxIntlRaw, trainer_names),
    BOX_TRAINER_NAME_OFFSET
);
const_assert_eq!(offset_of!(Gen1BoxIntlRaw, nicknames), BOX_NICKNAME_OFFSET);
