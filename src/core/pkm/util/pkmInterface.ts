import { PkmOrOhpkmFormat } from '@openhome-core/pkm/util'
import { Move } from '@openhome-core/resources'
import { PluginIdentifier } from '@openhome-core/tauri/spectaCommands'
import { MonTag } from '@openhome-ui/util/tags'
import {
  AbilityIndex,
  BinaryGender,
  ContestStats,
  ExtraFormIndex,
  FormMetadata,
  Gender,
  Geolocations,
  HyperTraining,
  Language,
  NatureIndex,
  PlusMoveFlags,
  ShinyLeaves,
  StatsPreSplit,
  TeraType,
  TrainerMemory,
} from '@pkm-rs/pkg'
import * as types from '../../util/types'
import { FourMoves, Markings } from '../../util/types'

export interface AllPKMFields {
  format: PkmOrOhpkmFormat
  ability?: AbilityIndex
  abilityNum?: number
  affixedRibbon?: number | undefined
  alphaMove?: number
  avs?: types.Stats
  readonly ball?: number
  battleMemoryCount?: number
  canGigantamax?: boolean
  readonly checksum?: number
  consoleRegion?: number
  readonly contest?: ContestStats
  contestMemoryCount?: number
  country?: number
  // User-defined display color for this Pokemon in boxes (CSS color string)
  displayColor?: string
  dvs?: StatsPreSplit
  dynamaxLevel?: number
  eggDate?: types.PKMDate | undefined
  eggLocationIndex?: number
  encounterType?: number
  encryptionConstant?: number
  enjoyment?: number
  evs?: types.Stats
  evsG12?: StatsPreSplit
  exp: number
  extraFormIndex?: ExtraFormIndex
  favorite?: boolean
  flag2LA?: boolean
  formArgument?: number
  formIndex: number
  fullness?: number
  readonly gameOfOrigin: number
  gameOfOriginBattle?: number
  readonly gender?: Gender
  readonly geolocations?: Geolocations
  gvs?: types.Stats
  handlerAffection?: number
  handlerFriendship?: number
  handlerGender?: BinaryGender
  handlerID?: number
  handlerLanguage?: number
  handlerMemory?: TrainerMemory
  handlerName?: string
  heightScalar?: number
  heldItemIndex: number
  homeTracker?: bigint
  readonly hyperTraining?: HyperTraining
  isAlpha?: boolean
  isCurrentHandler?: boolean
  isEgg?: boolean
  readonly isFatefulEncounter?: boolean
  isNicknamed?: boolean
  isNoble?: boolean
  isNsPokemon?: boolean
  isShadow?: boolean
  readonly ivs?: types.Stats
  language: Language
  level?: number
  markings?: Markings
  masterFlagsLA?: Uint8Array
  readonly metDate?: types.PKMDate | undefined
  readonly metLevel?: number
  readonly metLocationIndex?: number
  readonly metTimeOfDay?: number
  moveFlagsLA?: Uint8Array
  movePP: FourMoves
  movePPUps: FourMoves
  moves: FourMoves
  nationalDex: number
  nature?: NatureIndex
  notes?: string
  nickname: string
  obedienceLevel?: number
  performance?: number
  personalityValue?: number
  // pluginIdentifier is the plugin identifier corresponding to the PKM format, regardless of if the Pokémon was originally from that game
  pluginIdentifier?: PluginIdentifier
  // pluginOrigin is the plugin identifier of the game the Pokémon originally came from, which will be different than pluginIdentifier if the mon was transferred from a different game
  pluginOrigin?: PluginIdentifier
  pokeStarFame?: number
  pokerusByte?: number
  region?: number
  relearnMoves?: FourMoves
  resortEventStatus?: number
  ribbons?: string[]
  sanity?: number
  scale?: number
  secretID: number
  secretSuperTrainingComplete?: boolean
  secretSuperTrainingUnlocked?: boolean
  shinyLeaves?: ShinyLeaves
  sociability?: number
  statLevel?: number
  statNature?: NatureIndex
  stats?: types.Stats
  statusCondition?: number
  superTrainingDistFlags?: number
  superTrainingFlags?: number
  tags?: MonTag[]
  readonly teraTypeOriginal?: TeraType
  readonly teraTypeOverride?: TeraType
  tmFlagsLzaBase?: Uint8Array
  tmFlagsLzaDlc?: Uint8Array
  tmMovesLza?: Move[]
  plusMoveFlags?: PlusMoveFlags
  plusMovesLza?: Move[]
  tmFlagsSV?: Uint8Array
  tmMovesSv?: Move[]
  tmFlagsSVDLC?: Uint8Array
  tmMovesSVDLC?: Move[]
  trFlagsSwSh?: Uint8Array
  trMovesSwSh?: Move[]
  trainerAffection?: number
  trainerFriendship?: number
  trainerGender: BinaryGender
  readonly trainerID: number
  trainerMemory?: TrainerMemory
  trainerName: string
  trainingBag?: number
  trainingBagHits?: number
  tutorFlagsLA?: Uint8Array
  tutorMovesLa?: Move[]
  unknownA0?: number
  unknownF3?: number
  weightScalar?: number
  heightDeviation?: number
  weightDeviation?: number
  heldItemName: string
  getLevel: () => number
  calculateChecksum?: () => number
  refreshChecksum?: () => void
  isShiny: () => boolean
  isSquareShiny: () => boolean

  metadata?: FormMetadata

  originalBytes?: ArrayBuffer

  toBytes: ((_options?: types.ToBytesOptions) => ArrayBuffer) | (() => ArrayBuffer)
  extraDisplayFields?: () => Record<string, string | number | boolean>
  free?: () => void
}

export type FormatPkm = { format: PkmOrOhpkmFormat }

export type PkmFormSpecifiers = {
  nationalDex: number
  formIndex: number
  extraFormIndex?: ExtraFormIndex
}

export type FormSpecifiersForFormat = PkmFormSpecifiers & FormatPkm

export type DisplayDataOhpkm = {
  tags?: MonTag[]
  notes?: string
  displayColor?: string
}

export type ContestDataPkm = {
  contest?: ContestStats
}

export type FourMovesPkm = {
  movePP: FourMoves
  movePPUps: FourMoves
  moves: FourMoves
}

export type LevelPkm = {
  getLevel: () => number
}
