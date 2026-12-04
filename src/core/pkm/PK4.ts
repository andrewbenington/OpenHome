import { OHPKM } from '@openhome-core/pkm/OHPKM'
import { Gen4Ribbons } from '@openhome-core/resources'
import * as byteLogic from '@openhome-core/util/byteLogic'
import { Errorable, R } from '@openhome-core/util/functional'
import { FourMoves } from '@openhome-core/util/types'
import {
  AbilityIndex,
  Ball,
  BinaryGender,
  ContestStats,
  ConvertStrategy,
  Gender,
  Item,
  Language,
  Languages,
  MarkingsSixShapes,
  MetadataSummaryLookup,
  NatureIndex,
  OriginGame,
  OriginGames,
  ShinyLeaves,
  SpeciesLookup,
} from '@pkm-rs/pkg'
import * as stringLogic from '../util/stringConversion'
import * as types from '../util/types'
import { generatePersonalityValuePreservingAttributes, MoveFilter } from '../util/util'
import { PkmConverter } from './conversion/converter'
import { PkmBuildOptions, PkmFromBytesOptions } from './types'
import { modernStatCalc } from './util'
import * as encryption from './util/encryption'
import { filterRibbons } from './util/ribbonLogic'

const DP_PAL_PARK = 0x37
const DP_FARAWAY_PLACE = 0xbba

function validDPLocation(index: number): boolean {
  return index >= 0x0070 && index < 2000
}

export default class PK4 {
  static getFormat() {
    return 'PK4' as const
  }
  format = 'PK4' as const
  personalityValue: number
  nationalDex: number
  heldItemIndex: number
  trainerID: number
  secretID: number
  exp: number
  trainerFriendship: number
  ability?: AbilityIndex
  markings: MarkingsSixShapes
  language: Language
  evs: types.Stats
  contest: ContestStats
  moves: FourMoves
  movePP: FourMoves
  movePPUps: FourMoves
  ivs: types.Stats
  isEgg: boolean
  isNicknamed: boolean
  gender: Gender
  formIndex: number
  shinyLeavesInner: ShinyLeaves = new ShinyLeaves()
  gameOfOrigin: number
  eggDate: types.PKMDate | undefined
  metDate: types.PKMDate | undefined
  pokerusByte: number
  ball: number
  ballDPPt: number
  ballHGSS: number
  metLevel: number
  encounterType: number
  performance: number
  statusCondition: number
  currentHP: number
  eggLocationIndex: number
  metLocationIndex: number
  eggLocationIndexDP: number
  eggLocationIndexPtHGSS: number
  metLocationIndexDP: number
  metLocationIndexPtHGSS: number
  ribbons: string[]
  nickname: string
  trainerName: string
  trainerGender: BinaryGender
  isFatefulEncounter: boolean
  checksum: number = 0
  originalBytes?: ArrayBuffer

