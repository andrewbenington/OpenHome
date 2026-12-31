import { NationalDex } from '@openhome-core/resources/consts/NationalDex'
import { isRestricted, TransferRestrictions } from '@openhome-core/save/util/TransferRestrictions'
import { bytesToUint32LittleEndian } from '@openhome-core/util/byteLogic'
import { Errorable } from '@openhome-core/util/functional'
import { ConvertStrategy, ExtraFormIndex, ItemUnbound, unboundSupportsExtraForm } from '@pkm-rs/pkg'
import { OHPKM } from '../../pkm/OHPKM'
import { findFirstSectionOffset, G3CFRUSAV, SAVE_SIZES_BYTES } from '../cfru/G3CFRUSAV'
import { GEN3_SIGNATURE_OFFSET } from '../G3SAV'
import { SlotMetadata } from '../interfaces'
import { SaveFileParameters } from '../types'
import PK3UB from './PK3UB'

export const UB_TRANSFER_RESTRICTIONS: TransferRestrictions = {
  maxDexNum: NationalDex.Enamorus,
  supportsExtraForm: unboundSupportsExtraForm,
}

export class G3UBSAV extends G3CFRUSAV<PK3UB> {
  static transferRestrictions: TransferRestrictions = UB_TRANSFER_RESTRICTIONS

  transferRestrictions: TransferRestrictions = G3UBSAV.transferRestrictions

  pluginIdentifier = 'unbound' as const

  static saveTypeAbbreviation = 'Unbound'
  static saveTypeName = 'Pokémon Unbound'
  static saveTypeID = 'G3UBSAV'

  getBoxCount() {
    return 18
  }

  convertOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PK3UB> {
    return PK3UB.fromOhpkm(ohpkm, strategy)
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    return !isRestricted(UB_TRANSFER_RESTRICTIONS, nationalDex, formNumber, extraFormIndex)
  }

  supportsItem(itemIndex: number) {
    return ItemUnbound.fromModern(itemIndex) !== undefined
  }

  getPluginIdentifier() {
    return 'unbound'
  }

  get gameNameFull() {
    return 'Unbound'
  }

  constructor(bytes: Uint8Array, params: SaveFileParameters) {
    super(bytes, params, PK3UB)
  }

  static pkmType = PK3UB

  static fileIsSave(bytes: Uint8Array): boolean {
    if (!SAVE_SIZES_BYTES.includes(bytes.length)) {
      return false
    }

    const firstSectionBytesIndex = findFirstSectionOffset(bytes)
    const firstSectionBytes = bytes.slice(firstSectionBytesIndex, firstSectionBytesIndex + 0x1000)

    const signature = bytesToUint32LittleEndian(firstSectionBytes, GEN3_SIGNATURE_OFFSET)

    // from unbound cloud
    // https://github.com/Skeli789/Unbound-Cloud/blob/a5d966b74b865f51fef608e19ca63e0e51593f5e/server/src/Defines.py#L25C1-L26C1
    return signature === 0x01122000 || signature === 0x01121999 || signature === 0x01121998
  }

  static getPluginIdentifier() {
    return 'unbound' as const
  }

  getSlotMetadata = (boxNum: number, boxSlot: number): SlotMetadata => {
    const mon = this.boxes[boxNum].boxSlots[boxSlot]

    if (mon instanceof PK3UB && mon.isFakemon) {
      return {
        isDisabled: true,
        disabledReason: 'Fanmade Pokémon species cannot be moved out of the box',
      }
    }

    return { isDisabled: false }
  }
}
