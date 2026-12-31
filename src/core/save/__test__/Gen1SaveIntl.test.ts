import { bytesToPKM } from '@openhome-core/pkm/FileImport'
import { OHPKM } from '@openhome-core/pkm/OHPKM'
import PK1 from '@openhome-core/pkm/PK1'
import { R } from '@openhome-core/util/functional'
import { ConvertStrategies, ConvertStrategy } from '@pkm-rs/pkg'
import assert, { fail } from 'assert'
import fs from 'fs'
import path from 'path'
import { beforeAll, expect, test } from 'vitest'
import { Gen1IntlSave } from '../Gen1IntlSave'
import { buildUnknownSaveFile } from '../util/load'
import { EMPTY_SAVE_PARAMS } from '../util/path'
import { initializeWasm } from './init'

let blueSaveFile: Gen1IntlSave
let slowbroOH: OHPKM

beforeAll(initializeWasm)

function pkmTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'pkm-files', ...pathElements)
}

function saveTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'save-files', 'gen1', ...pathElements)
}

beforeAll(() => {
  const result = buildUnknownSaveFile(
    new Uint8Array(fs.readFileSync(saveTestFilePath('blue.sav'))),
    [Gen1IntlSave],
    EMPTY_SAVE_PARAMS
  )

  assert(R.isOk(result))

  blueSaveFile = result.data as Gen1IntlSave

  slowbroOH = bytesToPKM(
    new Uint8Array(fs.readFileSync(pkmTestFilePath('ohpkm', 'slowbro.ohpkm'))),
    'OHPKM'
  ) as OHPKM
})

test('pc box decoded correctly', () => {
  expect(blueSaveFile.getMonAt(7, 0)?.nickname).toEqual('KABUTOPS')
  expect(blueSaveFile.getMonAt(7, 1)?.nickname).toEqual('AERODACTYL')
  expect(blueSaveFile.getMonAt(7, 9)?.nickname).toEqual('MEWTWO')
  expect(blueSaveFile.getMonAt(7, 10)?.nickname).toEqual('MEW')
})

test('removing mon shifts others in box', () => {
  const result1 = buildUnknownSaveFile(
    new Uint8Array(blueSaveFile.bytes),
    [Gen1IntlSave],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result1)) {
    fail(result1.error)
  }

  const modifiedSaveFile1 = result1.data as Gen1IntlSave

  modifiedSaveFile1.setMonAt(7, 0, undefined)
  modifiedSaveFile1.updatedBoxSlots.push({ box: 7, boxSlot: 0 })
  modifiedSaveFile1.prepareForSaving()

  const result2 = buildUnknownSaveFile(
    new Uint8Array(modifiedSaveFile1.bytes),
    [Gen1IntlSave],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result2)) {
    fail(result2.error)
  }

  const modifiedSaveFile2 = result2.data as Gen1IntlSave

  expect(modifiedSaveFile2.getMonAt(7, 0)?.nickname).toEqual('AERODACTYL')
  expect(modifiedSaveFile2.getMonAt(7, 9)?.nickname).toEqual('MEW')
  expect(modifiedSaveFile2.getMonAt(7, 10)).toEqual(undefined)
})

test('inserting mon works', () => {
  const result1 = buildUnknownSaveFile(
    new Uint8Array(blueSaveFile.bytes),
    [Gen1IntlSave],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result1)) {
    fail(result1.error)
  }
  const modifiedSaveFile1 = result1.data as Gen1IntlSave
  modifiedSaveFile1.setMonAt(
    7,
    11,
    R.assert(PK1.fromOhpkm(slowbroOH, ConvertStrategies.getDefault()))
  )
  modifiedSaveFile1.updatedBoxSlots.push({ box: 7, boxSlot: 0 })
  modifiedSaveFile1.prepareForSaving()

  const result2 = buildUnknownSaveFile(
    new Uint8Array(modifiedSaveFile1.bytes),
    [Gen1IntlSave],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result2)) {
    fail(result2.error)
  }

  const modifiedSaveFile2 = result2.data as Gen1IntlSave

  expect(modifiedSaveFile2.getMonAt(7, 0)?.nickname).toEqual('KABUTOPS')
  expect(modifiedSaveFile2.getMonAt(7, 10)?.nickname).toEqual('MEW')
  expect(modifiedSaveFile2.getMonAt(7, 11)?.nickname).toEqual('SLOWBRO')
})

test('inserting mon with game capitalization gives correct nickname', () => {
  const result1 = buildUnknownSaveFile(
    new Uint8Array(blueSaveFile.bytes),
    [Gen1IntlSave],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result1)) {
    fail(result1.error)
  }
  const modifiedSaveFile1 = result1.data as Gen1IntlSave

  const modernStrategy: ConvertStrategy = {
    ...ConvertStrategies.getDefault(),
    nickname__capitalization: 'Modern',
  }
  modifiedSaveFile1.setMonAt(7, 11, R.assert(PK1.fromOhpkm(slowbroOH, modernStrategy)))
  modifiedSaveFile1.updatedBoxSlots.push({ box: 7, boxSlot: 0 })
  modifiedSaveFile1.prepareForSaving()

  const result2 = buildUnknownSaveFile(
    new Uint8Array(modifiedSaveFile1.bytes),
    [Gen1IntlSave],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result2)) {
    fail(result2.error)
  }

  const modifiedSaveFile2 = result2.data as Gen1IntlSave

  expect(modifiedSaveFile2.getMonAt(7, 11)?.nickname).toEqual('Slowbro')
})