  constructor(arg: ArrayBuffer | OHPKM, options: PkmBuildOptions) {
    const { encrypted } = options
    if (arg instanceof ArrayBuffer) {
      let buffer = arg

      if (encrypted) {
        const unencryptedBytes = encryption.decryptByteArrayGen45(buffer)
        const unshuffledBytes = encryption.unshuffleBlocksGen45(unencryptedBytes)

        buffer = unshuffledBytes
      }

      const dataView = new DataView(buffer)
      this.originalBytes = buffer

      this.personalityValue = dataView.getUint32(0x0, true)
      this.nationalDex = dataView.getUint16(0x8, true)
      this.heldItemIndex = dataView.getUint16(0xa, true)
      this.trainerID = dataView.getUint16(0xc, true)
      this.secretID = dataView.getUint16(0xe, true)
      this.exp = dataView.getUint32(0x10, true)
      this.trainerFriendship = dataView.getUint8(0x14)
      this.ability = AbilityIndex.fromIndex(dataView.getUint8(0x15))
      this.markings = types.markingsSixShapesNoColorFromBytes(dataView, 0x16)
      this.language = Languages.fromByteOrNone(dataView.getUint8(0x17))
      this.evs = types.readStatsFromBytesU8(dataView, 0x18)
      this.contest = types.readContestStatsFromBytes(dataView, 0x1e)
      this.moves = [
        dataView.getUint16(0x28, true),
        dataView.getUint16(0x2a, true),
        dataView.getUint16(0x2c, true),
        dataView.getUint16(0x2e, true),
      ]
      this.movePP = [
        dataView.getUint8(0x30),
        dataView.getUint8(0x31),
        dataView.getUint8(0x32),
        dataView.getUint8(0x33),
      ]
      this.movePPUps = [
        dataView.getUint8(0x34),
        dataView.getUint8(0x35),
        dataView.getUint8(0x36),
        dataView.getUint8(0x37),
      ]
      this.ivs = types.read30BitIVsFromBytes(dataView, 0x38)
      this.isEgg = byteLogic.getFlag(dataView, 0x38, 30)
      this.isNicknamed = byteLogic.getFlag(dataView, 0x38, 31)
      this.gender = byteLogic.uIntFromBufferBits(dataView, 0x40, 1, 2, true)
      this.formIndex = byteLogic.uIntFromBufferBits(dataView, 0x40, 3, 5, true)
      this.shinyLeaves = ShinyLeaves.fromByte(dataView.getUint8(0x41))

      this.gameOfOrigin = dataView.getUint8(0x5f)
      this.eggDate = types.pkmDateFromBytes(dataView, 0x78)
      this.metDate = types.pkmDateFromBytes(dataView, 0x7b)
      this.pokerusByte = dataView.getUint8(0x82)
      this.ballDPPt = dataView.getUint8(0x83)
      this.ballHGSS = dataView.getUint8(0x86)
      this.ball = Math.max(this.ballDPPt, this.ballHGSS)
      this.metLevel = dataView.getUint8(0x84) & 0b01111111
      this.encounterType = dataView.getUint8(0x85)
      this.performance = dataView.getUint8(0x87)
      if (dataView.byteLength >= 236) {
        this.statusCondition = dataView.getUint8(0x88)
      } else {
        this.statusCondition = 0
      }

      if (dataView.byteLength >= 236) {
        this.currentHP = dataView.getUint8(0x8e)
      } else {
        this.currentHP = 0
      }

      this.eggLocationIndexDP = dataView.getUint16(0x7e, true)
      this.eggLocationIndexPtHGSS = dataView.getUint16(0x44, true)
      if (this.eggLocationIndexDP === DP_FARAWAY_PLACE && this.eggLocationIndexPtHGSS > 0) {
        this.eggLocationIndex = this.eggLocationIndexPtHGSS
      } else {
        this.eggLocationIndex = this.eggLocationIndexDP
      }

      this.metLocationIndexDP = dataView.getUint16(0x80, true)
      this.metLocationIndexPtHGSS = dataView.getUint16(0x46, true)
      if (this.metLocationIndexDP === DP_FARAWAY_PLACE && this.metLocationIndexPtHGSS > 0) {
        this.metLocationIndex = this.metLocationIndexPtHGSS
      } else {
        this.metLocationIndex = this.metLocationIndexDP
      }
      // G3 mons transferred via Pal Park had their met location erased.
      if (this.metLocationIndex === DP_PAL_PARK) {
        if (OriginGames.isGba(this.gameOfOrigin)) {
          this.metLocationIndex = 0xfe // (in-game trade)
        } else if (this.gameOfOrigin === OriginGame.ColosseumXd) {
          this.metLocationIndex = 0x0 // will display in-game as distant land
        }
      }

      this.ribbons = byteLogic
        .getFlagsInBitRange(dataView, 0x24, 0, 28)
        .map((index) => Gen4Ribbons[index])
        .concat(
          byteLogic
            .getFlagsInBitRange(dataView, 0x3c, 0, 32)
            .map((index) => Gen4Ribbons[index + 28])
        )
        .concat(
          byteLogic
            .getFlagsInBitRange(dataView, 0x60, 0, 20)
            .map((index) => Gen4Ribbons[index + 60])
        )
      this.nickname = stringLogic.readGen4StringFromBytes(dataView, 0x48, 10)
      this.trainerName = stringLogic.readGen4StringFromBytes(dataView, 0x68, 8)
      this.trainerGender = byteLogic.getGenderFlag(dataView, 0x84, 7)
      this.isFatefulEncounter = byteLogic.getFlag(dataView, 0x40, 0)
      this.checksum = dataView.getUint16(0x6, true)
    } else {
      const converter = new PkmConverter(this.format, options.strategy)
      const other = arg
      const metData = converter.metData(other)

      this.personalityValue = generatePersonalityValuePreservingAttributes(other) ?? 0
      this.nationalDex = other.nationalDex
      this.heldItemIndex = other.heldItemIndex
      this.trainerID = other.trainerID
      this.secretID = other.secretID
      this.exp = other.exp
      this.trainerFriendship = other.trainerFriendship ?? 0
      this.ability = other.ability
      this.markings = types.markingsSixShapesNoColorFromOther(other.markings) ?? {
        circle: false,
        triangle: false,
        square: false,
        heart: false,
        star: false,
        diamond: false,
      }
      this.language = other.language
      this.evs = other.evs ?? {
        hp: 0,
        atk: 0,
        def: 0,
        spe: 0,
        spa: 0,
        spd: 0,
      }
      this.contest = other.contest ?? {
        cool: 0,
        beauty: 0,
        cute: 0,
        smart: 0,
        tough: 0,
        sheen: 0,
      }

      const moveFilter = MoveFilter.fromPkmClass(PK4)
      this.moves = moveFilter.moves(other)
      this.movePP = moveFilter.movePp(other, this.format)
      this.movePPUps = moveFilter.movePpUps(other)

      this.ivs = converter.ivs(other)
      this.isEgg = other.isEgg ?? false
      this.isNicknamed = other.isNicknamed ?? false
      this.gender =
        other.gender ?? this.metadata?.genderFromPid(this.personalityValue) ?? Gender.Genderless
      this.formIndex = other.formIndex
      this.shinyLeaves = other.shinyLeaves?.clone() ?? new ShinyLeaves()
      this.gameOfOrigin = other.gameOfOrigin
      this.eggDate = other.eggDate ?? {
        month: new Date().getMonth(),
        day: new Date().getDate(),
        year: new Date().getFullYear(),
      }
      this.metDate = other.metDate ?? {
        month: new Date().getMonth(),
        day: new Date().getDate(),
        year: new Date().getFullYear(),
      }
      this.pokerusByte = other.pokerusByte ?? 0

      if (other.ball && PK4.maxValidBall() >= other.ball) {
        this.ball = other.ball
        if (other.ball <= Ball.Cherish) {
          this.ballDPPt = other.ball
          this.ballHGSS = 0
        } else {
          this.ballDPPt = Ball.Poke
          this.ballHGSS = other.ball
        }
      } else {
        this.ball = Ball.Poke
        this.ballDPPt = Ball.Poke
        this.ballHGSS = 0
      }

      this.metLevel = other.metLevel
      this.encounterType = other.encounterType ?? 0
      this.performance = other.performance ?? 0
      this.statusCondition = 0
      this.currentHP = other.currentHP ?? 0

      if (other.eggLocationIndex) {
        this.eggLocationIndexDP = validDPLocation(other.eggLocationIndex)
          ? other.eggLocationIndex
          : DP_FARAWAY_PLACE
        this.eggLocationIndexPtHGSS = other.eggLocationIndex
        this.eggLocationIndex = other.eggLocationIndex
      } else {
        this.eggLocationIndex = 0
        this.eggLocationIndexDP = 0
        this.eggLocationIndexPtHGSS = 0
      }

      this.metLocationIndexDP = converter.metLocationIndexDiamondPearl(other)
      this.metLocationIndexPtHGSS = converter.metLocationIndexPlatinumHgss(other)
      this.metLocationIndex = metData.locationIndex

      this.gameOfOrigin = metData.gameOfOrigin
      this.metLevel = other.metLevel

      this.ribbons = filterRibbons(other.ribbons ?? [], [Gen4Ribbons], '') ?? []
      this.nickname = converter.nickname(other, 10)
      this.trainerName = other.trainerName.slice(0, 7)
      this.trainerGender = other.trainerGender
      this.isFatefulEncounter = other.isFatefulEncounter ?? false
    }
    this.checksum = this.calculateChecksum() // MUST GO AFTER ALL FIELDS ARE INITIALIZED
  }

