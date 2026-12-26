import { toGen1PokemonIndex } from '@openhome-core/pkm'
import PK1_JS from '@openhome-core/pkm/PK1_JS'
import { NationalDex } from '@openhome-core/resources/consts/NationalDex'
import { GEN1_TRANSFER_RESTRICTIONS } from '@openhome-core/resources/consts/TransferRestrictions'
import { readGameBoyStringFromBytes } from '@openhome-core/util'
import { bytesToUint16BigEndian, xorChecksum8BitLe } from '@openhome-core/util/byteLogic'
import { Errorable, Option, range, unique } from '@openhome-core/util/functional'
import { utf16StringToGen12 } from '@openhome-core/util/stringConversion'
import {
  BinaryGender,
  ConvertStrategy,
  ExtraFormIndex,
  ItemGen1,
  Language,
  OriginGame,
} from '@pkm-rs/pkg'
import { OHPKM } from '../pkm/OHPKM'
import { Box, BoxAndSlot, OfficialSAV } from './interfaces'
import { LookupType, SaveFileParameters } from './types'
import {
  areGen2JapanCrystalChecksumsValid,
  areGen2JapanGoldSilverChecksumsValid,
  looksLikeGen1JapanSave,
} from './util/gbJapanChecksums'
import { PathData } from './util/path'

const SAVE_SIZE_BYTES = 0x8000
const TRAINER_NAME_SIZE = 11

export class G1SAV extends OfficialSAV<PK1_JS> {
  static pkmType = PK1_JS

  static transferRestrictions = GEN1_TRANSFER_RESTRICTIONS
  static lookupType: LookupType = 'gen12'

  NUM_BOXES = 14

  CURRENT_BOX_NUM_OFFSET = 0x284c

  CURRENT_BOX_DATA_OFFSET = 0x30c0

  BOX_SIZE = 0x462

  BOX_PKM_OFFSET = 0x16

  BOX_PKM_SIZE = 0x21

  BOX_OT_OFFSET = 0x2aa

  BOX_NICKNAME_OFFSET = 0x386

  origin: OriginGame = OriginGame.Red
  isPlugin = false as const

  boxRows = 4
  boxColumns = 5

  filePath: PathData
  fileCreated?: Date

  money: number = 0 // TODO: set money for gen 1 saves
  name: string
  tid: number
  displayID: string
  language = Language.None

  currentPCBox: number
  boxes: Array<Box<PK1_JS>>

  bytes: Uint8Array

  invalid: boolean = false
  tooEarlyToOpen: boolean = false

  updatedBoxSlots: BoxAndSlot[] = []

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super()
    this.bytes = bytes
    const dataView = new DataView(this.bytes.buffer)

    this.filePath = params.path
    this.tid = bytesToUint16BigEndian(this.bytes, 0x2605)
    this.displayID = this.tid.toString().padStart(5, '0')
    this.name = readGameBoyStringFromBytes(dataView, 0x2598, 11)

    this.currentPCBox = this.bytes[this.CURRENT_BOX_NUM_OFFSET] & 0x7f
    this.boxes = Array(this.NUM_BOXES)

    if (this.currentPCBox > this.NUM_BOXES) {
      this.invalid = true
      return
    }
    let currenBoxByteOffset

    if (this.currentPCBox < 6) {
      currenBoxByteOffset = 0x4000 + this.currentPCBox * this.BOX_SIZE
    } else {
      currenBoxByteOffset = 0x6000 + (this.currentPCBox - 6) * this.BOX_SIZE
    }
    this.bytes.set(
      this.bytes.slice(this.CURRENT_BOX_DATA_OFFSET, this.CURRENT_BOX_DATA_OFFSET + this.BOX_SIZE),
      currenBoxByteOffset
    )

    this.origin = OriginGame.Red
    if (this.bytes[0x271c] > 0 || params.path.name.toLowerCase().includes('yellow')) {
      // pikachu friendship
      this.origin = OriginGame.Yellow
    } else if (params.path.name.toLowerCase().includes('blue')) {
      this.origin = OriginGame.BlueGreen
    } else {
      this.origin = OriginGame.Red
    }
    const pokemonPerBox = this.boxRows * this.boxColumns

