import { PA8 } from '@openhome-core/pkm'
import { LA_TRANSFER_RESTRICTIONS } from '@openhome-core/resources/consts/TransferRestrictions'
import { isRestricted } from '@openhome-core/save/util/TransferRestrictions'
import { Errorable } from '@openhome-core/util/functional'
import { utf16BytesToString } from '@openhome-core/util/stringConversion'
import {
  BinaryGender,
  Block,
  BlockType,
  ConvertStrategy,
  ExtraFormIndex,
  Languages,
  ObjectBlock,
  OriginGame,
} from '@pkm-rs/pkg'
import { OHPKM } from '../../pkm/OHPKM'
import { BlockDataFor, blockIsType, SwishCrypto } from '../encryption/SwishCrypto/SwishCrypto'
import { SaveFileParameters } from '../types'
import { BoxNamesBlock } from './BoxNamesBlock'
import { G89BlockName, Gen8Gen9Save } from './Gen8Gen9Save'

export type LA_SAVE_REVISION = 'Base' | 'Daybreak'

const LA_PASTURE_COUNT = 32
const SAVE_SIZE_MIN = 0x136c00
const SAVE_SIZE_MAX = 0x13ae00

export class LegendsArceusSave extends Gen8Gen9Save<PA8> {
  static boxSizeBytes = PA8.getBoxSize() * 30
  static pkmType = PA8
  static saveTypeAbbreviation = 'LA'
  static saveTypeName = 'Pokémon Legends Arceus'
  static saveTypeID = 'LASAV'

  myStatusBlock: MyStatusBlock
  origin = OriginGame.LegendsArceus

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super(bytes, params)

    this.boxes.forEach((box, i) => {
      if (!box.name) {
        box.name = `Pasture ${i + 1}`
      }
    })

    this.myStatusBlock = new MyStatusBlock(this.getBlockDataMust('MyStatus', 'Object').Object)
    this.name = this.myStatusBlock.getName()
    this.tid = this.myStatusBlock.getTID()
    this.sid = this.myStatusBlock.getSID()
    this.displayID = this.myStatusBlock.getFullID().toString().slice(-6).padStart(6, '0')
  }

  get language() {
    return this.myStatusBlock.getLanguage()
  }

  convertOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PA8> {
    return PA8.fromOhpkm(ohpkm, strategy)
  }

  getBoxCount(): number {
    return LA_PASTURE_COUNT
  }

  monConstructor(bytes: ArrayBuffer, encrypted: boolean): PA8 {
    return new PA8(bytes, { encrypted })
  }

  getBlockKey(blockName: G89BlockName | keyof typeof BlockKeys): number {
    return BlockKeys[blockName]
  }

  getBlock(blockName: G89BlockName | keyof typeof BlockKeys): Block | undefined {
    const key = this.getBlockKey(blockName)

    return this.scBlocks.find((b) => b.key === key)
  }

  getBlockDataMust<T extends BlockType>(
    blockName: G89BlockName | keyof typeof BlockKeys,
    type: T
  ): BlockDataFor<T> {
    const block = this.getBlock(blockName)

    if (!block) {
      throw Error(`Missing block ${blockName}`)
    }
    if (!blockIsType(block, type)) {
      throw Error(
        `Block ${blockName} has data ${JSON.stringify(block.data)}(expected ${JSON.stringify(type)})`
      )
    }
    return block.data
  }

  getBoxNamesBlock = () => new BoxNamesBlock(this.getBlockDataMust('BoxLayout', 'Array').Array)

  getMonBoxSizeBytes(): number {
    return 360
  }

  getBoxSizeBytes(): number {
    return LegendsArceusSave.boxSizeBytes
  }

  getBoxSlotGapBytes(): number {
    return 0
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    return !isRestricted(LA_TRANSFER_RESTRICTIONS, nationalDex, formNumber, extraFormIndex)
  }

  supportsItem(_itemIndex: number) {
    // max supported item is Legend Plate if future functionality allows for direcly
    // adding to the game's satchel, but for now this will always return false because
    // there are no held Items

    // return itemIndex <= Item.LegendPlate
    return false
  }

  getOrigin() {
    return OriginGame.LegendsArceus
  }

  getSaveRevision(): LA_SAVE_REVISION {
    return this.getBlock('Daybreak') ? 'Daybreak' : 'Base'
  }

  getDisplayData() {
    return {
      'Save Version': this.getSaveRevision(),
      'Player Character': this.myStatusBlock.getGender() ? 'Akari' : 'Rei',
      Language: Languages.displayFromByte(this.myStatusBlock.getLanguage()),
    }
  }

  static fileIsSave(bytes: Uint8Array): boolean {
    if (bytes.length < SAVE_SIZE_MIN || bytes.length > SAVE_SIZE_MAX) {
      return false
    }

    return SwishCrypto.getIsHashValid(bytes)
  }

  static includesOrigin(origin: OriginGame) {
    return origin === OriginGame.LegendsArceus
  }

  get trainerGender() {
    return this.myStatusBlock.getGender() ? BinaryGender.Female : BinaryGender.Male
  }
}

const BlockKeys = {
  BoxLayout: 0x19722c89,
  Box: 0x47e1ceab,
  MyStatus: 0xf25c070e,
  CurrentBox: 0x017c3cbb,
  Daybreak: 0x8184efb4,
}

class MyStatusBlock {
  dataView: DataView<ArrayBuffer>

  constructor(scBlock: ObjectBlock) {
    this.dataView = new DataView(scBlock.bytes.buffer)
  }

  public getName(): string {
    return utf16BytesToString(this.dataView.buffer, 0x20, 24)
  }
  public getFullID(): number {
    return this.dataView.getUint32(0x10, true)
  }
  public getTID(): number {
    return this.dataView.getUint16(0x10, true)
  }
  public getSID(): number {
    return this.dataView.getUint16(0x12, true)
  }
  public getGender(): boolean {
    return !!(this.dataView.getUint8(0x15) & 1)
  }
  public getLanguage(): number {
    const stored = this.dataView.getUint8(0x17)
    return stored >= 6 ? stored - 1 : stored
  }
}
