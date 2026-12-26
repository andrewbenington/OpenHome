import PK6 from '@openhome-core/pkm/PK6'
import { Item } from '@openhome-core/resources/consts/Items'
import { ORAS_TRANSFER_RESTRICTIONS } from '@openhome-core/resources/consts/TransferRestrictions'
import { ConvertStrategy, ExtraFormIndex, Gen6SaveRust, OriginGame, Pk6Wasm } from '@pkm-rs/pkg'
import { OHPKM } from '../pkm/OHPKM'
import { Result } from '../util/functional'
import { BoxAndSlot, WasmOfficialSave } from './interfaces'
import { SaveFileParameters } from './types'
import { PathData } from './util/path'
import { isRestricted } from './util/TransferRestrictions'

export class Gen6Save extends WasmOfficialSave<Pk6Wasm, PK6, Gen6SaveRust> {
  WASM_SAVE_CLASS = Gen6SaveRust

  static pkmType = PK6
  static saveTypeAbbreviation = 'XY/ORAS'
  static saveTypeID = 'XY/ORAS'

  filePath: PathData
  fileCreated?: Date

  money: number = 0 // TODO: Gen 6 money

  invalid = false
  tooEarlyToOpen = false

  updatedBoxSlots: BoxAndSlot[] = []

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super(Gen6SaveRust.fromBytes(bytes))
    this.filePath = params.path
  }

  static fileIsSave(bytes: Uint8Array): boolean {
    return Gen6SaveRust.fileIsSave(bytes)
  }

  static saveTypeName: string = 'Pokémon X/Y/Omega Ruby/Alpha Sapphire'

  static includesOrigin(origin: OriginGame) {
    return Gen6SaveRust.includesOrigin(origin)
  }

  convertOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Result<PK6> {
    return PK6.fromOhpkm(ohpkm, strategy)
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    return !isRestricted(ORAS_TRANSFER_RESTRICTIONS, nationalDex, formNumber, extraFormIndex)
  }

  supportsItem(itemIndex: number) {
    return itemIndex <= Item.FairyMemory
  }

  monFromWasm(wasmMon: Pk6Wasm): PK6 {
    return PK6.fromWasm(wasmMon)
  }
}
