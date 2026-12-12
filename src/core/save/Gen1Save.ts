import PK6 from '@openhome-core/pkm/PK6'
import { Item } from '@openhome-core/resources/consts/Items'
import { ORAS_TRANSFER_RESTRICTIONS } from '@openhome-core/resources/consts/TransferRestrictions'
import {
  ConvertStrategy,
  ExtraFormIndex,
  Gen1SaveIntlRust,
  Language,
  OriginGame,
  Pk6Wasm,
} from '@pkm-rs/pkg'
import { OHPKM } from '../pkm/OHPKM'
import { Result } from '../util/functional'
import { BoxAndSlot, WasmOfficialSave } from './interfaces'
import { PathData } from './util/path'
import { isRestricted } from './util/TransferRestrictions'

export class Gen1Save extends WasmOfficialSave<Pk6Wasm, PK6, Gen1SaveIntlRust> {
  WASM_SAVE_CLASS = Gen1SaveIntlRust

  static pkmType = PK6
  static saveTypeAbbreviation = 'RBY INTL'
  static saveTypeID = 'RBY INTL'

  filePath: PathData
  fileCreated?: Date

  invalid = false
  tooEarlyToOpen = false

  updatedBoxSlots: BoxAndSlot[] = []

  constructor(path: PathData, bytes: Uint8Array, language: Language) {
    super(Gen1SaveIntlRust.fromBytes(bytes))
    this.filePath = path
  }

  static fileIsSave(bytes: Uint8Array): boolean {
    return Gen1SaveIntlRust.fileIsSave(bytes)
  }

  static saveTypeName: string = 'Pokémon Red/Blue/Yellow (INTL)'

  static includesOrigin(origin: OriginGame) {
    return Gen1SaveIntlRust.includesOrigin(origin)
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
