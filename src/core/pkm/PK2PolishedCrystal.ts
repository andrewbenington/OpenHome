// noinspection ES6UnusedImports

import {OHPKM} from '@openhome-core/pkm/OHPKM.ts'
import {Errorable, R} from '@openhome-core/util/functional.ts'
import {FourMoves, PKMDate} from '@openhome-core/util/types.ts'
import {
  AbilityIndex, Ball,
  BinaryGender,
  ConvertStrategies,
  ConvertStrategy, Item,
  MetadataSummaryLookup,
  NatureIndex,
  OhpkmWasm,
  OriginGame,
  PK2PolishedCrystalWasm,
  PokeDate,
  Pokerus,
  SpeciesLookup,
} from '@pkm-rs/pkg'
import {convertPokeDate, convertPokeDateOptional} from "@openhome-core/pkm/wasm/convert.ts";
import {modernStatCalc} from "@openhome-core/pkm/index.ts";
import {
  decryptByteArrayGen67,
  get16BitChecksumLittleEndian,
  shuffleBlocksGen67
} from "@openhome-core/pkm/util/encryption.ts";
import {PkmBuildOptions} from "@openhome-core/pkm/types.ts";


// noinspection JSUnusedGlobalSymbols
export default class PK2PolishedCrystal {
  format = 'PK2PolishedCrystal' as const

  inner: PK2PolishedCrystalWasm


  get gender() {
    return this.inner.gender
  }
  set gender(value: number) {
    this.inner.gender = value
  }

  get trainerName() {
    return this.inner.ot_nickname;
  }

  set trainerName(value : string) {
    this.inner.ot_nickname = value;
  }


  constructor(arg: OHPKM | PK2PolishedCrystalWasm, options: PkmBuildOptions) {
    if (arg instanceof PK2PolishedCrystalWasm) {
      this.inner = arg
    } else {
      const ohpkmBytes = new Uint8Array(arg.toBytes())

      this.inner = PK2PolishedCrystalWasm.fromOhpkmBytes(
        ohpkmBytes,
        options.strategy || ConvertStrategies.getDefault()
      )
    }
  }

  get encryptionConstant() {
    return this.inner.encryption_constant
  }

  set encryptionConstant(value: number) {
    this.inner.encryption_constant = value
  }

  get sanity() {
    return this.inner.sanity
  }

  get movePP() : FourMoves {
    const movePP = Array.from(this.inner.move_pp)
    if (movePP.length !== 4) {
      throw new Error(`PK7 WASM struct has move PP array length of ${movePP.length} (expected 4)`)
    }

    return movePP as FourMoves
  }

  get movePPUps() {
    const movePPUps = Array.from(this.inner.move_pp_ups)
    if (movePPUps.length !== 4) {
      throw new Error(
        `PK7 WASM struct has move PP up array length of ${movePPUps.length} (expected 4)`
      )
    }

    return movePPUps as FourMoves
  }

  set sanity(value: number) {
    this.inner.sanity = value
  }
  // movePPUps, moves, nickname, trainerGender
  get nickname() {
    return this.inner.nickname;
  }

  get trainerGender() {
    return this.inner.trainer_gender;
  }

  get moves() {
    const moves = Array.from(this.inner.move_indices)
    if (moves.length !== 4) {
      throw new Error(`PK7 WASM struct has move array length of ${moves.length} (expected 4)`)
    }

    return moves as FourMoves
  }

  get checksum() {
    return this.inner.checksum
  }

  set checksum(value: number) {
    this.inner.checksum = value
  }

  get nationalDex() {
    return this.inner.nationalDex
  }

  get heldItemIndex() {
    return this.inner.held_item_index
  }

  set heldItemIndex(value: number) {
    this.inner.held_item_index = value
  }

  get trainerID() {
    return this.inner.trainer_id
  }

  set trainerID(value: number) {
    this.inner.trainer_id = value
  }

  get secretID() {
    return this.inner.secret_id
  }

  set secretID(value: number) {
    this.inner.secret_id = value
  }

  get exp() {
    return this.inner.exp
  }

  set exp(value: number) {
    this.inner.exp = value
  }

  get personalityValue() {
    return this.inner.personality_value
  }

