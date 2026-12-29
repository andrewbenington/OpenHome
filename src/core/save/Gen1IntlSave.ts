import { PK1 } from '@openhome-core/pkm'
import { GEN1_TRANSFER_RESTRICTIONS } from '@openhome-core/resources/consts/TransferRestrictions'
import {
  ConvertStrategy,
  ExtraFormIndex,
  Gen1SaveIntlRust,
  ItemGen1,
  OriginGame,
  Pk1CompleteWasm,
} from '@pkm-rs/pkg'
import { OHPKM } from '../pkm/OHPKM'
import { Result } from '../util/functional'
import { BoxAndSlot, WasmOfficialSave } from './interfaces'
import { LookupType, SaveFileParameters } from './types'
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

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super(Gen1SaveIntlRust.fromBytes(bytes, params.game, params.language))
    this.filePath = params.path
    if (params.path.name.toLowerCase().includes('blue')) {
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
    return !isRestricted(GEN1_TRANSFER_RESTRICTIONS, nationalDex, formNumber, extraFormIndex)
  }

  supportsItem(itemIndex: number) {
    return ItemGen1.fromModern(itemIndex) !== undefined
  }

  monFromWasm(wasmMon: Pk1CompleteWasm): PK1 {
    return PK1.fromWasm(wasmMon)
  }
}
