import PK7 from '@openhome-core/pkm/PK7'
import { Item } from '@openhome-core/resources/consts/Items'
import { USUM_TRANSFER_RESTRICTIONS } from '@openhome-core/resources/consts/TransferRestrictions'
import { ItemTransferDatabase } from '@openhome-ui/items/types'
import {
  ConvertStrategy,
  ExtraFormIndex,
  Gen7AlolaSaveRust,
  Gen7ItemStorage,
  ItemDataTs,
  OriginGame,
  Pk7Wasm,
} from '@pkm-rs/pkg'
import { OHPKM } from '../pkm/OHPKM'
import { Result } from '../util/functional'
import { BoxAndSlot, WasmOfficialSave } from './interfaces'
import { SaveFileParameters } from './types'
import { PathData } from './util/path'
import { isRestricted } from './util/TransferRestrictions'

export class Gen7AlolaSave extends WasmOfficialSave<Pk7Wasm, PK7, Gen7AlolaSaveRust> {
  WASM_SAVE_CLASS = Gen7AlolaSaveRust

  static pkmType = PK7
  static saveTypeAbbreviation = 'SM/USUM'
  static saveTypeID = 'SM/USUM'

  filePath: PathData
  fileCreated?: Date

  money: number = 0 // TODO: Gen 7 money

  invalid = false
  tooEarlyToOpen = false

  updatedBoxSlots: BoxAndSlot[] = []

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super(Gen7AlolaSaveRust.fromBytes(bytes))
    this.filePath = params.path
  }

  static fileIsSave(bytes: Uint8Array): boolean {
    return Gen7AlolaSaveRust.fileIsSave(bytes)
  }

  static saveTypeName: string = 'Pokémon Sun/Moon/Ultra Sun/Ultra Moon'

  static includesOrigin(origin: OriginGame) {
    return Gen7AlolaSaveRust.includesOrigin(origin)
  }

  convertOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Result<PK7> {
    return PK7.fromOhpkm(ohpkm, strategy)
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    return !isRestricted(USUM_TRANSFER_RESTRICTIONS, nationalDex, formNumber, extraFormIndex)
  }

  supportsItem(itemIndex: number) {
    return itemIndex <= Item.FairyMemory
  }

  monFromWasm(wasmMon: Pk7Wasm): PK7 {
    return PK7.fromWasm(wasmMon)
  }

  getItemInventory = () => this.inner.getItemInventory()

  updateItemData = (itemData: ItemDataTs) => this.inner.updateItemData(itemData)

  getItemDatabase = () =>
    this.origin === OriginGame.UltraMoon || this.origin === OriginGame.UltraSun
      ? UltraSunMoonItemDatabase
      : SunMoonItemDatabase
}

export const SunMoonItemDatabase: ItemTransferDatabase = {
  categoryIndexes: () => Array.from(Gen7ItemStorage.pouchIndexes()),
  categoryName: Gen7ItemStorage.pouchName,
  maxAllowed: (itemIndex: number) => Gen7ItemStorage.maxAllowed(itemIndex, 'SunMoon'),
  availability: (itemIndex: number) => Gen7ItemStorage.availabilityOf(itemIndex, 'SunMoon'),
  internalCategoryForItem: (itemIndex: number) =>
    Gen7ItemStorage.pouchIndexForItem(itemIndex, 'SunMoon'),
  internalCategoryToOpenhome: Gen7ItemStorage.pouchIndexToOpenHome,
  internalCategoryFromOpenhome: Gen7ItemStorage.pouchIndexFromOpenHome,
}

export const UltraSunMoonItemDatabase: ItemTransferDatabase = {
  categoryIndexes: () => Array.from(Gen7ItemStorage.pouchIndexes()),
  categoryName: Gen7ItemStorage.pouchName,
  maxAllowed: (itemIndex: number) => Gen7ItemStorage.maxAllowed(itemIndex, 'UltraSunMoon'),
  availability: (itemIndex: number) => Gen7ItemStorage.availabilityOf(itemIndex, 'UltraSunMoon'),
  internalCategoryForItem: (itemIndex: number) =>
    Gen7ItemStorage.pouchIndexForItem(itemIndex, 'UltraSunMoon'),
  internalCategoryToOpenhome: Gen7ItemStorage.pouchIndexToOpenHome,
  internalCategoryFromOpenhome: Gen7ItemStorage.pouchIndexFromOpenHome,
}