  set personalityValue(value: number) {
    this.inner.personality_value = value
  }

  get formIndex() {
    return this.inner.formIndex
  }

  get evs() {
    return this.inner.evs
  }


  get nature() {
    return this.inner.nature
  }








  get eggDate() {
    return convertPokeDateOptional(this.inner.egg_date)
  }

  set eggDate(value: PKMDate | undefined) {
    if (value) {
      this.inner.egg_date = new PokeDate(value.year, value.month, value.day)
    } else {
      this.inner.egg_date = undefined
    }
  }

  get metDate() {
    return convertPokeDate(this.inner.met_date)
  }

  set metDate(value: PKMDate) {
    this.inner.met_date = new PokeDate(value.year, value.month, value.day)
  }

  get ivs() {
    return this.inner.ivs;
  }

  get eggLocationIndex() {
    return this.inner.egg_location_index
  }

  set eggLocationIndex(value: number) {
    this.inner.egg_location_index = value
  }

  get metLocationIndex() {
    return this.inner.met_location_index
  }

  set metLocationIndex(value: number) {
    this.inner.met_location_index = value
  }

  get ball() {
    return this.inner.ball
  }

  set ball(value: number) {
    this.inner.ball = value
  }

  get metLevel() {
    return this.inner.met_level
  }

  set metLevel(value: number) {
    this.inner.met_level = value
  }

  get gameOfOrigin() {
    return this.inner.game_of_origin
  }

  set gameOfOrigin(value: OriginGame) {
    this.inner.game_of_origin = value
  }


  get language() {
    return this.inner.language
  }

  set language(value: number) {
    this.inner.language = value
  }

  get statusCondition() {
    return this.inner.status_condition
  }

  set statusCondition(value: number) {
    this.inner.status_condition = value
  }

  get currentHP() {
    return this.inner.current_hp
  }

  set currentHP(value: number) {
    this.inner.current_hp = value
  }

  public get abilityName() {
    return this.inner.abilityIndex.name
  }

  public get heldItemName() {
    return Item.fromIndex(this.heldItemIndex)?.name ?? 'None'
  }

  public get metadata() {
    return MetadataSummaryLookup(this.nationalDex, this.formIndex)
  }

  public get speciesMetadata() {
    return SpeciesLookup(this.nationalDex)
  }

  static getFormat() {
    return 'PK2PolishedCrystal' as const
  }

  static getBoxSize() {
    return 232
  }

  static fromBytes(buffer: ArrayBuffer, encrypted?: boolean): PK2PolishedCrystal {
    return PK2PolishedCrystal.fromWasm(
      encrypted
        ? PK2PolishedCrystalWasm.fromEncryptedBytes(new Uint8Array(buffer))
        : PK2PolishedCrystalWasm.fromDecryptedBytes(new Uint8Array(buffer))
    )
  }

  static fromOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PK2PolishedCrystal> {
    return R.tryFrom(() => new PK2PolishedCrystal(ohpkm, {strategy}))
  }

  static fromWasm(pk2PolishedCrystal: PK2PolishedCrystalWasm): PK2PolishedCrystal {
    return new PK2PolishedCrystal(pk2PolishedCrystal, {})
  }

  static maxValidMove() {
    return 919
  }

  static maxValidBall() {
    return Ball.Origin.valueOf()
  }

  public getStats() {
    return modernStatCalc(this)
  }

  public getNature() {
    return this.inner.nature;
  }

  public recalculateStats() {
    this.inner.recalculateStats()
  }

  public calculateChecksum() {
    return get16BitChecksumLittleEndian(this.toBytes(), 0x08, 0xe8)
  }

  public toBytes() {
    return this.inner.toBytes().buffer as ArrayBuffer
  }

  public refreshChecksum() {
    this.checksum = this.calculateChecksum()
  }

  public toPCBytes() {
    const shuffledBytes = shuffleBlocksGen67(this.toBytes())
    return decryptByteArrayGen67(shuffledBytes)
  }

  public getLevel() {
    return this.speciesMetadata?.calculateLevel(this.exp) ?? 1
  }

  isShiny() {
    return this.inner.shininess
  }

  isSquareShiny() {
    return false
  }
}
