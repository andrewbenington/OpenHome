import { PluginPKMInterface } from '@openhome-core/pkm/interfaces'
import { PluginIdentifier } from '@openhome-core/tauri/spectaCommands'
import {
  bytesToUint16LittleEndian,
  bytesToUint32LittleEndian,
  uint16ToBytesLittleEndian,
  uint32ToBytesLittleEndian,
} from '@openhome-core/util/byteLogic'
import { $R, Option, R, Result } from '@openhome-core/util/functional'
import { BinaryGender, Gen3Strings, Language, OriginGame } from '@pkm-rs/pkg'
import { Box, BoxAndSlot, PluginSAV } from '../interfaces'
import { LookupType, SaveFileParameters } from '../types'
import { PathData } from '../util/path'

export const SAVE_SIZES_BYTES = [0x20000, 0x20010]
const PK3RR_SIZE = 58

const BOX_SLOTS = 30
const INITIAL_BOX_COUNT = 14
const PC_OFFSET = 4
const SECTION_SIZE = 0x0ff0

class G3CFRUSector {
  data: Uint8Array
  sectionID: number
  checksum: number
  signature: number
  saveIndex: number

  constructor(bytes: Uint8Array, index: number) {
    this.data = bytes.slice(index * 0x1000, index * 0x1000 + 4080)
    this.sectionID = bytesToUint16LittleEndian(bytes, index * 0x1000 + 0xff4)
    this.checksum = bytesToUint16LittleEndian(bytes, index * 0x1000 + 0xff6)
    this.signature = bytesToUint32LittleEndian(bytes, index * 0x1000 + 0xff8)
    this.saveIndex = bytesToUint32LittleEndian(bytes, index * 0x1000 + 0xffc)
  }

  writeToBuffer(bytes: Uint8Array, thisIndex: number, firstIndex: number) {
    this.refreshChecksum()
    const index = (thisIndex + 14 - firstIndex) % 14

    bytes.set(this.data, index * 0x1000)
    bytes.set(uint16ToBytesLittleEndian(this.sectionID), index * 0x1000 + 0xff4)
    bytes.set(uint16ToBytesLittleEndian(this.checksum), index * 0x1000 + 0xff6)
    bytes.set(uint32ToBytesLittleEndian(this.signature), index * 0x1000 + 0xff8)
    bytes.set(uint32ToBytesLittleEndian(this.saveIndex), index * 0x1000 + 0xffc)
  }

  refreshChecksum() {
    let checksum = 0
    let byteLength = 0xff0

    if (this.sectionID === 0) {
      byteLength = 3884
    } else if (this.sectionID === 13) {
      byteLength = 2000
    }
    for (let i = 0; i < byteLength; i += 4) {
      checksum += bytesToUint32LittleEndian(this.data, i)
      checksum = checksum & 0xffffffff
    }
    this.checksum = ((checksum & 0xffff) + ((checksum >> 16) & 0xffff)) & 0xffff
  }
}

class G3CFRUSaveBackup<T extends PluginPKMInterface> {
  origin = OriginGame.FireRed
  bytes: Uint8Array
  saveIndex: number = 0
  isFirstSave: boolean = false
  money: number = -1
  name: string = ''
  tid: number = 0
  sid: number = 0
  trainerGender: BinaryGender
  sectors: G3CFRUSector[]
  pcDataContiguous: Uint8Array
  currentPCBox: number
  boxesWithResults: Box<Result<Option<T>>>[]
  boxNames: string[]
  firstSectorIndex: number = 0
  boxOffsets: number[] = []

  PkmClass: new (bytes: ArrayBuffer) => T