  static fromBytes(buffer: ArrayBuffer, options: PkmFromBytesOptions = {}): PK4 {
    return new PK4(buffer, options)
  }

  static fromOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PK4> {
    return R.tryFrom(() => new PK4(ohpkm, { strategy }))
  }

  toBytes(options?: types.ToBytesOptions): ArrayBuffer {
    const buffer = new ArrayBuffer(options?.includeExtraFields ? 236 : 136)
    const dataView = new DataView(buffer)

    dataView.setUint32(0x0, this.personalityValue, true)
    dataView.setUint16(0x4, 0, true) // sanity bytes
    dataView.setUint16(0x8, this.nationalDex, true)
    dataView.setUint16(0xa, this.heldItemIndex, true)
    dataView.setUint16(0xc, this.trainerID, true)
    dataView.setUint16(0xe, this.secretID, true)
    dataView.setUint32(0x10, this.exp, true)
    dataView.setUint8(0x14, this.trainerFriendship)
    dataView.setUint8(0x15, this.ability?.index ?? 0)
    types.markingsSixShapesNoColorToBytes(dataView, 0x16, this.markings)
    dataView.setUint8(0x17, this.language)
    types.writeStatsToBytesU8(dataView, 0x18, this.evs)
    types.writeContestStatsToBytes(dataView, 0x1e, this.contest)
    for (let i = 0; i < 4; i++) {
      dataView.setUint16(0x28 + i * 2, this.moves[i], true)
    }

    for (let i = 0; i < 4; i++) {
      dataView.setUint8(0x30 + i, this.movePP[i])
    }

    for (let i = 0; i < 4; i++) {
      dataView.setUint8(0x34 + i, this.movePPUps[i])
    }

    types.write30BitIVsToBytes(dataView, 0x38, this.ivs)
    byteLogic.setFlag(dataView, 0x38, 30, this.isEgg)
    byteLogic.setFlag(dataView, 0x38, 31, this.isNicknamed)
    byteLogic.uIntToBufferBits(dataView, this.gender, 64, 1, 2, true)
    byteLogic.uIntToBufferBits(dataView, this.formIndex, 0x40, 3, 5, true)
    dataView.setUint8(0x41, this.shinyLeaves.toByte())
    dataView.setUint8(0x5f, this.gameOfOrigin)
    types.writePKMDateToBytes(dataView, 0x78, this.eggDate)
    types.writePKMDateToBytes(dataView, 0x7b, this.metDate)
    dataView.setUint8(0x82, this.pokerusByte)
    dataView.setUint8(0x83, this.ballDPPt)
    dataView.setUint8(0x86, this.ballHGSS)
    dataView.setUint8(0x84, this.metLevel)
    dataView.setUint8(0x85, this.encounterType)
    dataView.setUint8(0x87, this.performance)
    if (options?.includeExtraFields) {
      dataView.setUint8(0x88, this.statusCondition)
    }

    if (options?.includeExtraFields) {
      dataView.setUint8(0x8e, this.currentHP)
    }

    dataView.setUint16(0x7e, this.eggLocationIndexDP, true)
    dataView.setUint16(0x80, this.metLocationIndexDP, true)
    dataView.setUint16(0x44, this.eggLocationIndexPtHGSS, true)
    dataView.setUint16(0x46, this.metLocationIndexPtHGSS, true)
    byteLogic.setFlagIndexes(
      dataView,
      0x24,
      0,
      this.ribbons
        .map((ribbon) => Gen4Ribbons.indexOf(ribbon))
        .filter((index) => index > -1 && index < 28)
    )
    byteLogic.setFlagIndexes(
      dataView,
      0x3c,
      0,
      this.ribbons
        .map((ribbon) => Gen4Ribbons.indexOf(ribbon) - 28)
        .filter((index) => index > -1 && index < 32)
    )
    byteLogic.setFlagIndexes(
      dataView,
      0x60,
      0,
      this.ribbons
        .map((ribbon) => Gen4Ribbons.indexOf(ribbon) - 60)
        .filter((index) => index > -1 && index < 20)
    )
    stringLogic.writeGen4StringToBytes(dataView, this.nickname, 0x48, 20)
    stringLogic.writeGen4StringToBytes(dataView, this.trainerName, 0x68, 16)
    byteLogic.setGenderFlag(dataView, 0x84, 7, this.trainerGender)
    byteLogic.setFlag(dataView, 0x40, 0, this.isFatefulEncounter)
    dataView.setUint16(0x6, this.checksum, true)
    return buffer
  }

