import { type Database } from 'better-sqlite3'
import camelcaseKeys from 'camelcase-keys'
import type { GenderRatio, RegionalForm } from './gen_species_data.ts'

export const speciesGetAllQuery = `-- name: SpeciesGetAll :many
SELECT national_dex, name, level_up_type FROM species`

export interface SpeciesGetAllRow {
  nationalDex: number
  name: any
  levelUpType: any
}

export async function speciesGetAll(database: Database): Promise<SpeciesGetAllRow[]> {
  const stmt = database.prepare<void[], SpeciesGetAllRow>(speciesGetAllQuery)
  const result = stmt.all()
  return result
}

export const formGetByNationalDexQuery = `-- name: FormGetByNationalDex :many
SELECT national_dex, form_index, name, display_name, type1, type2, base_hp, base_attack, base_defense, base_special_attack, base_special_defense, base_speed, ability1, ability2, ability_hidden, egg_group1, egg_group2, gender_ratio, height_decimeters, weight_hectograms, is_base_form, is_mega, is_gmax, is_battle_only, is_sublegendary, is_restricted_legendary, is_ultra_beast, is_paradox, is_mythical, regional, introduced_gen, sprite_name, sprite_row, sprite_col FROM form
WHERE national_dex = :p1`

export interface FormGetByNationalDexArgs {
  nationalDex: number
}

type SqliteBool = 0 | 1

export interface FormGetByNationalDexRow {
  nationalDex: number
  formIndex: number
  name: any
  displayName: any
  type1: string
  type2: string | null
  baseHp: number
  baseAttack: number
  baseDefense: number
  baseSpecialAttack: number
  baseSpecialDefense: number
  baseSpeed: number
  ability1: number
  ability2: number | null
  abilityHidden: number | null
  eggGroup1: any
  eggGroup2: string | null
  genderRatio: GenderRatio
  heightDecimeters: number
  weightHectograms: number
  isBaseForm: SqliteBool
  isMega: SqliteBool
  isGmax: SqliteBool
  isBattleOnly: SqliteBool
  isSublegendary: SqliteBool
  isRestrictedLegendary: SqliteBool
  isUltraBeast: SqliteBool
  isParadox: SqliteBool
  isMythical: SqliteBool
  regional: RegionalForm | null
  introducedGen: number
  spriteName: any
  spriteRow: number
  spriteCol: number
}

export async function formGetByNationalDex(
  database: Database,
  nationalDex: number
): Promise<FormGetByNationalDexRow[]> {
  const stmt = database.prepare(formGetByNationalDexQuery)
  const result = stmt.all({ p1: nationalDex })
  return result as FormGetByNationalDexRow[]
}

export const evolutionsGetByPrevoQuery = `-- name: EvolutionsGetByPrevo :many
SELECT evo_national_dex, evo_form_index, prevo_national_dex, prevo_form_index FROM evolution
WHERE prevo_national_dex = :p1
  AND prevo_form_index = :p2`

export interface EvolutionsGetByPrevoArgs {
  prevoNationalDex: number
  prevoFormIndex: number
}

export interface EvolutionsGetByPrevoRow {
  evoNationalDex: number
  evoFormIndex: number
  prevoNationalDex: number
  prevoFormIndex: number
}

export async function evolutionsGetByPrevo(
  database: Database,
  args: EvolutionsGetByPrevoArgs
): Promise<EvolutionsGetByPrevoRow[]> {
  const stmt = database.prepare(evolutionsGetByPrevoQuery)
  const result = stmt.all({ p1: args.prevoNationalDex, p2: args.prevoFormIndex })
  return result as EvolutionsGetByPrevoRow[]
}

export const evolutionsGetByEvoQuery = `-- name: EvolutionsGetByEvo :one
SELECT evo_national_dex, evo_form_index, prevo_national_dex, prevo_form_index FROM evolution
WHERE evo_national_dex = :p1
  AND evo_form_index = :p2`

export interface EvolutionsGetByEvoArgs {
  evoNationalDex: number
  evoFormIndex: number
}

export interface EvolutionsGetByEvoRow {
  evoNationalDex: number
  evoFormIndex: number
  prevoNationalDex: number
  prevoFormIndex: number
}

export async function evolutionsGetByEvo(
  database: Database,
  args: EvolutionsGetByEvoArgs
): Promise<EvolutionsGetByEvoRow | null> {
  const stmt = database.prepare(evolutionsGetByEvoQuery)
  const result = await stmt.get({ p1: args.evoNationalDex, p2: args.evoFormIndex })
  if (result === undefined) {
    return null
  }
  return result as EvolutionsGetByEvoRow
}

export const moveGetAllQuery = `-- name: MoveGetAll :many
SELECT id, name, accuracy, move_class, generation, power, base_pp, type FROM move`

export interface MoveGetAllRow {
  id: number
  name: any
  accuracy: number | null
  moveClass: any
  generation: any
  power: number | null
  basePp: number
  type: any
}

export async function moveGetAll(database: Database): Promise<MoveGetAllRow[]> {
  const stmt = database.prepare(moveGetAllQuery)
  const result = stmt.all()
  return result as MoveGetAllRow[]
}

export const megaEvolutionGetByBaseFormQuery = `-- name: MegaEvolutionGetByBaseForm :many
SELECT
  national_dex, form_index, base_form_index, mega_stone_id
FROM
  mega_evolution
WHERE
  national_dex = :p1
  AND base_form_index = :p2`

export interface MegaEvolutionGetByBaseFormArgs {
  nationalDex: number
  baseFormIndex: number
}