  constructor(bytes: Uint8Array, PkmClass: new (bytes: ArrayBuffer) => T, boxCount: number) {
    this.PkmClass = PkmClass
    this.bytes = bytes
    this.saveIndex = bytesToUint32LittleEndian(bytes, 0xffc)
    this.money = bytesToUint32LittleEndian(bytes, 0x290) ^ this.securityKey
    this.sectors = []
    for (let i = 0; i < 14; i++) {
      this.sectors.push(new G3CFRUSector(bytes, i))
      this.firstSectorIndex = this.sectors[0].sectionID
    }
    this.sectors.sort((sector1, sector2) => sector1.sectionID - sector2.sectionID)

    this.name = Gen3Strings.decode7Bytes(this.sectors[0].data.slice(0, 7), 'Int')
    this.tid = bytesToUint16LittleEndian(this.sectors[0].data, 0x0a)
    this.sid = bytesToUint16LittleEndian(this.sectors[0].data, 0x0c)
    this.trainerGender = this.sectors[0].data[0x08] ? BinaryGender.Female : BinaryGender.Male

    const nBytes: number = boxCount * PK3RR_SIZE * 30
    const nMons: number = boxCount * 30
    const fullSectionsUsed: number = Math.floor(nBytes / 4080)
    const leftoverBytes: number = nBytes % 4080

    // Concatenate pc data from all sectors
    this.pcDataContiguous = new Uint8Array(4080 * fullSectionsUsed + leftoverBytes + 4) // 144 // 24,504
    this.sectors.slice(5, 5 + fullSectionsUsed + 1).forEach((sector, i) => {
      const startOffset = i * 4080
      const length = i < fullSectionsUsed ? 4080 : leftoverBytes + 4

      this.pcDataContiguous.set(sector.data.slice(0, length), startOffset)
    })

    this.currentPCBox = this.pcDataContiguous[0]
    if (this.currentPCBox >= boxCount) {
      this.currentPCBox = 0
    }
    this.boxNames = []
    this.boxesWithResults = Array(boxCount)
    for (let i = 0; i < boxCount; i++) {
      // TODO: More research into where BOX names are located
      this.boxesWithResults[i] = new Box('Box' + (i + 1), BOX_SLOTS)
    }
    for (let i = 0; i < nMons; i++) {
      const box = this.boxesWithResults[Math.floor(i / BOX_SLOTS)]

      const result = R.tryFrom(
        () =>
          new PkmClass(
            this.pcDataContiguous.slice(
              PC_OFFSET + i * PK3RR_SIZE,
              PC_OFFSET + (i + 1) * PK3RR_SIZE
            ).buffer
          )
      )
      box.boxSlots[i % BOX_SLOTS] = $R(result)
        .map((mon) => {
          if (mon.nationalDex === 0 || mon.trainerID === 0) return undefined
          if (mon.trainerID === this.tid) {
            mon.gameOfOrigin = OriginGame.FireRed
          }

          return mon
        })
        .get()
    }

    this.money = bytesToUint32LittleEndian(this.sectors[1].data, 0x290) ^ this.securityKey
  }

  getMonBytes(box: number, boxSlot: number) {
    const offset = (BOX_SLOTS * box + boxSlot) * PK3RR_SIZE
    return this.pcDataContiguous.slice(offset, offset + PK3RR_SIZE)
  }

  getMonAt(boxIndex: number, boxSlot: number) {
    return new this.PkmClass(this.getMonBytes(boxIndex, boxSlot).buffer)
  }

  getBoxName(boxNum: number) {
    return 'Box' + (boxNum + 1)
  }

  get securityKey() {
    return bytesToUint32LittleEndian(this.bytes, 0xf20)
  }
}

export abstract class G3CFRUSAV<T extends PluginPKMInterface> extends PluginSAV<T> {
  static pkmType: any
  pkmTypeClass: any

  // static transferRestrictions = RR_TRANSFER_RESTRICTIONS

  static TRAINER_OFFSET = 0
  static TEAM_ITEMS_OFFSET = SECTION_SIZE * 1
  static PC_OFFSET = SECTION_SIZE * 5

  static lookupType: LookupType = 'gen345'

  primarySave: G3CFRUSaveBackup<T>
  backupSave: G3CFRUSaveBackup<T>
  primarySaveOffset: number

  origin = OriginGame.FireRed
  isPlugin = true as const
  abstract pluginIdentifier: PluginIdentifier

  boxRows = 5
  boxColumns = 6

  filePath: PathData
  fileCreated?: Date

  money: number
  name: string
  tid: number
  sid: number
  displayID: string
  trainerGender: BinaryGender
  language = Language.None

  currentPCBox: number
  boxNames: string[]

  bytes: Uint8Array

  invalid: boolean = false
  tooEarlyToOpen: boolean = false
  updatedBoxSlots: BoxAndSlot[] = []

  constructor(bytes: Uint8Array, params: SaveFileParameters, pkmType: any) {
    super()
    this.pkmTypeClass = pkmType
    this.bytes = bytes
    this.filePath = params.path

    const saveOne = new G3CFRUSaveBackup<T>(bytes.slice(0, 0xe000), pkmType, this.getBoxCount())
    const saveTwo = new G3CFRUSaveBackup<T>(
      bytes.slice(0xe000, 0x1c000),
      pkmType,
      this.getBoxCount()
    )

    if (saveOne.saveIndex > saveTwo.saveIndex) {
      this.primarySave = saveOne
      this.backupSave = saveTwo
      this.primarySaveOffset = 0
    } else {
      this.primarySave = saveTwo
      this.backupSave = saveOne
      this.primarySaveOffset = 0xe000
    }

    this.currentPCBox = this.primarySave.currentPCBox
    this.money = this.primarySave.money
    this.name = this.primarySave.name
    this.tid = this.primarySave.tid
    this.displayID = this.primarySave.tid.toString().padStart(5, '0')
    this.sid = this.primarySave.sid
    this.trainerGender = this.primarySave.trainerGender
    this.currentPCBox = this.primarySave.currentPCBox
    this.boxNames = this.primarySave.boxNames
  }

