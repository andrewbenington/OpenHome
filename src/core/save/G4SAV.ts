import { PK4 } from '@openhome-core/pkm'
import * as encryption from '@openhome-core/pkm/util/encryption'
import { CRC16_CCITT } from '@openhome-core/save/encryption/Encryption'
import { readGen4StringFromBytes } from '@openhome-core/util'
import {
  bytesToUint16LittleEndian,
  bytesToUint32LittleEndian,
  uint16ToBytesLittleEndian,
} from '@openhome-core/util/byteLogic'
import { ConvertStrategy, ExtraFormIndex, Language, OriginGame } from '@pkm-rs/pkg'
import { OHPKM } from '../pkm/OHPKM'
import { Errorable, Option } from '../util/functional'
import { Box, BoxAndSlot, OfficialSAV } from './interfaces'
import { LookupType, SaveFileParameters } from './types'
import { PathData } from './util/path'

const PKM_BOX_SIZE = 136

export abstract class G4SAV extends OfficialSAV<PK4> {
  static BOX_COUNT = 18
  static pkmType = PK4
  static SAVE_SIZE_BYTES = 0x80000
  static lookupType: LookupType = 'gen345'

  origin: OriginGame
  isPlugin = false as const

  boxRows = 5
  boxColumns = 6

  filePath: PathData
  fileCreated?: Date

  money: number = 0 // TODO: Gen 4 money
  abstract name: string
  abstract tid: number
  abstract sid: number
  abstract displayID: string
  abstract language: Language

  currentPCBox: number = 0 // TODO: Gen 4 current box

  boxes: Array<Box<PK4>>

  bytes: Uint8Array

  invalid: boolean = false
  tooEarlyToOpen: boolean = false

  updatedBoxSlots: BoxAndSlot[] = []

  currentSaveStorageBlockOffset: number = 0

  currentSaveBoxStartOffset: number = 0

  storageBlockSize: number = 0

  boxSize: number = 0xff0

  boxNamesOffset: number = 0

