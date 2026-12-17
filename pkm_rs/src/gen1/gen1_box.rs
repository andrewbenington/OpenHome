use std::mem::offset_of;

use pkm_rs_types::{Language, OriginGame};
use static_assertions::const_assert_eq;

use crate::{
    gen1::{
        BOX_SLOTS_INTL, BoxFull, BoxSlot, BoxSlotIntl, Gen1SaveContext, Pk1Intl,
        STRING_LENGTH_INTL, pk1_list::Pk1BoxListRaw, pk1_stored::Pk1StoredRaw,
    },
    result::{Result, StdResult},
};

type Gen1BoxIntlRaw = Pk1BoxListRaw<BOX_SLOTS_INTL, STRING_LENGTH_INTL>;
type PikachuFriendship = u8;

#[derive(Debug)]
pub struct BoxReader<'a, const MAX_SLOT: usize, const STR_LEN: usize> {
    raw: &'a Pk1BoxListRaw<MAX_SLOT, STR_LEN>,
    game: Option<OriginGame>,
    language: Language,
    pikachu_friendship: PikachuFriendship,
    save_trainer_id: u16,
}

impl<'a, const MAX_SLOT: usize, const STR_LEN: usize> BoxReader<'a, MAX_SLOT, STR_LEN> {
    pub(crate) const fn new(
        raw: &'a Pk1BoxListRaw<MAX_SLOT, STR_LEN>,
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

    pub(crate) const fn slot_is_empty(&self, box_slot: BoxSlot<MAX_SLOT>) -> bool {
        self.raw.slot_is_empty(box_slot)
    }

    pub(crate) fn try_load_pk1_at(&self, box_slot: BoxSlot<MAX_SLOT>) -> Result<Option<Pk1Intl>> {
        let slot_data = self.raw.get_pk1_at(box_slot);
        if slot_data.is_empty_slot() {
            Ok(None)
        } else {
            self.pk1_from_stored(&self.raw.get_pk1_at(box_slot))
        }
    }

    fn pk1_from_stored(&self, stored: &Pk1StoredRaw) -> Result<Option<Pk1Intl>> {
        Pk1Intl::from_stored_and_save_ctx(stored, self)
    }

    // pub fn is_full(&self) -> bool {
    //     self.raw.is_full()
    // }
}

impl<'a, const MAX_SLOT: usize, const STR_LEN: usize> Gen1SaveContext
    for BoxReader<'a, MAX_SLOT, STR_LEN>
{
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
pub struct BoxWriter<'a, const MAX_SLOT: usize, const STR_LEN: usize> {
    raw: &'a mut Pk1BoxListRaw<MAX_SLOT, STR_LEN>,
    game: Option<OriginGame>,
    language: Language,
    pikachu_friendship: PikachuFriendship,
    save_trainer_id: u16,
}

impl<'a, const MAX_SLOT: usize, const STR_LEN: usize> BoxWriter<'a, MAX_SLOT, STR_LEN> {
    pub(crate) const fn new(
        raw: &'a mut Pk1BoxListRaw<MAX_SLOT, STR_LEN>,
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

    // pub(crate) fn try_load_pk1_at(&self, box_slot: BoxSlotIntl) -> Result<Option<Pk1Intl>> {
    //     self.pk1_from_stored(&self.raw.get_pk1_at(box_slot))
    // }

    // fn set_pk1_at(&mut self, box_slot: BoxSlotIntl, mon: Pk1Intl) {
    //     if let Ok(mon) = Pk1StoredRaw::try_from(&mon) {
    //         self.raw.set_pk1_at(box_slot, &mon);
    //     }
    // }

    // fn try_replace_pk1_at(
    //     &mut self,
    //     box_slot: BoxSlotIntl,
    //     mon: Pk1Intl,
    // ) -> Result<Option<Pk1Intl>> {
    //     let replaced = self.try_load_pk1_at(box_slot)?;
    //     self.set_pk1_at(box_slot, mon);
    //     Ok(replaced)
    // }

    // fn pk1_from_stored(&self, stored: &Pk1StoredRaw) -> Result<Option<Pk1Intl>> {
    //     Pk1Intl::from_stored_and_save_ctx(stored, self).map(Some)
    // }

    // fn clear_slot(&mut self, box_slot: BoxSlotIntl) -> Result<Option<Pk1Intl>> {
    //     let replaced = self.raw.clear_slot(box_slot);
    //     if replaced.is_empty_slot() {
    //         Ok(None)
    //     } else {
    //         self.pk1_from_stored(&replaced)
    //     }
    // }

    pub fn insert_pk1_at(
        &mut self,
        box_slot: BoxSlotIntl,
        mon: &Pk1Intl,
    ) -> StdResult<(), BoxFull> {
        if let Ok(mon) = Pk1StoredRaw::try_from(mon) {
            self.raw.insert_pk1_at(box_slot, &mon)?;
        }

        Ok(())
    }

    pub fn replace_pk1_at(
        &mut self,
        box_slot: BoxSlotIntl,
        mon: &Pk1Intl,
    ) -> Result<Option<Pk1Intl>> {
        let mon = Pk1StoredRaw::try_from(mon)?;
        let replaced = self.raw.replace_pk1_at(box_slot, &mon);
        self.pk1_from_stored(&replaced)
    }

    fn pk1_from_stored(&self, stored: &Pk1StoredRaw) -> Result<Option<Pk1Intl>> {
        Pk1Intl::from_stored_and_save_ctx(stored, self)
    }

    pub fn remove_pk1_at(&mut self, box_slot: BoxSlotIntl) {
        self.raw.remove_mon_at(box_slot);
    }
}

impl<'a> Gen1SaveContext for BoxWriter<'a> {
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
