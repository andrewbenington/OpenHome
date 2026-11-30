import { PB8 } from '@openhome-core/pkm'
import { PluginPKMInterface } from '@openhome-core/pkm/interfaces'
import { PkmBuildOptions, PkmFromBytesOptions } from '@openhome-core/pkm/types'
import { PluginIdentifier } from '@openhome-core/tauri/spectaCommands'
import { Errorable, Option, R } from '@openhome-core/util/functional'
import {
  ConvertStrategy,
  ExtraFormIndex,
  luminescentSupportsExtraForm,
  OriginGames,
} from '@pkm-rs/pkg'
import { OHPKM } from '../../pkm/OHPKM'
import { getLumiCustomForm as getLumiExtraFormIndex } from './conversion/LuminescentPlatinumFormMap'
import {
  fromLumiItemIndex,
  LUMI_ITEM_NAMES,
  toLumiItemIndex,
} from './conversion/LuminescentPlatinumItemMap'
import {
  fromLumiMoveIndex,
  toLumiMoveIndex,
  VALID_MOVE_INDICES_LUMI,
} from './conversion/LuminescentPlatinumMovesIndex'
import {
  fromLumiPokemonIndex,
  toLumiPokemonIndex,
} from './conversion/LuminescentPlatinumSpeciesMap'

export default class PB8LUMI extends PB8 implements PluginPKMInterface {
  // Core plugin metadata
  // @ts-expect-error PB8 declares format as literal 'PB8'; plugin subclass intentionally widens to 'PB8LUMI'
  public format = 'PB8LUMI' as const
  public pluginOrigin?: PluginIdentifier
  public pluginIdentifier: PluginIdentifier = 'luminescent_platinum'
  public get selectColor() {
    return OriginGames.pluginColor('luminescent_platinum')
  }

  public lumiFormIndex: number

  static boxSizeBytes = 344

  public extraFormIndex: Option<ExtraFormIndex>

  constructor(arg: ArrayBuffer | OHPKM, options: PkmBuildOptions) {
    super(arg, options)
    this.lumiFormIndex = this.formIndex

    if (arg instanceof ArrayBuffer) {
      this.pluginOrigin = 'luminescent_platinum'
      this.heldItemIndex = fromLumiItemIndex(this.heldItemIndex) ?? 0

      const extraFormIndex = getLumiExtraFormIndex(this.nationalDex, this.formIndex)
      if (extraFormIndex) {
        this.extraFormIndex = extraFormIndex.extraFormIndex
        this.formIndex = extraFormIndex.fallbackForm
      }
    } else {
      if (arg.pluginOrigin === 'luminescent_platinum') {
        this.pluginOrigin = 'luminescent_platinum'
      }
      if (arg.extraFormIndex && luminescentSupportsExtraForm(arg.extraFormIndex)) {
        this.extraFormIndex = arg.extraFormIndex
      }
    }
  }

  static fromBytes(buffer: ArrayBuffer, options: PkmFromBytesOptions = {}): PB8LUMI {
    return new PB8LUMI(buffer, options)
  }

  static fromOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PB8LUMI> {
    return R.tryFrom(() => new PB8LUMI(ohpkm, { strategy }))
  }

  static getFormat() {
    return 'PB8LUMI' as const
  }

  toBytes(): ArrayBuffer {
    const buffer = super.toBytes()
    const dataView = new DataView(buffer)
    dataView.setUint16(0x24, this.lumiFormIndex, true)
    dataView.setUint16(0xa, toLumiItemIndex(this.heldItemIndex), true)

    return buffer
  }

  itemToString(index: number): string {
    return LUMI_ITEM_NAMES[index] ?? `Item ${index}`
  }

  moveFromGameIndex(gameIndex: number): number {
    return fromLumiMoveIndex(gameIndex) ?? 0
  }

  moveToGameIndex(nationalMoveId: number): number {
    return toLumiMoveIndex(nationalMoveId) ?? 0
  }

  getValidMoveIndices(): number[] {
    return VALID_MOVE_INDICES_LUMI
  }

  monFromGameIndex(gameIndex: number) {
    return fromLumiPokemonIndex(gameIndex)
  }

  monToGameIndex(nationalDexNumber: number): number {
    return toLumiPokemonIndex(nationalDexNumber)
  }

  indexIsFakemon(_speciesIndex: number): boolean {
    return false
  }

  getPluginIdentifier(): PluginIdentifier {
    return this.pluginIdentifier
  }
}