  footerSize: number = 0x14

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super()
    this.bytes = bytes
    this.filePath = params.path
    this.boxes = Array(G4SAV.BOX_COUNT)
    if (bytesToUint32LittleEndian(bytes, 0) === 0xffffffff) {
      this.tooEarlyToOpen = true
      this.origin = OriginGame.Diamond
      return
    }
    const possibleOrigin = bytes[0x80]
    if (G4SAV.includesOrigin(possibleOrigin)) {
      this.origin = possibleOrigin
    } else {
      this.origin = 0
    }
  }

  getCurrentSaveCount(blockOffset: number, blockSize: number): Option<number> {
    const storedCount = bytesToUint32LittleEndian(
      this.bytes,
      blockOffset + blockSize - this.footerSize
    )

    // if the game has only been saved once, the second block will be full of 0xffffffff, so we return -1 to indicate it has never been saved before
    return storedCount === 0xffffffff ? undefined : storedCount
  }

  buildBoxes() {
    if (bytesToUint32LittleEndian(this.bytes, this.currentSaveBoxStartOffset) === 0xffffffff) {
      this.tooEarlyToOpen = true
      return
    }

    for (let box = 0; box < 18; box++) {
      const boxLabel = readGen4StringFromBytes(
        new DataView(this.bytes.buffer),
        this.boxNamesOffset + 40 * box,
        20
      )

      this.boxes[box] = new Box(boxLabel, 30)
    }

    for (let box = 0; box < 18; box++) {
      for (let monIndex = 0; monIndex < 30; monIndex++) {
        try {
          const monData = this.getMonBytesAt(box, monIndex)
          const mon = PK4.fromBytes(monData, { encrypted: true })

          if (!this.slotIsEmpty(box, monIndex)) {
            // set game origin if origin missing and matching mon is found; necessary for diamond/pearl
            if (
              this.origin === 0 &&
              mon.trainerID === this.tid &&
              mon.secretID === this.sid &&
              mon.trainerName === this.name
            ) {
              this.origin = mon.gameOfOrigin
            }
            this.boxes[box].boxSlots[monIndex] = mon
          }
        } catch (e) {
          console.error(`G4SAV: ${e}`)
        }
      }
    }

    if (this.origin === 0) {
      this.origin = this.filePath.raw.toLocaleLowerCase().includes('pearl')
        ? OriginGame.Pearl
        : OriginGame.Diamond
    }
  }

  getMonBytesAt(box: number, boxSlot: number): ArrayBuffer {
    const startByte = this.currentSaveBoxStartOffset + this.boxSize * box + PKM_BOX_SIZE * boxSlot
    const endByte =
      this.currentSaveBoxStartOffset + this.boxSize * box + PKM_BOX_SIZE * (boxSlot + 1)
    return this.bytes.slice(startByte, endByte).buffer
  }

  slotIsEmpty(box: number, boxSlot: number): boolean {
    const mon = PK4.fromBytes(this.getMonBytesAt(box, boxSlot), { encrypted: true })
    return mon.nationalDex === 0
  }

  getStorageChecksum() {
    return bytesToUint16LittleEndian(
      this.bytes,
      this.currentSaveStorageBlockOffset + this.storageBlockSize - 2
    )
  }

  updateStorageChecksum = () => {
    const newChecksum = CRC16_CCITT(
      this.bytes,
      this.currentSaveStorageBlockOffset,
      this.storageBlockSize - this.footerSize
    )

    this.bytes.set(
      uint16ToBytesLittleEndian(newChecksum),
      this.currentSaveStorageBlockOffset + this.storageBlockSize - 2
    )
  }

  prepareForSaving() {
    this.updatedBoxSlots.forEach(({ box, boxSlot: index }) => {
      const mon = this.boxes[box].boxSlots[index]

      const writeIndex = this.currentSaveBoxStartOffset + this.boxSize * box + PKM_BOX_SIZE * index

      // mon will be undefined if pokemon was moved from this slot
      // and the slot was left empty
      if (mon) {
        try {
          if (mon.gameOfOrigin && mon.nationalDex) {
            mon.refreshChecksum()
            this.bytes.set(new Uint8Array(mon.toPCBytes()), writeIndex)
          }
        } catch (e) {
          console.error(`G4SAV.prepareForSaving: ${e}`)
        }
      } else {
        this.bytes.set(G4SAV.emptySlotBytes(), writeIndex)
      }
    })
    this.updateStorageChecksum()
  }

  static emptySlotBytes(): Uint8Array<ArrayBuffer> {
    const shuffledBytes = encryption.shuffleBlocksGen45(gen45EmptySlotBytes().buffer)
    return new Uint8Array(encryption.decryptByteArrayGen45(shuffledBytes))
  }

  convertOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PK4> {
    return PK4.fromOhpkm(ohpkm, strategy)
  }

  abstract supportsMon(
    nationalDex: number,
    formNumber: number,
    extraFormIndex?: ExtraFormIndex
  ): boolean

  static saveTypeAbbreviation = 'DPPt/HGSS'
  static saveTypeName = 'Pokémon Diamond/Pearl/Platinum/HeartGold/SoulSilver'
  static saveTypeID = 'G4SAV'

  // Gen 4 saves include a size and hex "date" that can identify save type
  static validDateAndSize(bytes: Uint8Array, offset: number) {
    const size = bytesToUint32LittleEndian(bytes, offset - 0xc)

    if (size !== (offset & 0xffff)) return false
    const date = bytesToUint32LittleEndian(bytes, offset - 0x8)

    const DATE_INT = 0x20060623
    const DATE_KO = 0x20070903

    return date === DATE_INT || date === DATE_KO
  }

  static includesOrigin(origin: OriginGame) {
    return (
      (origin >= OriginGame.Diamond && origin <= OriginGame.Platinum) ||
      (origin >= OriginGame.HeartGold && origin <= OriginGame.SoulSilver)
    )
  }

  getMonAt(boxNum: number, boxSlot: number) {
    const box = this.boxes[boxNum]
    if (!box) return undefined
    return box.boxSlots[boxSlot]
  }

  setMonAt(boxNum: number, boxSlot: number, mon: Option<PK4>): void {
    const box = this.boxes[boxNum]
    if (!box) return
    box.boxSlots[boxSlot] = mon
  }
}

// return new array so mutations don't happen
export const gen45EmptySlotBytes = () => new Uint8Array(136)