    range(this.NUM_BOXES).forEach((boxNumber) => {
      this.boxes[boxNumber] = new Box(`Box ${boxNumber + 1}`, pokemonPerBox)
      let boxByteOffset

      if (boxNumber < 6) {
        boxByteOffset = 0x4000 + boxNumber * this.BOX_SIZE
      } else {
        boxByteOffset = 0x6000 + (boxNumber - 6) * this.BOX_SIZE
      }
      for (let monIndex = 0; monIndex < pokemonPerBox; monIndex++) {
        if (this.bytes[boxByteOffset + this.BOX_PKM_OFFSET + monIndex * this.BOX_PKM_SIZE]) {
          try {
            const mon = PK1_JS.fromBytes(
              this.bytes.slice(
                boxByteOffset + this.BOX_PKM_OFFSET + monIndex * this.BOX_PKM_SIZE,
                boxByteOffset + this.BOX_PKM_OFFSET + (monIndex + 1) * this.BOX_PKM_SIZE
              ).buffer
            )

            mon.trainerName = readGameBoyStringFromBytes(
              dataView,
              boxByteOffset + this.BOX_OT_OFFSET + monIndex * TRAINER_NAME_SIZE,
              TRAINER_NAME_SIZE
            )
            mon.nickname = readGameBoyStringFromBytes(
              dataView,
              boxByteOffset + this.BOX_NICKNAME_OFFSET + monIndex * TRAINER_NAME_SIZE,
              TRAINER_NAME_SIZE
            )
            mon.gameOfOrigin = this.origin
            mon.language = Language.English
            this.boxes[boxNumber].boxSlots[monIndex] = mon
          } catch (e) {
            console.error(`G1SAV: ${e}`)
          }
        }
      }
    })
  }
  sid?: number | undefined

  prepareForSaving() {
    const changedBoxes: number[] = unique(this.updatedBoxSlots.map((coords) => coords.box))
    const pokemonPerBox = this.boxRows * this.boxColumns

    changedBoxes.forEach((boxNumber) => {
      let boxByteOffset: number

      if (boxNumber < 6) {
        boxByteOffset = 0x4000 + boxNumber * this.BOX_SIZE
      } else {
        boxByteOffset = 0x6000 + (boxNumber - 6) * this.BOX_SIZE
      }
      const box = this.boxes[boxNumber]
      let numMons = 0

      box.boxSlots.forEach((boxMon) => {
        if (boxMon) {
          // set the mon's dex number in the box
          this.bytes[boxByteOffset + 1 + numMons] = toGen1PokemonIndex(boxMon.nationalDex)
          // set the mon's data in the box
          this.bytes.set(
            new Uint8Array(boxMon.toBytes()),
            boxByteOffset + this.BOX_PKM_OFFSET + numMons * this.BOX_PKM_SIZE
          )
          // set the mon's OT name in the box
          const trainerNameBuffer = utf16StringToGen12(boxMon.trainerName, TRAINER_NAME_SIZE, true)

          this.bytes.set(
            trainerNameBuffer,
            boxByteOffset + this.BOX_OT_OFFSET + numMons * TRAINER_NAME_SIZE
          )
          // set the mon's nickname in the box
          const nicknameBuffer = utf16StringToGen12(boxMon.nickname, TRAINER_NAME_SIZE, true)

          this.bytes.set(
            nicknameBuffer,
            boxByteOffset + this.BOX_NICKNAME_OFFSET + numMons * TRAINER_NAME_SIZE
          )
          numMons++
        }
      })

      this.bytes[boxByteOffset] = numMons
      const remainingSlots = pokemonPerBox - numMons

      if (remainingSlots) {
        // set all mon data to all 0s
        this.bytes.set(
          new Uint8Array(this.BOX_PKM_SIZE * remainingSlots),
          boxByteOffset + this.BOX_PKM_OFFSET + numMons * this.BOX_PKM_SIZE
        )
        // set all OT names to all 0s
        this.bytes.set(
          new Uint8Array(TRAINER_NAME_SIZE * remainingSlots),
          boxByteOffset + this.BOX_OT_OFFSET + numMons * TRAINER_NAME_SIZE
        )
        // set all nicknames to all 0s
        this.bytes.set(
          new Uint8Array(TRAINER_NAME_SIZE * remainingSlots),
          boxByteOffset + this.BOX_NICKNAME_OFFSET + numMons * TRAINER_NAME_SIZE
        )
      }
      // set all dex numbers to 0xFF or add terminator
      this.bytes.set(new Uint8Array(remainingSlots + 1).fill(0xff), boxByteOffset + 1 + numMons)
      let boxChecksumOffset

      if (boxNumber < 6) {
        boxChecksumOffset = 0x5a4d + boxNumber
      } else {
        boxChecksumOffset = 0x7a4d + boxNumber
      }
      const boxChecksum =
        xorChecksum8BitLe(this.bytes, boxByteOffset, boxByteOffset + this.BOX_SIZE) ^ 0xff

      this.bytes[boxChecksumOffset] = boxChecksum
      if (boxNumber === this.currentPCBox) {
        this.bytes.set(
          this.bytes.slice(boxByteOffset, boxByteOffset + this.BOX_SIZE),
          this.CURRENT_BOX_DATA_OFFSET
        )
      }
    })
    const bank2Checksum = xorChecksum8BitLe(this.bytes, 0x4000, 0x5a4c) ^ 0xff

    this.bytes[0x5a4c] = bank2Checksum
    const bank3Checksum = xorChecksum8BitLe(this.bytes, 0x6000, 0x7a4c) ^ 0xff

    this.bytes[0x7a4c] = bank3Checksum
    const wholeSaveChecksum = xorChecksum8BitLe(this.bytes, 0x2598, 0x3521) ^ 0xff

    this.bytes[0x3523] = wholeSaveChecksum
  }

  convertOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PK1_JS> {
    return PK1_JS.fromOhpkm(ohpkm, strategy)
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    if (extraFormIndex !== undefined) return false
    return nationalDex <= NationalDex.Mew && formNumber === 0
  }

  supportsItem(itemIndex: number) {
    return ItemGen1.fromModern(itemIndex) !== undefined
  }
  static saveTypeAbbreviation = 'RBY (Int)'
  static saveTypeName = 'Pokémon Red/Blue/Yellow (INT)'
  static saveTypeID = 'G1SAV'

  static fileIsSave(bytes: Uint8Array): boolean {
    // Gen 1 and Gen 2 saves are the same size, so assume it's Gen 2 if the Gen 2 checksums are valid
    if (areCrystalInternationalChecksumsValid(bytes) || areGoldSilverChecksumsValid(bytes)) {
      return false
    }
    // Japanese Gen 1/2 saves are also the same size but have their own layouts
    if (
      looksLikeGen1JapanSave(bytes) ||
      areGen2JapanCrystalChecksumsValid(bytes) ||
      areGen2JapanGoldSilverChecksumsValid(bytes)
    ) {
      return false
    }
    const decodedFirst64 = new TextDecoder('utf-8').decode(bytes.slice(0, 64))

    if (decodedFirst64.includes('Metroid') || decodedFirst64.includes('ZeroMission')) {
      // lol
      return false
    }
    return bytes.length === SAVE_SIZE_BYTES
  }

  static includesOrigin(origin: OriginGame) {
    return origin >= OriginGame.Red && origin <= OriginGame.Yellow
  }

  get trainerGender() {
    return BinaryGender.Male
  }

  getMonAt(boxNum: number, boxSlot: number) {
    const box = this.boxes[boxNum]
    if (!box) return undefined
    return box.boxSlots[boxSlot]
  }

  setMonAt(boxNum: number, boxSlot: number, mon: Option<PK1_JS>): void {
    const box = this.boxes[boxNum]
    if (!box) return
    box.boxSlots[boxSlot] = mon
  }
}

