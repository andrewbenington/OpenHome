import { PK4 } from '@openhome-core/pkm'
import { Item } from '@openhome-core/resources/consts/Items'
import { HGSS_TRANSFER_RESTRICTIONS } from '@openhome-core/resources/consts/TransferRestrictions'
import { isRestricted } from '@openhome-core/save/util/TransferRestrictions'
import { bytesToUint16LittleEndian } from '@openhome-core/util/byteLogic'
import { readGen4StringFromBytes } from '@openhome-core/util/stringConversion'
import { BinaryGender, ExtraFormIndex, Language, OriginGame } from '@pkm-rs/pkg'
import { G4SAV } from './G4SAV'
import { SaveFileParameters } from './types'
import { hasDesmumeFooter } from './util'

export class HGSSSAV extends G4SAV {
  static pkmType = PK4

  name: string
  tid: number
  sid: number
  displayID: string
  trainerGender: BinaryGender

  invalid: boolean = false
  tooEarlyToOpen: boolean = false

  static transferRestrictions = HGSS_TRANSFER_RESTRICTIONS

  static TRAINER_NAME_OFFSET = 0x64

  static TRAINER_ID_OFFSET = 0x74

  static BOX_SIZE = 0xff0 + 0x10

  static GENERAL_BLOCK_OFFSET = 0x0000

  static GENERAL_BLOCK_SIZE = 0xf628

  static STORAGE_BLOCK_OFFSET = 0xf700

  static STORAGE_BLOCK_SIZE = 0x12310

  static BOX_NAMES_OFFSET = 0x12008

  static BLOCK_FOOTER_SIZE = 0x10

  currentSaveStorageBlockOffset: number = HGSSSAV.STORAGE_BLOCK_OFFSET

  storageBlockSize: number = HGSSSAV.STORAGE_BLOCK_SIZE

  boxSize: number = HGSSSAV.BOX_SIZE

  footerSize: number = HGSSSAV.BLOCK_FOOTER_SIZE

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super(bytes, params)
    // current storage block could be either the first or second one,
    // depending on save count
    const firstBlockSaveCount = this.getCurrentSaveCount(
      HGSSSAV.STORAGE_BLOCK_OFFSET,
      HGSSSAV.STORAGE_BLOCK_SIZE
    )
    const secondBlockSaveCount = this.getCurrentSaveCount(
      HGSSSAV.STORAGE_BLOCK_OFFSET + 0x40000,
      HGSSSAV.STORAGE_BLOCK_SIZE
    )
    if (
      secondBlockSaveCount !== undefined &&
      (firstBlockSaveCount === undefined || secondBlockSaveCount > firstBlockSaveCount)
    ) {
      this.currentSaveStorageBlockOffset += 0x40000
    }

    this.currentSaveBoxStartOffset = this.currentSaveStorageBlockOffset
    this.boxNamesOffset = this.currentSaveStorageBlockOffset + HGSSSAV.BOX_NAMES_OFFSET
    this.name = readGen4StringFromBytes(new DataView(bytes.buffer), HGSSSAV.TRAINER_NAME_OFFSET, 8)
    this.tid = bytesToUint16LittleEndian(bytes, HGSSSAV.TRAINER_ID_OFFSET)
    this.sid = bytesToUint16LittleEndian(bytes, HGSSSAV.TRAINER_ID_OFFSET + 2)
    this.displayID = this.tid.toString().padStart(5, '0')
    this.trainerGender = bytes[HGSSSAV.TRAINER_ID_OFFSET + 8]
    this.buildBoxes()
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    return !isRestricted(HGSS_TRANSFER_RESTRICTIONS, nationalDex, formNumber, extraFormIndex)
  }

  supportsItem(itemIndex: number) {
    return itemIndex <= Item.EnigmaStone
  }

  static saveTypeName = 'Pokémon HeartGold/SoulSilver'
  static saveTypeID = 'HGSSSAV'

  static fileIsSave(bytes: Uint8Array): boolean {
    if (bytes.length < G4SAV.SAVE_SIZE_BYTES) {
      return false
    }
    if (bytes.length > G4SAV.SAVE_SIZE_BYTES) {
      if (!hasDesmumeFooter(bytes, G4SAV.SAVE_SIZE_BYTES)) {
        return false
      }
    }

    return G4SAV.validDateAndSize(bytes, 0x4f628)
  }

  static includesOrigin(origin: OriginGame) {
    return origin === OriginGame.HeartGold || origin === OriginGame.SoulSilver
  }

  get language(): Language {
    return this.bytes[HGSSSAV.TRAINER_ID_OFFSET + 0x19]
  }
}
