import { PK4 } from '@openhome-core/pkm'
import { Item } from '@openhome-core/resources/consts/Items'
import { PT_TRANSFER_RESTRICTIONS } from '@openhome-core/resources/consts/TransferRestrictions'
import { isRestricted } from '@openhome-core/save/util/TransferRestrictions'
import { bytesToUint16LittleEndian } from '@openhome-core/util/byteLogic'
import { readGen4StringFromBytes } from '@openhome-core/util/stringConversion'
import { BinaryGender, ExtraFormIndex, Language, OriginGame } from '@pkm-rs/pkg'
import { G4SAV } from './G4SAV'
import { SaveFileParameters } from './types'
import { hasDesmumeFooter } from './util'

export class PtSAV extends G4SAV {
  static pkmType = PK4
  static saveTypeID = 'PtSAV'

  name: string
  tid: number
  sid: number
  displayID: string
  trainerGender: BinaryGender

  invalid: boolean = false
  tooEarlyToOpen: boolean = false

  origin = OriginGame.Platinum

  static transferRestrictions = PT_TRANSFER_RESTRICTIONS

  static TRAINER_NAME_OFFSET = 0x68

  static TRAINER_ID_OFFSET = 0x78

  static BOX_SIZE = 0xff0

  static GENERAL_BLOCK_OFFSET = 0x0000

  static GENERAL_BLOCK_SIZE = 0xcf2c

  static STORAGE_BLOCK_OFFSET = 0xcf2c

  static STORAGE_BLOCK_SIZE = 0x121e4

  static BOX_NAMES_OFFSET = 0x11ee0

  currentSaveStorageBlockOffset: number = PtSAV.STORAGE_BLOCK_OFFSET

  storageBlockSize: number = PtSAV.STORAGE_BLOCK_SIZE

  boxSize: number = PtSAV.BOX_SIZE

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super(bytes, params)
    // current storage block could be either the first or second one,
    // depending on save count
    const firstBlockSaveCount = this.getCurrentSaveCount(
      PtSAV.STORAGE_BLOCK_OFFSET,
      PtSAV.STORAGE_BLOCK_SIZE
    )
    const secondBlockSaveCount = this.getCurrentSaveCount(
      PtSAV.STORAGE_BLOCK_OFFSET + 0x40000,
      PtSAV.STORAGE_BLOCK_SIZE
    )
    if (
      secondBlockSaveCount !== undefined &&
      (firstBlockSaveCount === undefined || secondBlockSaveCount > firstBlockSaveCount)
    ) {
      this.currentSaveStorageBlockOffset += 0x40000
    }
    this.currentSaveBoxStartOffset = this.currentSaveStorageBlockOffset + 4
    this.boxNamesOffset = this.currentSaveStorageBlockOffset + PtSAV.BOX_NAMES_OFFSET
    this.name = readGen4StringFromBytes(new DataView(bytes.buffer), PtSAV.TRAINER_NAME_OFFSET, 8)
    this.tid = bytesToUint16LittleEndian(bytes, PtSAV.TRAINER_ID_OFFSET)
    this.sid = bytesToUint16LittleEndian(bytes, PtSAV.TRAINER_ID_OFFSET + 2)
    this.displayID = this.tid.toString().padStart(5, '0')
    this.trainerGender = bytes[PtSAV.TRAINER_ID_OFFSET + 8]
    this.buildBoxes()
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    return !isRestricted(PT_TRANSFER_RESTRICTIONS, nationalDex, formNumber, extraFormIndex)
  }

  supportsItem(itemIndex: number) {
    return itemIndex <= Item.SecretKey
  }

  static fileIsSave(bytes: Uint8Array): boolean {
    if (bytes.length < G4SAV.SAVE_SIZE_BYTES) {
      return false
    }
    if (bytes.length > G4SAV.SAVE_SIZE_BYTES) {
      if (!hasDesmumeFooter(bytes, G4SAV.SAVE_SIZE_BYTES)) {
        return false
      }
    }

    return G4SAV.validDateAndSize(bytes, 0x4cf2c)
  }

  static includesOrigin(origin: OriginGame) {
    return origin === OriginGame.Platinum
  }

  get language(): Language {
    return this.bytes[PtSAV.TRAINER_ID_OFFSET + 0x19]
  }
}
