import { isRestricted, TransferRestrictions } from '@openhome-core/save/util/TransferRestrictions'
import { bytesToUint32LittleEndian } from '@openhome-core/util/byteLogic'
import { Errorable } from '@openhome-core/util/functional'
import {
  ConvertStrategy,
  ExtraFormIndex,
  ItemRadicalRed,
  radicalRedSupportsExtraForm,
} from '@pkm-rs/pkg'
import { OHPKM } from '../../pkm/OHPKM'
import { findFirstSectionOffset, G3CFRUSAV, SAVE_SIZES_BYTES } from '../cfru/G3CFRUSAV'
import {
  FRLG_SECURITY_COPY_OFFSET,
  FRLG_SECURITY_OFFSET,
  GEN3_SIGNATURE,
  GEN3_SIGNATURE_OFFSET,
} from '../G3SAV'
import { SlotMetadata } from '../interfaces'
import { SaveFileParameters } from '../types'
import { RRExcludedForms, RRTransferMon } from './conversion/RRTransferMons'
import PK3RR from './PK3RR'

// https://docs.google.com/spreadsheets/d/15mUFUcN8250hRL7iUOJPX0s1rMcgVuJPuHANioL4o2o/edit?gid=45654363#gid=962831839
export const RR_TRANSFER_RESTRICTIONS: TransferRestrictions = {
  transferableDexNums: RRTransferMon,
  excludedForms: RRExcludedForms,
  supportsExtraForm: radicalRedSupportsExtraForm,
}

export class G3RRSAV extends G3CFRUSAV<PK3RR> {
  static transferRestrictions: TransferRestrictions = RR_TRANSFER_RESTRICTIONS
  transferRestrictions: TransferRestrictions = G3RRSAV.transferRestrictions

  pluginIdentifier = 'radical_red' as const

  getBoxCount() {
    return 18
  }

  convertOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PK3RR> {
    return PK3RR.fromOhpkm(ohpkm, strategy)
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    return !isRestricted(RR_TRANSFER_RESTRICTIONS, nationalDex, formNumber, extraFormIndex)
  }

  supportsItem(itemIndex: number) {
    return ItemRadicalRed.fromModern(itemIndex) !== undefined
  }

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super(bytes, params, PK3RR)
  }

  static pkmType = PK3RR

  static fileIsSave(bytes: Uint8Array): boolean {
    if (!SAVE_SIZES_BYTES.includes(bytes.length)) {
      return false
    }

    const firstSectionBytesIndex = findFirstSectionOffset(bytes)
    const firstSectionBytes = bytes.slice(firstSectionBytesIndex, firstSectionBytesIndex + 0x1000)

    const gameCode = bytesToUint32LittleEndian(firstSectionBytes, 0xac)

    if (gameCode !== 1) return false

    const securityKey = bytesToUint32LittleEndian(firstSectionBytes, FRLG_SECURITY_OFFSET)
    const securityKeyCopy = bytesToUint32LittleEndian(firstSectionBytes, FRLG_SECURITY_COPY_OFFSET)

    const signature = bytesToUint32LittleEndian(firstSectionBytes, GEN3_SIGNATURE_OFFSET)
    if (signature !== GEN3_SIGNATURE) return false

    // Radical Red seems to have the security key set to 0, which has a 1 in 4.2 billion
    // chance to happen in vanilla FireRed (if it can even be 0 at all)
    return securityKey === 0 || securityKey !== securityKeyCopy
  }

  static getPluginIdentifier() {
    return 'radical_red' as const
  }

  getSlotMetadata = (boxNum: number, boxSlot: number): SlotMetadata => {
    const mon = this.boxes[boxNum].boxSlots[boxSlot]

    if (mon instanceof PK3RR && mon.isFakemon) {
      return {
        isDisabled: true,
        disabledReason: 'Fanmade Pokémon species cannot be moved out of the box',
      }
    }

    return { isDisabled: false }
  }
}
