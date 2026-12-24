import { PK1 } from '@openhome-core/pkm'
import { Item } from '@openhome-core/resources/consts/Items'
import {
  GEN1_TRANSFER_RESTRICTIONS,
  ORAS_TRANSFER_RESTRICTIONS,
} from '@openhome-core/resources/consts/TransferRestrictions'
import {
  ConvertStrategy,
  ExtraFormIndex,
  Gen1SaveIntlRust,
  OriginGame,
  Pk1CompleteWasm,
} from '@pkm-rs/pkg'
import { OHPKM } from '../pkm/OHPKM'
import { Result } from '../util/functional'
import { BoxAndSlot, WasmOfficialSave } from './interfaces'
import { LookupType } from './types'
import { PathData } from './util/path'
import { isRestricted } from './util/TransferRestrictions'

export class Gen1IntlSave extends WasmOfficialSave<Pk1CompleteWasm, PK1, Gen1SaveIntlRust> {
  WASM_SAVE_CLASS = Gen1SaveIntlRust

  static pkmType = PK1
  static saveTypeAbbreviation = 'RBY INTL'
  static saveTypeID = 'RBY INTL'
  static transferRestrictions = GEN1_TRANSFER_RESTRICTIONS
  static lookupType: LookupType = 'gen12'

  filePath: PathData
  fileCreated?: Date

  invalid = false
  tooEarlyToOpen = false

  updatedBoxSlots: BoxAndSlot[] = []

  constructor(path: PathData, bytes: Uint8Array) {
    super(Gen1SaveIntlRust.fromBytes(bytes))
    this.filePath = path
    if (path.name.toLowerCase().includes('blue')) {
      this.inner.gameOfOrigin = OriginGame.BlueGreen
    }
  }

  static fileIsSave(bytes: Uint8Array): boolean {
    return Gen1SaveIntlRust.fileIsSave(bytes)
  }

  static saveTypeName: string = 'Pokémon Red/Blue/Yellow (INTL)'

  static includesOrigin(origin: OriginGame) {
    return Gen1SaveIntlRust.includesOrigin(origin)
  }

  convertOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Result<PK1> {
    return PK1.fromOhpkm(ohpkm, strategy)
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    return !isRestricted(ORAS_TRANSFER_RESTRICTIONS, nationalDex, formNumber, extraFormIndex)
  }

  supportsItem(itemIndex: number) {
    return itemIndex <= Item.FairyMemory
  }

  monFromWasm(wasmMon: Pk1CompleteWasm): PK1 {
    return PK1.fromWasm(wasmMon)
  }
}
