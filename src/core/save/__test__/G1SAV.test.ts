import { bytesToPKM } from '@openhome-core/pkm/FileImport'
import { OHPKM } from '@openhome-core/pkm/OHPKM'
import PK1 from '@openhome-core/pkm/PK1_JS'
import { R } from '@openhome-core/util/functional'
import { ConvertStrategies, ConvertStrategy } from '@pkm-rs/pkg'
import assert, { fail } from 'assert'
import fs from 'fs'
import path from 'path'
import { beforeAll, expect, test } from 'vitest'
import { G1SAV } from '../G1SAV'
import { buildUnknownSaveFile } from '../util/load'
import { emptyPathData } from '../util/path'
import { initializeWasm } from './init'

let blueSaveFile: G1SAV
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
    emptyPathData,
    new Uint8Array(fs.readFileSync(saveTestFilePath('blue.sav'))),
    [G1SAV]
  )

  assert(R.isOk(result))

  blueSaveFile = result.data as G1SAV

  slowbroOH = bytesToPKM(
    new Uint8Array(fs.readFileSync(pkmTestFilePath('ohpkm', 'slowbro.ohpkm'))),
    'OHPKM'
  ) as OHPKM
})

test('pc box decoded correctly', () => {
  expect(blueSaveFile.boxes[7].boxSlots[0]?.nickname).toEqual('KABUTOPS')
  expect(blueSaveFile.boxes[7].boxSlots[1]?.nickname).toEqual('AERODACTYL')
  expect(blueSaveFile.boxes[7].boxSlots[9]?.nickname).toEqual('MEWTWO')
  expect(blueSaveFile.boxes[7].boxSlots[10]?.nickname).toEqual('MEW')
})

test('removing mon shifts others in box', () => {
  const result1 = buildUnknownSaveFile(emptyPathData, new Uint8Array(blueSaveFile.bytes), [G1SAV])

  if (R.isErr(result1)) {
    fail(result1.error)
  }

  const modifiedSaveFile1 = result1.data as G1SAV

  modifiedSaveFile1.boxes[7].boxSlots[0] = undefined
  modifiedSaveFile1.updatedBoxSlots.push({ box: 7, boxSlot: 0 })
  modifiedSaveFile1.prepareForSaving()

  const result2 = buildUnknownSaveFile(emptyPathData, new Uint8Array(modifiedSaveFile1.bytes), [
    G1SAV,
  ])

  if (R.isErr(result2)) {
    fail(result2.error)
  }

  const modifiedSaveFile2 = result2.data as G1SAV

  expect(modifiedSaveFile2.boxes[7].boxSlots[0]?.nickname).toEqual('AERODACTYL')
  expect(modifiedSaveFile2.boxes[7].boxSlots[9]?.nickname).toEqual('MEW')
  expect(modifiedSaveFile2.boxes[7].boxSlots[10]).toEqual(undefined)
})

test('inserting mon works', () => {
  const result1 = buildUnknownSaveFile(emptyPathData, new Uint8Array(blueSaveFile.bytes), [G1SAV])

  if (R.isErr(result1)) {
    fail(result1.error)
  }
  const modifiedSaveFile1 = result1.data as G1SAV

  modifiedSaveFile1.boxes[7].boxSlots[11] = R.assert(
    PK1.fromOhpkm(slowbroOH, ConvertStrategies.getDefault())
  )
  modifiedSaveFile1.updatedBoxSlots.push({ box: 7, boxSlot: 0 })
  modifiedSaveFile1.prepareForSaving()

  const result2 = buildUnknownSaveFile(emptyPathData, new Uint8Array(modifiedSaveFile1.bytes), [
    G1SAV,
  ])

  if (R.isErr(result2)) {
    fail(result2.error)
  }

  const modifiedSaveFile2 = result2.data as G1SAV

  expect(modifiedSaveFile2.boxes[7].boxSlots[0]?.nickname).toEqual('KABUTOPS')
  expect(modifiedSaveFile2.boxes[7].boxSlots[10]?.nickname).toEqual('MEW')
  expect(modifiedSaveFile2.boxes[7].boxSlots[11]?.nickname).toEqual('SLOWBRO')
})

test('inserting mon with game capitalization gives correct nickname', () => {
  const result1 = buildUnknownSaveFile(emptyPathData, new Uint8Array(blueSaveFile.bytes), [G1SAV])

  if (R.isErr(result1)) {
    fail(result1.error)
  }
  const modifiedSaveFile1 = result1.data as G1SAV

  const modernStrategy: ConvertStrategy = {
    ...ConvertStrategies.getDefault(),
    nickname__capitalization: 'Modern',
  }
  modifiedSaveFile1.boxes[7].boxSlots[11] = R.assert(PK1.fromOhpkm(slowbroOH, modernStrategy))
  modifiedSaveFile1.updatedBoxSlots.push({ box: 7, boxSlot: 0 })
  modifiedSaveFile1.prepareForSaving()

  const result2 = buildUnknownSaveFile(emptyPathData, new Uint8Array(modifiedSaveFile1.bytes), [
    G1SAV,
  ])

  if (R.isErr(result2)) {
    fail(result2.error)
  }

  const modifiedSaveFile2 = result2.data as G1SAV

  expect(modifiedSaveFile2.boxes[7].boxSlots[11]?.nickname).toEqual('Slowbro')
})
