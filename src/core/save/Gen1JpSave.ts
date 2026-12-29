import { PK1 } from '@openhome-core/pkm'
import { GEN1_TRANSFER_RESTRICTIONS } from '@openhome-core/resources/consts/TransferRestrictions'
import {
  ConvertStrategy,
  ExtraFormIndex,
  Gen1SaveJpRust,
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

// Japanese releases are titled ポケットモンスター 赤/緑/青/ピカチュウ
const YELLOW_TITLES = ['yellow', 'ピカチュウ', 'pikachu']
const BLUE_TITLES = ['blue', '青', 'ao']
const GREEN_TITLES = ['green', '緑', 'midori']

export class Gen1JpSave extends WasmOfficialSave<Pk1CompleteWasm, PK1, Gen1SaveJpRust> {
  WASM_SAVE_CLASS = Gen1SaveJpRust

  static pkmType = PK1

  static transferRestrictions = GEN1_TRANSFER_RESTRICTIONS
  static lookupType: LookupType = 'gen12'

  filePath: PathData
  fileCreated?: Date

  invalid = false
  tooEarlyToOpen = false

  updatedBoxSlots: BoxAndSlot[] = []

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super(Gen1SaveJpRust.fromBytes(bytes, params.game))
    this.filePath = params.path

    const titled = (titles: string[]) =>
      titles.some((title) => params.path.name.toLocaleLowerCase().includes(title))

    // defaults to Red if it doesn't detect Yellow
    if (this.inner.gameOfOrigin === OriginGame.Red) {
      if (titled(YELLOW_TITLES)) {
        this.inner.gameOfOrigin = OriginGame.Yellow
      } else if (titled(BLUE_TITLES)) {
        this.inner.gameOfOrigin = OriginGame.BlueJpn
      } else if (titled(GREEN_TITLES)) {
        this.inner.gameOfOrigin = OriginGame.BlueGreen
      }
    }
  }

  static fileIsSave(bytes: Uint8Array): boolean {
    return Gen1SaveJpRust.fileIsSave(bytes)
  }

  static saveTypeAbbreviation = 'RGBY (JP)'
  static saveTypeName = 'Pokémon Red/Green/Blue/Yellow (JP)'
  static saveTypeID = 'Gen1JpSave'

  static includesOrigin(origin: OriginGame) {
    return Gen1SaveJpRust.includesOrigin(origin)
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

  boxCount(boxIndex: number): number {
    return this.inner.getBoxMonCount(boxIndex)
  }
}