export interface MegaEvolutionGetByBaseFormRow {
  nationalDex: number
  formIndex: number
  baseFormIndex: number
  megaStoneId: number | null
}

export async function megaEvolutionGetByBaseForm(
  database: Database,
  args: MegaEvolutionGetByBaseFormArgs
): Promise<MegaEvolutionGetByBaseFormRow[]> {
  const stmt = database.prepare(megaEvolutionGetByBaseFormQuery)
  const result = stmt.all({ p1: args.nationalDex, p2: args.baseFormIndex })
  return result as MegaEvolutionGetByBaseFormRow[]
}

export const itemGetAllQuery = `-- name: ItemGetAll :many
SELECT
  id, name
FROM
  item`

export interface ItemGetAllRow {
  id: number
  name: any
}

export async function itemGetAll(database: Database): Promise<ItemGetAllRow[]> {
  const stmt = database.prepare(itemGetAllQuery)
  const result = stmt.all()
  return camelcaseKeys(result) as ItemGetAllRow[]
}

export const itemGen1GetAllQuery = `-- name: ItemGen1GetAll :many
SELECT
  id, modern_id, name
FROM
  item_gen1`

export interface ItemGen1GetAllRow {
  id: number
  modernId: number | null
  name: any
}

export async function itemGen1GetAll(database: Database): Promise<ItemGen1GetAllRow[]> {
  const stmt = database.prepare(itemGen1GetAllQuery)
  const result = stmt.all()
  return camelcaseKeys(result) as ItemGen1GetAllRow[]
}

export const itemGen2GetAllQuery = `-- name: ItemGen2GetAll :many
SELECT
  id, modern_id, name
FROM
  item_gen2`

export interface ItemGen2GetAllRow {
  id: number
  modernId: number | null
  name: any
}

export async function itemGen2GetAll(database: Database): Promise<ItemGen2GetAllRow[]> {
  const stmt = database.prepare(itemGen2GetAllQuery)
  const result = stmt.all()
  return camelcaseKeys(result) as ItemGen2GetAllRow[]
}

export const itemGen3GetAllQuery = `-- name: ItemGen3GetAll :many
SELECT
  id, modern_id, name
FROM
  item_gen3`

export interface ItemGen3GetAllRow {
  id: number
  modernId: number | null
  name: any
}

export async function itemGen3GetAll(database: Database): Promise<ItemGen3GetAllRow[]> {
  const stmt = database.prepare(itemGen3GetAllQuery)
  const result = stmt.all()
  return camelcaseKeys(result) as ItemGen3GetAllRow[]
}

export const itemRadicalRedGetAllQuery = `-- name: ItemRadicalRedGetAll :many
SELECT
  id, modern_id, name
FROM
  item_radical_red`

export const itemPolishedCrystalGetAllQuery = `-- name: ItemPolishedCrystalGetAll :many
SELECT
  id, modern_id, name
FROM
  item_polished_crystal`

export interface ItemRadicalRedGetAllRow {
  id: number
  modernId: number | null
  name: any
}


export interface ItemPolishedCrystalGetAllRow {
  id: number
  modernId: number | null
  name: any
}
export async function itemRadicalRedGetAll(database: Database): Promise<ItemRadicalRedGetAllRow[]> {
  const stmt = database.prepare(itemRadicalRedGetAllQuery)
  const result = stmt.all()
  return camelcaseKeys(result) as ItemRadicalRedGetAllRow[]
}

export async function itemPolishedCrystalGetAll(database: Database): Promise<ItemPolishedCrystalGetAllRow[]> {
  const stmt = database.prepare(itemPolishedCrystalGetAllQuery)
  const result = stmt.all()
  return camelcaseKeys(result) as ItemPolishedCrystalGetAllRow[]
}


export const itemUnboundGetAllQuery = `-- name: ItemUnboundGetAll :many
SELECT
  id, modern_id, name
FROM
  item_unbound`

export const itemEmeraldExpnGetAllQuery = `-- name: ItemEmeraldExpnGetAll :many
SELECT
  id, modern_id, name
FROM
  item_emerald_expn`

export interface ItemUnboundGetAllRow {
  id: number
  modernId: number | null
  name: any
}

export interface ItemEmeraldExpnGetAllRow {
  id: number
  modernId: number | null
  name: any
}

export async function itemUnboundGetAll(database: Database): Promise<ItemUnboundGetAllRow[]> {
  const stmt = database.prepare(itemUnboundGetAllQuery)
  const result = stmt.all()
  return camelcaseKeys(result) as ItemUnboundGetAllRow[]
}

export async function itemEmeraldExpnGetAll(
  database: Database
): Promise<ItemEmeraldExpnGetAllRow[]> {
  const stmt = database.prepare(itemEmeraldExpnGetAllQuery)
  const result = stmt.all()
  return camelcaseKeys(result) as ItemEmeraldExpnGetAllRow[]
}

export const megaEvolutionGetAllQuery = `-- name: MegaEvolutionGetAll :many
SELECT
  national_dex, form_index, base_form_index, mega_stone_id
FROM
  mega_evolution`

export interface MegaEvolutionGetAllRow {
  nationalDex: number
  formIndex: number
  baseFormIndex: number
  megaStoneId: number | null
}

export async function megaEvolutionGetAll(database: Database): Promise<MegaEvolutionGetAllRow[]> {
  const stmt = database.prepare(megaEvolutionGetAllQuery)
  const result = stmt.all()
  return camelcaseKeys(result) as MegaEvolutionGetAllRow[]
}
