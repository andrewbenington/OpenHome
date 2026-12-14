import { PKMInterface } from '@openhome-core/pkm/interfaces'
import { OHPKM } from '@openhome-core/pkm/OHPKM'
import { NationalDex } from '@openhome-core/resources/consts/NationalDex'
import { Errorable, R } from '@openhome-core/util/functional'
import {
  ConvertStrategies,
  ConvertStrategy,
  MetadataSummaryLookup,
  OhpkmWasm,
  OriginGame,
  Pk1IntlWasm,
  SpeciesLookup,
} from '@pkm-rs/pkg'
import { FourMoves, ToBytesOptions } from '../util/types'
import { PkmBuildOptions, PkmFromBytesOptions } from './types'

export default class PK1INTL implements PKMInterface {
  static getFormat() {
    return 'PK1' as const
  }
  format = 'PK1' as const
  inner: Pk1IntlWasm

  constructor(arg: Pk1IntlWasm | OHPKM, options: PkmBuildOptions) {
    if (arg instanceof Pk1IntlWasm) {
      this.inner = arg
    } else {
      const ohpkmBytes = new Uint8Array(arg.toBytes())

      this.inner = Pk1IntlWasm.fromOhpkmBytes(
        ohpkmBytes,
        options.strategy || ConvertStrategies.getDefault()
      )
    }
  }

  static fromBytes(buffer: ArrayBuffer, _options: PkmFromBytesOptions = {}): PK1INTL {
    const bytes = new Uint8Array(buffer)
    return PK1INTL.fromWasm(Pk1IntlWasm.fromPk1FileBytes(bytes, undefined))
  }

  static fromOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PK1INTL> {
    return R.tryFrom(() => new PK1INTL(ohpkm, { strategy }))
  }

  static fromWasm(pk1intl: Pk1IntlWasm): PK1INTL {
    return new PK1INTL(pk1intl, {})
  }

  intoOhpkmWasm(): OhpkmWasm {
    return this.inner.toOhpkm()
  }

  toBytes(_options?: ToBytesOptions): ArrayBuffer {
    return this.inner.toPk1FileBytes().buffer as ArrayBuffer
  }

  get nationalDex() {
    return this.inner.nationalDex
  }

  get heldItemIndex() {
    return this.inner.heldItemIndex ?? 0
  }

  get trainerID() {
    return this.inner.trainer_id
  }
  set trainerID(value: number) {
    this.inner.trainer_id = value
  }

  get secretID() {
    return 0
  }

  get exp() {
    return this.inner.exp
  }
  set exp(value: number) {
    this.inner.exp = value
  }

  get isFatefulEncounter() {
    return this.inner.isFatefulEncounter
  }

  get gender() {
    return this.inner.gender
  }

  get formIndex() {
    return this.inner.formIndex
  }

  get evsG12() {
    return this.inner.evs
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
      throw new Error(`PK1INTL WASM struct has move array length of ${moves.length} (expected 4)`)
    }

    return moves as FourMoves
  }
  set moves(value: FourMoves) {
    this.inner.move_indices = new Uint16Array(value)
  }

  get movePP() {
    const movePP = Array.from(this.inner.move_pp)
    if (movePP.length !== 4) {
      throw new Error(
        `PK1INTL WASM struct has move PP array length of ${movePP.length} (expected 4)`
      )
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
        `PK7 WASM struct has move PP up array length of ${movePPUps.length} (expected 4)`
      )
    }

    return movePPUps as FourMoves
  }
  set movePPUps(value: FourMoves) {
    this.inner.move_pp_ups = new Uint8Array(value)
  }

  get dvs() {
    return this.inner.dvs
  }

  get isNicknamed() {
    return this.inner.isNicknamed
  }

  get trainerName() {
    return this.inner.trainerName
  }

  set trainerName(v: string) {
    this.inner.trainerName = v
  }

  get trainerFriendship() {
    return this.inner.pikachu_friendship
  }

  get gameOfOrigin() {
    return this.inner.origin_game
  }
  set gameOfOrigin(value: OriginGame) {
    this.inner.origin_game = value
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

  get currentHP() {
    return this.inner.current_hp
  }

  get trainerGender() {
    return this.inner.trainerGender
  }

  get heldItemName() {
    return this.inner.heldItemName ?? 'None'
  }

  public toPCBytes() {
    this.toBytes()
  }

  public getLevel() {
    return this.speciesMetadata?.calculateLevel(this.exp) ?? 1
  }

  public isValid(): boolean {
    return this.nationalDex > 0 && this.nationalDex <= NationalDex.Deoxys
  }

  public getStats() {
    return this.inner.calculateStats()
  }

  isShiny() {
    return this.inner.isShiny()
  }

  isSquareShiny() {
    return this.inner.isSquareShiny()
  }

  public get metadata() {
    return MetadataSummaryLookup(this.nationalDex, this.formIndex)
  }

  public get speciesMetadata() {
    return SpeciesLookup(this.nationalDex)
  }

  static maxValidMove() {
    return 165
  }

  static maxValidBall() {
    return 0
  }
}
