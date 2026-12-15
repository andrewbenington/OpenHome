import { PKMInterface } from '@openhome-core/pkm/interfaces'
import { OHPKM } from '@openhome-core/pkm/OHPKM'
import PK9Compass from '@openhome-core/save/compass/PK9Compass'
import PB8LUMI from '@openhome-core/save/luminescentplatinum/PB8LUMI'
import PK3RR from '@openhome-core/save/radicalred/PK3RR'
import PK3UB from '@openhome-core/save/unbound/PK3UB'
import { Errorable } from '@openhome-core/util/functional'
import { ConvertStrategy, OhpkmWasm, PkmFormat } from '@pkm-rs/pkg'
import COLOPKM from './COLOPKM'
import PA8 from './PA8'
import PA9 from './PA9'
import PB7 from './PB7'
import PB8 from './PB8'
import PH4 from './PH4'
import PK1 from './PK1'
import PK2 from './PK2'
import PK3 from './PK3'
import PK4 from './PK4'
import PK5 from './PK5'
import PK6 from './PK6'
import PK7 from './PK7'
import PK8 from './PK8'
import PK9 from './PK9'
import { PkmBuildOptions, PkmFromBytesOptions } from './types'
import XDPKM from './XDPKM'

export type PKM =
  | PK1
  | PK2
  | PK3
  | COLOPKM
  | XDPKM
  | PK4
  | PK5
  | PK6
  | PK7
  | PB7
  | PK8
  | PA8
  | PB8
  | PK9
  | PA9
  | PH4

export interface WasmPkmInterface extends PKMInterface {
  intoOhpkmWasm(): OhpkmWasm
}
type WasmPkmClass = {
  new (arg: OHPKM, options: PkmBuildOptions): WasmPkmInterface
}

const WasmPkmFormats: WasmPkmClass[] = [PK3, PK6, PK7, PK8, PK9, PA9, PH4, PK9Compass]

export type WasmPkmFormat = InstanceType<(typeof WasmPkmFormats)[number]>
export function isWasmFormat(pkm: PKMInterface | object): pkm is WasmPkmFormat {
  return WasmPkmFormats.some((P) => pkm instanceof P)
}

export type RomHackPKM = PK3RR | PK3UB | PB8LUMI | PK9Compass

export type PkmClass<P extends PKMInterface> = {
  fromBytes(bytes: ArrayBuffer, options: PkmFromBytesOptions): P
  fromOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<P>
  getFormat(): PkmFormat
}

export function isRomHackFormat(format: string): format is 'PK3RR' | 'PK3UB' | 'PB8LUMI' | 'PK9COMPASS' | 'PK2PolishedCrystal' {
  return format === 'PK3RR' || format === 'PK3UB' || format === 'PB8LUMI' || format === 'PK9COMPASS' || format === 'PK2PolishedCrystal'
}
