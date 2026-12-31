import { PK2 } from '@openhome-core/pkm'
import { UNOWN_EXCLAMATION } from '@openhome-core/resources/consts/Forms'
import { NationalDex } from '@openhome-core/resources/consts/NationalDex'
import { GEN2_TRANSFER_RESTRICTIONS } from '@openhome-core/resources/consts/TransferRestrictions'
import { xorChecksum8BitLe } from '@openhome-core/util/byteLogic'
import { Errorable, Option, unique } from '@openhome-core/util/functional'
import {
  readGameBoyStringFromBytes,
  utf16StringToGen12,
} from '@openhome-core/util/stringConversion'
import {
  BinaryGender,
  ConvertStrategy,
  ExtraFormIndex,
  ItemGen2,
  Language,
  OriginGame,
} from '@pkm-rs/pkg'
import { OHPKM } from '../pkm/OHPKM'
import { Box, BoxAndSlot, OfficialSAV } from './interfaces'
import { LookupType, SaveFileParameters } from './types'
import { EMPTY_SAVE_PARAMS, PathData } from './util/path'

const CURRENT_BOX_OFFSET_GS_INTL = 0x2724
const CURRENT_BOX_OFFSET_C_INTL = 0x2700
const MIN_SAVE_SIZE_BYTES = 0x8000
const TRAINER_NAME_SIZE = 11

export class G2SAV extends OfficialSAV<PK2> {
  static pkmType = PK2
  boxOffsets: number[]

  static transferRestrictions = GEN2_TRANSFER_RESTRICTIONS
  static lookupType: LookupType = 'gen12'

  origin: OriginGame = OriginGame.Gold
  isPlugin = false as const

  boxRows = 4
  boxColumns = 5

  filePath: PathData
  fileCreated?: Date

  money: number = 0 // TODO: set money for gen 2 saves
  name: string
  tid: number
  sid?: number | undefined
  displayID: string
  language = Language.None

  currentPCBox: number
  boxes: Array<Box<PK2>>

  bytes: Uint8Array

  invalid: boolean = false
  tooEarlyToOpen: boolean = false

  updatedBoxSlots: BoxAndSlot[] = []

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super()
    this.bytes = bytes
    const dataView = new DataView(this.bytes.buffer)

    this.filePath = params.path
    this.tid = dataView.getUint16(0x2009)
    this.displayID = this.tid.toString().padStart(5, '0')
    this.name = readGameBoyStringFromBytes(dataView, 0x200b, TRAINER_NAME_SIZE)
    this.boxOffsets = [
      0x4000, 0x4450, 0x48a0, 0x4cf0, 0x5140, 0x5590, 0x59e0, 0x6000, 0x6450, 0x68a0, 0x6cf0,
      0x7140, 0x7590, 0x79e0,
    ]
    this.boxes = []
    if (this.areGoldSilverChecksumsValid()) {
      // hacky but unavoidable
      if (this.filePath.name.toUpperCase().includes('SILVER')) {
        this.origin = OriginGame.Silver
      } else {
        this.origin = OriginGame.Gold
      }
    } else if (this.areCrystalInternationalChecksumsValid()) {
      this.origin = OriginGame.Crystal
    }

    this.currentPCBox =
      this.origin === OriginGame.Crystal
        ? this.bytes[CURRENT_BOX_OFFSET_C_INTL]
        : this.bytes[CURRENT_BOX_OFFSET_GS_INTL]

    this.boxes = Array(this.boxOffsets.length)

    const pokemonPerBox = this.boxRows * this.boxColumns

