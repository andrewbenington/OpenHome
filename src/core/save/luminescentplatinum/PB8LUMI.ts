import { PB8 } from '@openhome-core/pkm'
import { PluginPKMInterface } from '@openhome-core/pkm/interfaces'
import { PkmBuildOptions, PkmFromBytesOptions } from '@openhome-core/pkm/types'
import { PluginIdentifier } from '@openhome-core/tauri/spectaCommands'
import { Errorable, Option, R } from '@openhome-core/util/functional'
import {
  ConvertStrategy,
  ExtraFormIndex,
  luminescentSupportsExtraForm,
  OhpkmWasm,
  OriginGames,
  Pb8LumiWasm,
  Pb8Wasm,
  PkmFormat,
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
import { WasmPkmInterface } from '@openhome-core/pkm/PKM'

const LUMI_PLUGIN_ID = 'luminescent_platinum'

export default class PB8LUMI extends PB8 implements PluginPKMInterface, WasmPkmInterface {
  static getFormat(): PkmFormat {
    return 'PB8LUMI'
  }
  public format: PkmFormat = 'PB8LUMI'
  public pluginOrigin?: PluginIdentifier
  public pluginIdentifier: PluginIdentifier = LUMI_PLUGIN_ID
  public get selectColor() {
    return OriginGames.pluginColor(LUMI_PLUGIN_ID)
  }

  public extraFormIndex: Option<ExtraFormIndex>

  constructor(arg: Pb8Wasm | OHPKM, options: PkmBuildOptions) {
    super(arg, options)

    if (arg instanceof Pb8Wasm) {
      this.pluginOrigin = LUMI_PLUGIN_ID
    } else {
      if (arg.pluginOrigin === LUMI_PLUGIN_ID) {
        this.pluginOrigin = LUMI_PLUGIN_ID
      }
    }
  }

  static fromBytes(buffer: ArrayBuffer, options: PkmFromBytesOptions = {}): PB8LUMI {
    const byteArray = new Uint8Array(buffer)
    return PB8LUMI.fromWasm(
      options.encrypted ? Pb8Wasm.fromEncryptedBytesLumi(byteArray) : Pb8Wasm.fromBytesLumi(byteArray)
    )
  }

  static fromOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PB8LUMI> {
    return R.tryFrom(() => new PB8LUMI(ohpkm, { strategy }))
  }

  static fromWasm(pb8: Pb8Wasm): PB8LUMI {
    return new PB8LUMI(pb8, {})
  }

  intoOhpkmWasm(): OhpkmWasm {
    return Pb8LumiWasm.fromPb8Wasm(this.inner).toOhpkm()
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
}
