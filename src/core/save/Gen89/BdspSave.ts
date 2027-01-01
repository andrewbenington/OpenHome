import { PB8 } from '@openhome-core/pkm'
import { Item } from '@openhome-core/resources/consts/Items'
import { BDSP_TRANSFER_RESTRICTIONS } from '@openhome-core/resources/consts/TransferRestrictions'
import { isRestricted } from '@openhome-core/save/util/TransferRestrictions'
import { Errorable } from '@openhome-core/util/functional'
import { BdspSaveRust, ConvertStrategy, ExtraFormIndex, OriginGame, Pb8Wasm } from '@pkm-rs/pkg'
import { OHPKM } from '../../pkm/OHPKM'
import { BoxAndSlot, WasmOfficialSave } from '../interfaces'
import { SaveFileParameters } from '../types'
import { PathData } from '../util/path'

export abstract class BdspSave extends WasmOfficialSave<Pb8Wasm, PB8, BdspSaveRust> {
  WASM_SAVE_CLASS = BdspSaveRust

  static boxSizeBytes = PB8.getBoxSize() * 30
  static pkmType = PB8
  static saveTypeAbbreviation = 'BDSP'
  static saveTypeName = 'Pokémon Brilliant Diamond/Shining Pearl'
  static saveTypeID = 'BDSPSAV'

  filePath: PathData
  fileCreated?: Date

  money: number = 0 // TODO: BDSP money

  invalid = false
  tooEarlyToOpen = false

  updatedBoxSlots: BoxAndSlot[] = []

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super(BdspSaveRust.fromBytes(bytes))
    this.filePath = params.path
  }

  convertOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PB8> {
    return PB8.fromOhpkm(ohpkm, strategy)
  }

  monConstructor(buffer: ArrayBuffer, encrypted: boolean): PB8 {
    return PB8.fromBytes(buffer, { encrypted })
  }

  isEmptySlot(bytes: ArrayBuffer): boolean {
    return Pb8Wasm.isEmptySlot(new Uint8Array(bytes))
  }

  monFromWasm(wasmMon: Pb8Wasm): PB8 {
    return PB8.fromWasm(wasmMon)
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    return !isRestricted(BDSP_TRANSFER_RESTRICTIONS, nationalDex, formNumber, extraFormIndex)
  }

  supportsItem(itemIndex: number) {
    return itemIndex <= Item.DsSounds
  }

  getDisplayData() {
    return { ...this.inner.getDisplayData() }
  }

  static fileIsSave(bytes: Uint8Array): boolean {
    return BdspSaveRust.fileIsSave(bytes)
  }

  static includesOrigin(origin: OriginGame) {
    return BdspSaveRust.includesOrigin(origin)
  }
}
