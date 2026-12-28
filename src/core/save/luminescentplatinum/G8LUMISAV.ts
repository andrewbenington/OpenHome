import { toBase64 } from '@openhome-core/util'
import { Errorable, Option } from '@openhome-core/util/functional'
import { utf16BytesToString } from '@openhome-core/util/stringConversion'
import {
  BdspSaveRust,
  BinaryGender,
  ConvertStrategy,
  ExtraFormIndex,
  Language,
  luminescentSupportsExtraForm,
  LumiPlatSaveRust,
  OriginGame,
  Pb8LumiWasm,
  Pb8Wasm,
} from '@pkm-rs/pkg'
import { OHPKM } from '../../pkm/OHPKM'
import { md5Digest } from '../encryption/Encryption'
import { BoxAndSlot, SlotMetadata, WasmPluginSave } from '../interfaces'
import {
  isRestricted,
  TransferLockedForms,
  TransferRestrictions,
} from '../util/TransferRestrictions'
import { PathData } from '../util/path'
import PB8LUMI from './PB8LUMI'

export const LP_TRANSFER_RESTRICTIONS: TransferRestrictions = {
  /* While only a few post-Gen 4 Pokémon have models in Luminescent Platinum (falling back to Ditto models),
  they can still be generated and transferred. Their data structure, including stats, is fully supported.
  We allow up to 1025 so users who add  Pokémon via tools like PKLumiHex can move them back and forth freely. */
  maxDexNum: 1025,
  excludedForms: {
    ...TransferLockedForms,
  },
  supportsExtraForm: luminescentSupportsExtraForm,
}

export class G8LumiSAV extends WasmPluginSave<Pb8LumiWasm, PB8LUMI, LumiPlatSaveRust> {
  WASM_SAVE_CLASS = LumiPlatSaveRust

  static boxSizeBytes = PB8LUMI.getBoxSize() * 30
  static pkmType = PB8LUMI
  static saveTypeAbbreviation = 'LUMI'
  static saveTypeName = 'Pokémon Luminescent Platinum'
  static saveTypeID = 'luminescent_platinum' as const
  static transferRestrictions: TransferRestrictions = LP_TRANSFER_RESTRICTIONS

  transferRestrictions: TransferRestrictions = G8LumiSAV.transferRestrictions

  isPlugin = true as const
  pluginIdentifier = 'luminescent_platinum' as const

  filePath: PathData
  fileCreated?: Date
  invalid: boolean = false
  tooEarlyToOpen: boolean = false

  money: number = 0

  updatedBoxSlots: BoxAndSlot[] = []

  constructor(path: PathData, bytes: Uint8Array) {
    super(LumiPlatSaveRust.fromBytes(bytes))
    this.filePath = path
    // this.bytes = bytes
    // this.hashOffset = this.bytes.length - 16

    // // Parse trainer information
    // this.myStatusBlock = new MyStatusBlock(bytes)
    // this.configBlock = new ConfigBlock(bytes)
    // this.name = this.myStatusBlock.getName()

    // const fullTrainerID = this.myStatusBlock.getFullID()
    // this.tid = fullTrainerID % 1000000
    // this.sid = this.myStatusBlock.getSID()
    // this.displayID = this.tid.toString().padStart(6, '0')
    // this.origin = this.myStatusBlock.getGame()

    // // Initialize PC boxes and names
    // const boxNamesBlock = new BoxLayoutLumi(this.bytes)
    // this.boxes = Array(this.getBoxCount())

    // for (let box = 0; box < this.getBoxCount(); box++) {
    //   const boxName = boxNamesBlock.getBoxName(box) || `Box ${box + 1}`
    //   this.boxes[box] = new Box(boxName, 30)
    // }

    // // Parse Pokémon stored in the PC
    // for (let box = 0; box < this.getBoxCount(); box++) {
    //   for (let monIndex = 0; monIndex < 30; monIndex++) {
    //     try {
    //       const startByte =
    //         BOX_MONS_OFFSET + this.getBoxSizeBytes() * box + this.getMonBoxSizeBytes() * monIndex
    //       const endByte = startByte + this.getMonBoxSizeBytes()
    //       const monData = (bytes.buffer as ArrayBuffer).slice(startByte, endByte)
    //       const mon = this.buildPKM(monData, true)

    //       // Only populate slots containing valid Pokémon
    //       if (mon.gameOfOrigin !== 0 && mon.nationalDex !== 0) {
    //         this.boxes[box].boxSlots[monIndex] = mon
    //       }
    //     } catch (e) {
    //       console.error(`Failed to parse Pokémon in Box ${box + 1}, Slot ${monIndex + 1}:`, e)
    //     }
    //   }
    // }
  }

  convertOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PB8LUMI> {
    return PB8LUMI.fromOhpkm(ohpkm, strategy)
  }

  monConstructor(buffer: ArrayBuffer, encrypted: boolean): PB8LUMI {
    return PB8LUMI.fromBytes(buffer, { encrypted })
  }

  isEmptySlot(bytes: ArrayBuffer): boolean {
    return Pb8LumiWasm.isEmptySlot(new Uint8Array(bytes))
  }

  monFromWasm(wasmMon: Pb8Wasm): PB8LUMI {
    return PB8LUMI.fromWasm(wasmMon)
  }

  supportsMon(nationalDex: number, formNumber: number, extraFormIndex?: ExtraFormIndex): boolean {
    return !isRestricted(LP_TRANSFER_RESTRICTIONS, nationalDex, formNumber, extraFormIndex)
  }

  supportsItem(itemIndex: number) {
    return itemIndex <= 1836
  }

  getDisplayData() {
    return { ... this.inner.getDisplayData(), }
  }

  getSlotMetadata?: ((boxNum: number, boxSlot: number) => SlotMetadata) | undefined

  static fileIsSave(bytes: Uint8Array): boolean {
    return LumiPlatSaveRust.isValidSave(bytes)
  }

  static includesOrigin(origin: OriginGame) {
    return BdspSaveRust.includesOrigin(origin)
  }

  static getPluginIdentifier() {
    return G8LumiSAV.saveTypeID
  }
}