    this.boxOffsets.forEach((offset, boxNumber) => {
      const monCount = bytes[offset]

      this.boxes[boxNumber] = new Box(`Box ${boxNumber + 1}`, pokemonPerBox)
      for (let monIndex = 0; monIndex < monCount; monIndex++) {
        const mon = PK2.fromBytes(
          this.bytes.slice(
            offset + 1 + pokemonPerBox + 1 + monIndex * 0x20,
            offset + 1 + pokemonPerBox + 1 + (monIndex + 1) * 0x20
          ).buffer
        )

        mon.trainerName = readGameBoyStringFromBytes(
          dataView,
          offset + 1 + pokemonPerBox + 1 + pokemonPerBox * 0x20 + monIndex * TRAINER_NAME_SIZE,
          TRAINER_NAME_SIZE
        )
        mon.nickname = readGameBoyStringFromBytes(
          dataView,
          offset +
            1 +
            pokemonPerBox +
            1 +
            pokemonPerBox * 0x20 +
            pokemonPerBox * TRAINER_NAME_SIZE +
            monIndex * TRAINER_NAME_SIZE,
          TRAINER_NAME_SIZE
        )
        mon.gameOfOrigin = mon.metLevel ? OriginGame.Crystal : this.origin
        mon.language = Language.English
        this.boxes[boxNumber].boxSlots[monIndex] = mon
      }
    })
  }

  prepareForSaving() {
    const changedBoxes = unique(this.updatedBoxSlots.map((coords) => coords.box))
    const pokemonPerBox = this.boxRows * this.boxColumns

    changedBoxes.forEach((boxNumber) => {
      const boxByteOffset = this.boxOffsets[boxNumber]
      const box = this.boxes[boxNumber]
      // functions as an index, to skip empty slots
      let numMons = 0

      box.boxSlots.forEach((boxMon) => {
        if (boxMon) {
          // set the mon's dex number in the box (separate location)
          this.bytes[boxByteOffset + 1 + numMons] = boxMon.nationalDex
          // set the mon's data in the box
          this.bytes.set(
            new Uint8Array(boxMon.toBytes().slice(0, 32)),
            boxByteOffset + 1 + pokemonPerBox + 1 + numMons * 0x20
          )
          // set the mon's OT name in the box
          const trainerNameBuffer = utf16StringToGen12(boxMon.trainerName, TRAINER_NAME_SIZE, true)

          this.bytes.set(
            trainerNameBuffer,
            boxByteOffset +
              1 +
              pokemonPerBox +
              1 +
              pokemonPerBox * 0x20 +
              numMons * TRAINER_NAME_SIZE
          )
          // set the mon's nickname in the box
          const nicknameBuffer = utf16StringToGen12(boxMon.nickname, TRAINER_NAME_SIZE, true)

          this.bytes.set(
            nicknameBuffer,
            boxByteOffset +
              1 +
              pokemonPerBox +
              1 +
              pokemonPerBox * 0x20 +
              pokemonPerBox * TRAINER_NAME_SIZE +
              numMons * TRAINER_NAME_SIZE
          )
          numMons++
        }
      })
      this.bytes[boxByteOffset] = numMons
      const remainingSlots = pokemonPerBox - numMons

      if (remainingSlots) {
        // set all dex numbers to 0
        this.bytes.set(new Uint8Array(remainingSlots + 1), boxByteOffset + 1 + numMons)
        // set all mon data to all 0s
        this.bytes.set(
          new Uint8Array(0x20 * remainingSlots),
          boxByteOffset + 1 + pokemonPerBox + 1 + numMons * 0x20
        )
        // set all OT names to all 0s
        this.bytes.set(
          new Uint8Array(TRAINER_NAME_SIZE * remainingSlots),
          boxByteOffset + 1 + pokemonPerBox + 1 + pokemonPerBox * 0x20 + numMons * TRAINER_NAME_SIZE
        )
        // set all nicknames to all 0s
        this.bytes.set(
          new Uint8Array(TRAINER_NAME_SIZE * remainingSlots),
          boxByteOffset +
            1 +
            pokemonPerBox +
            1 +
            pokemonPerBox * 0x20 +
            pokemonPerBox * TRAINER_NAME_SIZE +
            numMons * TRAINER_NAME_SIZE
        )
      }
      // add terminator
      this.bytes[boxByteOffset + 1 + numMons] = 0xff
    })
    switch (this.origin) {
      case OriginGame.Gold:
      case OriginGame.Silver:
        this.bytes[0x2d69] = this.getGoldSilverInternationalChecksum1()
        this.bytes[0x7e6d] = this.getGoldSilverInternationalChecksum2()
        break
      case OriginGame.Crystal:
        this.bytes.set(this.bytes.slice(0x2009, 0x2b82), 0x1209)
        this.bytes[0x2d0d] = this.getCrystalInternationalChecksum1()
        this.bytes[0x1f0d] = this.getCrystalInternationalChecksum2()
        break
    }
  }

  convertOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PK2> {
    return PK2.fromOhpkm(ohpkm, strategy)
  }

  areGoldSilverChecksumsValid() {
    const checksum1 = this.getGoldSilverInternationalChecksum1()

    if (checksum1 !== this.bytes[0x2d69]) {
      return false
    }
    const checksum2 = this.getGoldSilverInternationalChecksum2()

    if (checksum1 === 0 && checksum2 === 0) return false

    return checksum2 === this.bytes[0x7e6d]
  }

  getGoldSilverInternationalChecksum1() {
    return xorChecksum8BitLe(this.bytes, 0x2009, 0x2d68)
  }

  getGoldSilverInternationalChecksum2() {
    let checksum = 0

    checksum += xorChecksum8BitLe(this.bytes, 0x15c7, 0x17ec)
    checksum += xorChecksum8BitLe(this.bytes, 0x3d96, 0x3f3f)
    checksum += xorChecksum8BitLe(this.bytes, 0x0c6b, 0x10e7)
    checksum += xorChecksum8BitLe(this.bytes, 0x7e39, 0x7e6c)
    checksum += xorChecksum8BitLe(this.bytes, 0x10e8, 0x15c6)
    return checksum & 0xff
  }

  getCrystalInternationalChecksum1() {
    return xorChecksum8BitLe(this.bytes, 0x2009, 0x2b82)
  }

  getCrystalInternationalChecksum2() {
    return xorChecksum8BitLe(this.bytes, 0x1209, 0x1d82)
  }

  areCrystalInternationalChecksumsValid() {
    const checksum1 = this.getCrystalInternationalChecksum1()

    if (checksum1 !== this.bytes[0x2d0d]) {
      return false
    }
    const checksum2 = this.getCrystalInternationalChecksum2()

    if (checksum1 === 0 && checksum2 === 0) return false

    return checksum2 === this.bytes[0x1f0d]
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    if (extraFormIndex !== undefined) return false
    return (
      (nationalDex <= NationalDex.Celebi && formNumber === 0) ||
      (nationalDex === NationalDex.Unown && formNumber < UNOWN_EXCLAMATION)
    )
  }

  supportsItem(itemIndex: number) {
    return ItemGen2.fromModern(itemIndex) !== undefined
  }

  static saveTypeAbbreviation = 'GSC (Int)'
  static saveTypeName = 'Pokémon Gold/Silver/Crystal (INT)'
  static saveTypeID = 'G2SAV'

  static fileIsSave(bytes: Uint8Array): boolean {
    if (bytes.length < MIN_SAVE_SIZE_BYTES) {
      return false
    }
    try {
      const g2Save = new G2SAV(bytes, EMPTY_SAVE_PARAMS)

      return g2Save.areCrystalInternationalChecksumsValid() || g2Save.areGoldSilverChecksumsValid()
    } catch {
      return false
    }
  }

  static includesOrigin(origin: OriginGame) {
    return origin >= OriginGame.Gold && origin <= OriginGame.Crystal
  }

  get trainerGender() {
    return this.origin === OriginGame.Crystal && this.bytes[0x3e3d]
      ? BinaryGender.Female
      : BinaryGender.Male
  }

  getMonAt(boxNum: number, boxSlot: number) {
    const box = this.boxes[boxNum]
    if (!box) return undefined
    return box.boxSlots[boxSlot]
  }

  setMonAt(boxNum: number, boxSlot: number, mon: Option<PK2>): void {
    const box = this.boxes[boxNum]
    if (!box) return
    box.boxSlots[boxSlot] = mon
  }
}
