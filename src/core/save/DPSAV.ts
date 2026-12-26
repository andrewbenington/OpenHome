import { PK4 } from '@openhome-core/pkm'
import { Item } from '@openhome-core/resources/consts/Items'
import { DP_TRANSFER_RESTRICTIONS } from '@openhome-core/resources/consts/TransferRestrictions'
import { isRestricted } from '@openhome-core/save/util/TransferRestrictions'
import { bytesToUint16LittleEndian } from '@openhome-core/util/byteLogic'
import { readGen4StringFromBytes } from '@openhome-core/util/stringConversion'
import { BinaryGender, ExtraFormIndex, Language, OriginGame } from '@pkm-rs/pkg'
import { G4SAV } from './G4SAV'
import { SaveFileParameters } from './types'
import { hasDesmumeFooter } from './util'

export class DPSAV extends G4SAV {
  static pkmType = PK4

  name: string
  tid: number
  sid: number
  displayID: string
  trainerGender: BinaryGender

  invalid: boolean = false
  tooEarlyToOpen: boolean = false

  static transferRestrictions = DP_TRANSFER_RESTRICTIONS

  static TRAINER_NAME_OFFSET = 0x64

  static TRAINER_ID_OFFSET = 0x74

  static BOX_SIZE = 0xff0

  static GENERAL_BLOCK_OFFSET = 0x0000

  static GENERAL_BLOCK_SIZE = 0xc100

  static STORAGE_BLOCK_OFFSET = 0xc100

  static STORAGE_BLOCK_SIZE = 0x121e0

  static BOX_NAMES_OFFSET = 0x11ee0

  currentSaveStorageBlockOffset: number = DPSAV.STORAGE_BLOCK_OFFSET

  storageBlockSize: number = DPSAV.STORAGE_BLOCK_SIZE

  boxSize: number = DPSAV.BOX_SIZE

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super(bytes, params)
    // current storage block could be either the first or second one,
    // depending on save count
    const firstBlockSaveCount = this.getCurrentSaveCount(
      DPSAV.STORAGE_BLOCK_OFFSET,
      DPSAV.STORAGE_BLOCK_SIZE
    )
    const secondBlockSaveCount = this.getCurrentSaveCount(
      DPSAV.STORAGE_BLOCK_OFFSET + 0x40000,
      DPSAV.STORAGE_BLOCK_SIZE
    )
    if (
      secondBlockSaveCount !== undefined &&
      (firstBlockSaveCount === undefined || secondBlockSaveCount > firstBlockSaveCount)
    ) {
      this.currentSaveStorageBlockOffset += 0x40000
    }
    this.currentSaveBoxStartOffset = this.currentSaveStorageBlockOffset + 4
    this.boxNamesOffset = this.currentSaveStorageBlockOffset + DPSAV.BOX_NAMES_OFFSET
    this.name = readGen4StringFromBytes(new DataView(bytes.buffer), DPSAV.TRAINER_NAME_OFFSET, 8)
    this.tid = bytesToUint16LittleEndian(bytes, DPSAV.TRAINER_ID_OFFSET)
    this.sid = bytesToUint16LittleEndian(bytes, DPSAV.TRAINER_ID_OFFSET + 2)
    this.displayID = this.tid.toString().padStart(5, '0')
    this.trainerGender = bytes[DPSAV.TRAINER_ID_OFFSET + 8]
    this.buildBoxes()
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    return !isRestricted(DP_TRANSFER_RESTRICTIONS, nationalDex, formNumber, extraFormIndex)
  }

  supportsItem(itemIndex: number) {
    return itemIndex <= Item.SecretPotion
  }

  static saveTypeName = 'Pokémon Diamond/Pearl'
  static saveTypeID = 'DPSAV'

  static fileIsSave(bytes: Uint8Array): boolean {
    if (bytes.length < G4SAV.SAVE_SIZE_BYTES) {
      return false
    }
    if (bytes.length > G4SAV.SAVE_SIZE_BYTES) {
      if (!hasDesmumeFooter(bytes, G4SAV.SAVE_SIZE_BYTES)) {
        return false
      }
    }

    return G4SAV.validDateAndSize(bytes, 0x4c100)
  }

  static includesOrigin(origin: OriginGame) {
    return origin === OriginGame.Diamond || origin === OriginGame.Pearl
  }

  get language(): Language {
    return this.bytes[DPSAV.TRAINER_ID_OFFSET + 0x19]
  }
}