  public getStats() {
    return modernStatCalc(this)
  }

  public get heldItemName() {
    return Item.fromIndex(this.heldItemIndex)?.name ?? 'None'
  }

  public get nature() {
    return NatureIndex.newFromModulo(this.personalityValue)
  }

  public get abilityNum() {
    return ((this.personalityValue >> 0) & 1) + 1
  }

  public calculateChecksum() {
    return encryption.get16BitChecksumLittleEndian(this.toBytes(), 0x08, 0x87)
  }

  public refreshChecksum() {
    this.checksum = this.calculateChecksum()
  }

  public toPCBytes() {
    const shuffledBytes = encryption.shuffleBlocksGen45(this.toBytes())

    return encryption.decryptByteArrayGen45(shuffledBytes)
  }

  public getLevel() {
    return this.speciesMetadata?.calculateLevel(this.exp) ?? 1
  }

  public get shinyLeaves() {
    return this.shinyLeavesInner.clone()
  }

  public set shinyLeaves(other: ShinyLeaves) {
    this.shinyLeavesInner = other.clone()
  }

  isShiny() {
    return (
      (this.trainerID ^
        this.secretID ^
        (this.personalityValue & 0xffff) ^
        ((this.personalityValue >> 16) & 0xffff)) <
      8
    )
  }

  isSquareShiny() {
    return !(
      this.trainerID ^
      this.secretID ^
      (this.personalityValue & 0xffff) ^
      ((this.personalityValue >> 16) & 0xffff)
    )
  }

  public get metadata() {
    return MetadataSummaryLookup(this.nationalDex, this.formIndex)
  }

  public get speciesMetadata() {
    return SpeciesLookup(this.nationalDex)
  }

  static maxValidMove() {
    return 467
  }

  static maxValidBall() {
    return 24
  }
}
