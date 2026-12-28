import { PB8 } from '@openhome-core/pkm'
import { PluginPKMInterface } from '@openhome-core/pkm/interfaces'
import { PkmBuildOptions, PkmFromBytesOptions } from '@openhome-core/pkm/types'
import { PluginIdentifier } from '@openhome-core/tauri/spectaCommands'
import { Errorable, Option, R } from '@openhome-core/util/functional'
import {
  AbilityIndex,
  BinaryGender,
  ConvertStrategies,
  ConvertStrategy,
  ExtraFormIndex,
  Item,
  Language,
  luminescentSupportsExtraForm,
  MetadataSummaryLookup,
  ModernRibbon,
  NatureIndex,
  OhpkmWasm,
  OriginGame,
  OriginGames,
  Pb8LumiWasm,
  Pb8Wasm,
  PkmFormat,
  PokeDate,
  Pokerus,
  SpeciesLookup,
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
import { FourMoves, PKMDate } from '@openhome-core/util/types'
import { convertPokeDate, convertPokeDateOptional } from '@openhome-core/pkm/wasm/convert'
import { ModernRibbons } from '@openhome-core/resources/other'
import * as encryption from '@openhome-core/pkm/util/encryption'

const LUMI_PLUGIN_ID = 'luminescent_platinum'

export default class PB8LUMI implements PluginPKMInterface, WasmPkmInterface {
  public format: PkmFormat = 'PB8LUMI'
  inner: Pb8LumiWasm
  public pluginOrigin?: PluginIdentifier
  public pluginIdentifier: PluginIdentifier = LUMI_PLUGIN_ID
  
  public get selectColor() {
    return OriginGames.pluginColor(LUMI_PLUGIN_ID)
  }

  constructor(arg: Pb8LumiWasm | OHPKM, options: PkmBuildOptions) {
    if (arg instanceof Pb8LumiWasm) {
      this.inner = arg
      this.pluginOrigin = LUMI_PLUGIN_ID
    } else {
      const ohpkmBytes = new Uint8Array(arg.toBytes())

      this.inner = Pb8LumiWasm.fromOhpkmBytes(
        ohpkmBytes,
        options.strategy || ConvertStrategies.getDefault()
      )

      if (arg.pluginOrigin === LUMI_PLUGIN_ID) {
        this.pluginOrigin = LUMI_PLUGIN_ID
      }
    }
  }

  static getFormat(): PkmFormat {
    return 'PB8LUMI' as const
  }

  static getBoxSize() {
    return 344
  }

  static fromBytes(buffer: ArrayBuffer, options: PkmFromBytesOptions = {}): PB8LUMI {
    const byteArray = new Uint8Array(buffer)
    return PB8LUMI.fromWasm(
      options.encrypted ? Pb8LumiWasm.fromEncryptedBytes(byteArray) : Pb8LumiWasm.fromBytes(byteArray)
    )
  }

  static fromOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PB8LUMI> {
    return R.tryFrom(() => new PB8LUMI(ohpkm, { strategy }))
  }

  static fromWasm(pb8: Pb8Wasm): PB8LUMI {
    return new PB8LUMI(pb8, {})
  }

  intoOhpkmWasm(): OhpkmWasm {
    return this.inner.toOhpkm()
  }

  public toBytes() {
    return this.inner.toBytes().buffer as ArrayBuffer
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
  set sanity(value: number) {
    this.inner.sanity = value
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

  get ability() {
    return this.inner.abilityIndex
  }
  set ability(value: AbilityIndex) {
    this.inner.abilityIndex = AbilityIndex.fromIndex(value.index) || value
  }

  get abilityNum() {
    return this.inner.ability_num
  }
  set abilityNum(value: number) {
    this.inner.ability_num = value
  }

  get markings() {
    return this.inner.markings
  }

  get personalityValue() {
    return this.inner.personality_value
  }
  set personalityValue(value: number) {
    this.inner.personality_value = value
  }

  get nature() {
    return this.inner.nature.copy()
  }
  set nature(value: NatureIndex) {
    this.inner.nature = value.copy()
  }

  get statNature() {
    return this.inner.mint_nature.copy()
  }
  set statNature(value: NatureIndex) {
    this.inner.mint_nature = value.copy()
  }

  get isFatefulEncounter() {
    return this.inner.is_fateful_encounter
  }
  set isFatefulEncounter(value: boolean) {
    this.inner.is_fateful_encounter = value
  }

  get gender() {
    return this.inner.gender
  }
  set gender(value: number) {
    this.inner.gender = value
  }

  get formIndex() {
    return this.inner.formIndex
  }

  get evs() {
    return this.inner.evs
  }

  get contest() {
    return this.inner.contest
  }

  get pokerusByte() {
    return this.inner.pokerus.toByte()
  }
  set pokerusByte(value: number) {
    this.inner.pokerus = Pokerus.fromByte(value)
  }

  get contestMemoryCount() {
    return this.inner.contest_memory_count
  }
  set contestMemoryCount(value: number) {
    this.inner.contest_memory_count = value
  }

  get battleMemoryCount() {
    return this.inner.battle_memory_count
  }
  set battleMemoryCount(value: number) {
    this.inner.battle_memory_count = value
  }

  get sociability() {
    return this.inner.sociability
  }
  set sociability(value: number) {
    this.inner.sociability = value
  }

  get heightScalar() {
    return this.inner.height_scalar
  }
  set heightScalar(value: number) {
    this.inner.height_scalar = value
  }

  get weightScalar() {
    return this.inner.weight_scalar
  }
  set weightScalar(value: number) {
    this.inner.weight_scalar = value
  }

  get formArgument() {
    return this.inner.form_argument
  }
  set formArgument(value: number) {
    this.inner.form_argument = value
  }

  get nickname() {
    return this.inner.nickname
  }
  set nickname(value: string) {
    this.inner.nickname = value
  }

  get moves() {
    const moves = Array.from(this.inner.move_indices)
    if (moves.length !== 4) {
      throw new Error(`PB8 WASM struct has move array length of ${moves.length} (expected 4)`)
    }

    return moves as FourMoves
  }
  set moves(value: FourMoves) {
    this.inner.move_indices = new Uint16Array(value)
  }

  get movePP() {
    const movePP = Array.from(this.inner.move_pp)
    if (movePP.length !== 4) {
      throw new Error(`PB8 WASM struct has move PP array length of ${movePP.length} (expected 4)`)
    }

    return movePP as FourMoves
  }
  set movePP(value: FourMoves) {
    this.inner.move_pp = new Uint8Array(value)
  }

  get movePPUps() {
    const movePPUps = Array.from(this.inner.move_pp_ups)
    if (movePPUps.length !== 4) {
      throw new Error(
        `PB8 WASM struct has move PP up array length of ${movePPUps.length} (expected 4)`
      )
    }

    return movePPUps as FourMoves
  }
  set movePPUps(value: FourMoves) {
    this.inner.move_pp_ups = new Uint8Array(value)
  }

  get relearnMoves() {
    const relearnMoves = Array.from(this.inner.move_pp_ups)
    if (relearnMoves.length !== 4) {
      throw new Error(
        `PB8 WASM struct has relearn move array length of ${relearnMoves.length} (expected 4)`
      )
    }
    return relearnMoves as FourMoves
  }
  set relearnMoves(value: FourMoves) {
    this.inner.relearn_move_indices = new Uint16Array(value)
  }

  get ivs() {
    return this.inner.ivs
  }

  get isEgg() {
    return this.inner.is_egg
  }
  set isEgg(value: boolean) {
    this.inner.is_egg = value
  }

  get isNicknamed() {
    return this.inner.is_nicknamed
  }
  set isNicknamed(value: boolean) {
    this.inner.is_nicknamed = value
  }

  get palma() {
    return this.inner.palma
  }
  set palma(value: number) {
    this.inner.palma = value
  }

  get handlerName() {
    return this.inner.handler_name
  }
  set handlerName(value: string) {
    this.inner.handler_name = value
  }

  get handlerGender() {
    return this.inner.handler_gender
  }
  set handlerGender(value: BinaryGender) {
    this.inner.handler_gender = value
  }

  get handlerLanguage() {
    return this.inner.handler_language
  }
  set handlerLanguage(value: Option<Language>) {
    this.inner.handler_language = value
  }

  get isCurrentHandler() {
    return this.inner.is_current_handler
  }
  set isCurrentHandler(value: boolean) {
    this.inner.is_current_handler = value
  }

  get handlerFriendship() {
    return this.inner.handler_friendship
  }
  set handlerFriendship(value: number) {
    this.inner.handler_friendship = value
  }

  get enjoyment() {
    return this.inner.enjoyment
  }
  set enjoyment(value: number) {
    this.inner.enjoyment = value
  }

  get trainerName() {
    return this.inner.trainer_name
  }
  set trainerName(value: string) {
    this.inner.trainer_name = value
  }

  get trainerFriendship() {
    return this.inner.trainer_friendship
  }
  set trainerFriendship(value: number) {
    this.inner.trainer_friendship = value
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

  get hyperTraining() {
    return this.inner.hyperTraining
  }

  get gameOfOrigin() {
    return this.inner.game_of_origin
  }
  set gameOfOrigin(value: OriginGame) {
    this.inner.game_of_origin = value
  }

  get gameOfOriginBattle() {
    return this.inner.game_of_origin_battle
  }
  set gameOfOriginBattle(value: Option<OriginGame>) {
    this.inner.game_of_origin_battle = value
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

  get ribbons() {
    return this.inner.ribbons.map((ribbonName) =>
      ribbonName.endsWith('Ribbon') ? ribbonName.substring(0, ribbonName.length - 7) : ribbonName
    )
  }
  set ribbons(ribbonNames: string[]) {
    this.inner.ribbon_indices = new Uint32Array(
      ribbonNames.map((name) => ModernRibbons.indexOf(name)).filter((idx) => idx !== -1)
    )
  }

  get affixedRibbon() {
    return this.inner.affixed_ribbon
  }
  set affixedRibbon(value: Option<ModernRibbon>) {
    this.inner.affixed_ribbon = value
  }

  get handlerMemory() {
    return this.inner.handlerMemory
  }

  get trainerMemory() {
    return this.inner.trainerMemory
  }

  get trainerGender() {
    return this.inner.trainer_gender
  }
  set trainerGender(value: BinaryGender) {
    this.inner.trainer_gender = value
  }

  get homeTracker() {
    return this.inner.home_tracker
  }
  set homeTracker(value: Option<bigint>) {
    this.inner.home_tracker = value
  }

  public getStats() {
    return this.inner.calculateStats()
  }

  public recalculateStats() {
    this.inner.recalculateStats()
  }

  // wasm recalculates stats anyways
  get stats() {
    return this.getStats()
  }

  public get heldItemName() {
    return Item.fromIndex(this.heldItemIndex)?.name ?? 'None'
  }

  public calculateChecksum() {
    return encryption.get16BitChecksumLittleEndian(this.toBytes(), 0x08, 0x148)
  }

  public refreshChecksum() {
    this.checksum = this.calculateChecksum()
  }

  public toPCBytes() {
    const shuffledBytes = encryption.shuffleBlocksGen89(this.toBytes())
    return encryption.decryptByteArrayGen89(shuffledBytes)
  }

  public getLevel() {
    return this.inner.calculateLevel()
  }

  isShiny() {
    return this.inner.isShiny
  }

  isSquareShiny() {
    return this.inner.isSquareShiny
  }

  public get metadata() {
    return MetadataSummaryLookup(this.inner.nationalDex, this.inner.formIndex)
  }

  public get speciesMetadata() {
    return SpeciesLookup(this.inner.nationalDex)
  }

  static maxValidMove() {
    return 826
  }

  static maxValidBall() {
    return 27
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
