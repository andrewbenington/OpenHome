import { BinaryGender, ContestStats, ConvertStrategies, MetadataSummaryLookup, OhpkmWasm, OriginGame, Pk3ExpnWasm, SpeciesLookup } from "@pkm-rs/pkg"
import { PluginPKMInterface, RomHackFormat } from "../interfaces"
import { PkmBuildOptions, PkmFromBytesOptions } from "../types"
import { OHPKM } from "../OHPKM"
import { ConvertStrategy, PluginIdentifier } from "@openhome-core/tauri/spectaCommands"
import { Errorable, Option, R } from "@openhome-core/util/functional"
import { FourMoves, Stats, ToBytesOptions } from "@openhome-core/util/types"

const FORMAT = 'PK3EmeraldExpn' as const
const PLUGIN_ID = 'emerald_expn'

export default class PK3EmeraldExpn implements PluginPKMInterface {
    format = FORMAT
    pluginIdentifier: PluginIdentifier = PLUGIN_ID
    selectColor = '#50C878'
    inner: Pk3ExpnWasm

    static getFormat() {
        return FORMAT
    }

    getPluginIdentifier(): PluginIdentifier {
        return PLUGIN_ID
    }

    getFormat(): RomHackFormat {
        return FORMAT
    }

    constructor(arg: Pk3ExpnWasm | OHPKM, options: PkmBuildOptions) {
        if (arg instanceof Pk3ExpnWasm) {
            this.inner = arg
        } else {
            const ohpkmBytes = new Uint8Array(arg.toBytes())

            this.inner = Pk3ExpnWasm.fromOhpkmBytes(
                ohpkmBytes,
                options.strategy || ConvertStrategies.getDefault()
            )
        }
    }

    static fromBytes(buffer: ArrayBuffer, options: PkmFromBytesOptions = {}): PK3EmeraldExpn {
        const bytes = new Uint8Array(buffer)
        const pk3ExpnWasm = options.encrypted ? Pk3ExpnWasm.fromEncryptedBytes(bytes) : Pk3ExpnWasm.fromBytes(bytes)
        return PK3EmeraldExpn.fromWasm(pk3ExpnWasm)
    }

    static fromSlotBytes(buffer: ArrayBuffer): Option<PK3EmeraldExpn> {
        const bytes = new Uint8Array(buffer)
        const inner = Pk3ExpnWasm.fromSlotBytes(bytes)
        return inner ? PK3EmeraldExpn.fromWasm(inner) : undefined
    }

    static fromOhpkm(ohpkm: OHPKM, strategy: ConvertStrategy): Errorable<PK3EmeraldExpn> {
        return R.tryFrom(() => new PK3EmeraldExpn(ohpkm, { strategy }))
    }

    static fromWasm(pk3Expn: Pk3ExpnWasm): PK3EmeraldExpn {
        return new PK3EmeraldExpn(pk3Expn, {})
    }

    intoOhpkmWasm(): OhpkmWasm {
        return this.inner.toOhpkm()
    }

    toBytes(options?: ToBytesOptions): ArrayBuffer {
        return options?.includeExtraFields
            ? (this.inner.toPartyBytes().buffer as ArrayBuffer)
            : (this.inner.toBoxBytes().buffer as ArrayBuffer)
    }

    get checksum() {
        return this.inner.checksum
    }

    get nationalDex() {
        return this.inner.nationalDex
    }
    set nationalDex(value: number) {
        try {
            this.inner.nationalDex = value
        } catch (e) {
            console.error(`invalid dex number ${value} for PK3EmeraldExpn: ${e}`)
        }
    }

    get heldItemIndex() {
        return this.inner.heldItemIndex
    }
    set heldItemIndex(value: number) {
        this.inner.heldItemIndex = value
    }

    get formIndex() {
        return this.inner.formIndex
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

    get gender() {
        return this.inner.gender
    }
    set gender(value: number) {
        this.inner.gender = value
    }

    get abilityNum() {
        return this.inner.abilityNum
    }
    set abilityNum(value: number) {
        this.inner.abilityNum = value
    }

    get nature() {
        return this.inner.nature.copy()
    }

    get evs() {
        return this.inner.evs
    }
    set evs(value: Stats) {
        this.inner.evs = value
    }

    get contest() {
        return this.inner.contest
    }
    set contest(value: ContestStats) {
        this.inner.contest = value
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
            throw new Error(`PK3EmeraldExpn WASM struct has move array length of ${moves.length} (expected 4)`)
        }

        return moves as FourMoves
    }
    set moves(value: FourMoves) {
        this.inner.move_indices = new Uint16Array(value)
    }

    get movePP() {
        const movePP = Array.from(this.inner.move_pp)
        if (movePP.length !== 4) {
            throw new Error(`PK3EmeraldExpn WASM struct has move PP array length of ${movePP.length} (expected 4)`)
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
                `PK3EmeraldExpn WASM struct has move PP up array length of ${movePPUps.length} (expected 4)`
        )
        }

        return movePPUps as FourMoves
    }
    set movePPUps(value: FourMoves) {
        this.inner.move_pp_ups = new Uint8Array(value)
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
        return this.inner.isNicknamed
    }

    get trainerName() {
        return this.inner.trainerName
    }
    set trainerName(value: string) {
        this.inner.trainerName = value
    }

    get trainerFriendship() {
        return this.inner.trainer_friendship
    }
    set trainerFriendship(value: number) {
        this.inner.trainer_friendship = value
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

    get ribbons() {
        return this.inner.ribbons.map((ribbonName) =>
            ribbonName.endsWith('Ribbon') ? ribbonName.substring(0, ribbonName.length - 7) : ribbonName
        )
    }
    set ribbons(ribbonNames: string[]) {
        this.inner.ribbons = ribbonNames.map((r) => `${r} Ribbon`)
    }

    get trainerGender() {
        return this.inner.trainer_gender
    }
    set trainerGender(value: BinaryGender) {
        this.inner.trainer_gender = value
    }

    get heldItemName() {
        return this.inner.heldItemName ?? 'None'
    }

    public getLevel() {
        return this.speciesMetadata?.calculateLevel(this.exp) ?? 1
    }

    public getStats() {
        return this.inner.calculateStats()
    }

    public recalculateStats() {
        this.inner.recalculateStats()
    }

    isShiny() {
        return this.inner.isShiny
    }

    isSquareShiny() {
        return false
    }

    public get metadata() {
        return MetadataSummaryLookup(this.nationalDex, this.formIndex)
    }

    public get speciesMetadata() {
        return SpeciesLookup(this.nationalDex)
    }

    static maxValidMove() {
        return 919  // Malignant Chain
    }

    static maxValidBall() {
        return 27  // Strange
    }
}