  pcChecksumOffset?: number | undefined
  pcOffset?: number | undefined
  calculateChecksum?: (() => number) | undefined

  prepareForSaving() {
    this.updatedBoxSlots.forEach(({ box, boxSlot: index }) => {
      const monOffset = BOX_SLOTS * box + index
      const pcBytes = new Uint8Array(PK3RR_SIZE) // Per pokemon bytes

      // Current Mon in loop
      const mon = this.boxes[box].boxSlots[index]

      // mon will be undefined if pokemon was moved from this slot
      //  and the slot was left empty
      const slotMon = this.boxes[box].boxSlots[index]

      if (mon && slotMon) {
        try {
          // If mon is a OHPKM then convert to PK3RR
          const mon: T =
            slotMon instanceof this.pkmTypeClass ? slotMon : new this.pkmTypeClass(slotMon)

          if (mon?.gameOfOrigin && mon?.nationalDex) pcBytes.set(new Uint8Array(mon.toBytes()), 0)
        } catch (e) {
          console.error(e)
        }
      }
      this.primarySave.pcDataContiguous.set(pcBytes, PC_OFFSET + monOffset * PK3RR_SIZE)
    })

    const boxCount = this.getBoxCount()
    const nBytes: number = boxCount * PK3RR_SIZE * BOX_SLOTS
    const fullSectionsUsed: number = Math.floor(nBytes / 4080)

    // Slice pcData into Section Datas.
    // The first 14 boxes of data are stored in the first 6 section of PC data.
    // I am unsure where the rest of the data is stashed (ie: boxes 15-25)
    // So its just easier to only look at the first 6 sections of PC Data.
    // Each section of PC data is 4080 bytes.
    this.primarySave.sectors.slice(5, 5 + fullSectionsUsed + 1).forEach((sector, i) => {
      const pcData = this.primarySave.pcDataContiguous.slice(
        // 4080 times sector offset
        i * SECTION_SIZE,
        // 4080 ahead of that, or 0x450 ahead of that if box 13 zero indexed
        i * SECTION_SIZE + (i + 5 === 13 ? 3964 : 0xff0)
      )

      sector.data.set(pcData)

      sector.writeToBuffer(this.primarySave.bytes, i + 5, this.primarySave.firstSectorIndex)
    })
    this.bytes.set(this.primarySave.bytes, this.primarySaveOffset)
  }

  abstract supportsMon(nationalDex: number, formNumber: number): boolean

  abstract getBoxCount(): number

  static includesOrigin(origin: OriginGame) {
    return origin === OriginGame.FireRed
  }

  static saveTypeAbbreviation = 'Radical Red'
  static saveTypeName = 'Pokémon Radical Red'
  static saveTypeID = 'G3RRSAV'

  getMonAt(boxNum: number, boxSlot: number) {
    return this.boxes.at(boxNum)?.boxSlots.at(boxSlot)
  }

  tryGetMonAt(boxNum: number, boxSlot: number) {
    return this.primarySave.boxesWithResults.at(boxNum)?.boxSlots.at(boxSlot) ?? R.Ok(undefined)
  }

  setMonAt(boxNum: number, boxSlot: number, mon: Option<T>): void {
    const box = this.primarySave.boxesWithResults[boxNum]
    if (!box) return
    box.boxSlots[boxSlot] = R.Ok(mon)
    this.updatedBoxSlots.push({ box: boxNum, boxSlot: boxSlot })
  }

  get boxes() {
    return this.primarySave.boxesWithResults.map((box) =>
      box.map((mon) => (mon ? $R(mon).peekErr(console.error).dropError() : undefined))
    )
  }
}

export const findFirstSectionOffset = (bytes: Uint8Array): number => {
  const SECTION_SIZE = 0x1000
  const SAVE_INDEX_OFFSET = 0xff4

  for (let i = 0; i < INITIAL_BOX_COUNT; i++) {
    const sectionStart = i * SECTION_SIZE
    const saveIndex = bytesToUint16LittleEndian(bytes, sectionStart + SAVE_INDEX_OFFSET)

    if (saveIndex === 0) {
      return sectionStart
    }
  }
  return 0
}