function areGoldSilverChecksumsValid(bytes: Uint8Array) {
  const checksum1 = getGoldSilverInternationalChecksum1(bytes)

  if (checksum1 !== bytes[0x2d69]) {
    return false
  }
  const checksum2 = getGoldSilverInternationalChecksum2(bytes)

  return checksum2 === bytes[0x7e6d]
}

function getGoldSilverInternationalChecksum1(bytes: Uint8Array) {
  return xorChecksum8BitLe(bytes, 0x2009, 0x2d68)
}

function getGoldSilverInternationalChecksum2(bytes: Uint8Array) {
  let checksum = 0

  checksum += xorChecksum8BitLe(bytes, 0x15c7, 0x17ec)
  checksum += xorChecksum8BitLe(bytes, 0x3d96, 0x3f3f)
  checksum += xorChecksum8BitLe(bytes, 0x0c6b, 0x10e7)
  checksum += xorChecksum8BitLe(bytes, 0x7e39, 0x7e6c)
  checksum += xorChecksum8BitLe(bytes, 0x10e8, 0x15c6)
  return checksum & 0xff
}

function getCrystalInternationalChecksum1(bytes: Uint8Array) {
  return xorChecksum8BitLe(bytes, 0x2009, 0x2b82)
}

function getCrystalInternationalChecksum2(bytes: Uint8Array) {
  return xorChecksum8BitLe(bytes, 0x1209, 0x1d82)
}

function areCrystalInternationalChecksumsValid(bytes: Uint8Array) {
  const checksum1 = getCrystalInternationalChecksum1(bytes)

  if (checksum1 !== bytes[0x2d0d]) {
    return false
  }
  const checksum2 = getCrystalInternationalChecksum2(bytes)

  return checksum2 === bytes[0x1f0d]
}
