import { PK2 } from '@openhome-core/pkm'
import { bytesToPKM } from '@openhome-core/pkm/FileImport'
import { OHPKM } from '@openhome-core/pkm/OHPKM'
import { R } from '@openhome-core/util/functional'
import { ConvertStrategies, ConvertStrategy } from '@pkm-rs/pkg'
import fs from 'fs'
import path from 'path'
import { beforeAll, expect, test } from 'vitest'
import { G2SAV } from '../G2SAV'
import { buildUnknownSaveFile } from '../util/load'
import { EMPTY_SAVE_PARAMS } from '../util/path'
import { initializeWasm } from './init'

beforeAll(initializeWasm)

function pkmTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'pkm-files', ...pathElements)
}

function saveTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'save-files', 'gen2', ...pathElements)
}

let crystalSaveFile: G2SAV
let slowbroOH: OHPKM

beforeAll(async () => {
  await initializeWasm()
  const result = buildUnknownSaveFile(
    new Uint8Array(fs.readFileSync(saveTestFilePath('crystal.sav'))),
    [G2SAV],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result)) {
    throw result.error
  }

  crystalSaveFile = result.data as G2SAV

  const slowpokeBytes = fs.readFileSync(pkmTestFilePath('ohpkm', 'slowbro.ohpkm'))
  slowbroOH = bytesToPKM(new Uint8Array(slowpokeBytes), 'OHPKM') as OHPKM
})

test('pc box decoded correctly', () => {
  expect(crystalSaveFile.boxes[9].boxSlots[0]?.nickname).toEqual('AMPHAROS')
  expect(crystalSaveFile.boxes[9].boxSlots[1]?.nickname).toEqual('BELLOSSOM')
  expect(crystalSaveFile.boxes[9].boxSlots[18]?.nickname).toEqual('SLOWKING')
  expect(crystalSaveFile.boxes[9].boxSlots[19]?.nickname).toEqual('MISDREAVUS')
})

test('removing mon shifts others in box', () => {
  const result1 = buildUnknownSaveFile(
    new Uint8Array(crystalSaveFile.bytes),
    [G2SAV],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result1)) {
    throw Error(result1.error)
  }

  const modifiedSaveFile1 = result1.data as G2SAV

  modifiedSaveFile1.boxes[9].boxSlots[0] = undefined
  modifiedSaveFile1.updatedBoxSlots.push({ box: 9, boxSlot: 0 })
  modifiedSaveFile1.prepareForSaving()

  const result2 = buildUnknownSaveFile(
    new Uint8Array(modifiedSaveFile1.bytes),
    [G2SAV],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result2)) {
    throw Error(result2.error)
  }

  const modifiedSaveFile2 = result2.data as G2SAV

  expect(modifiedSaveFile2.boxes[9].boxSlots[0]?.nickname).toEqual('BELLOSSOM')
  expect(modifiedSaveFile2.boxes[9].boxSlots[18]?.nickname).toEqual('MISDREAVUS')
  expect(modifiedSaveFile2.boxes[9].boxSlots[19]).toEqual(undefined)
})

test('inserting mon works', () => {
  const result1 = buildUnknownSaveFile(
    new Uint8Array(crystalSaveFile.bytes),
    [G2SAV],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result1)) {
    throw Error(result1.error)
  }

  const modifiedSaveFile1 = result1.data as G2SAV

  modifiedSaveFile1.boxes[13].boxSlots[17] = R.assert(
    PK2.fromOhpkm(slowbroOH, ConvertStrategies.getDefault())
  )
  modifiedSaveFile1.updatedBoxSlots.push({ box: 13, boxSlot: 0 })
  modifiedSaveFile1.prepareForSaving()

  const result2 = buildUnknownSaveFile(
    new Uint8Array(modifiedSaveFile1.bytes),
    [G2SAV],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result2)) {
    throw Error(result2.error)
  }

  const modifiedSaveFile2 = result2.data as G2SAV

  expect(modifiedSaveFile2.boxes[13].boxSlots[0]?.nickname).toEqual('UNOWN')
  expect(modifiedSaveFile2.boxes[13].boxSlots[16]?.nickname).toEqual('WIGGLYTUFF')
  expect(modifiedSaveFile2.boxes[13].boxSlots[17]?.nickname).toEqual('SLOWBRO')
})

test('inserting mon with game capitalization gives correct nickname', () => {
  const result1 = buildUnknownSaveFile(
    new Uint8Array(crystalSaveFile.bytes),
    [G2SAV],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result1)) {
    throw Error(result1.error)
  }

  const modifiedSaveFile1 = result1.data as G2SAV

  const modernStrategy: ConvertStrategy = {
    ...ConvertStrategies.getDefault(),
    nickname__capitalization: 'Modern',
  }
  modifiedSaveFile1.boxes[13].boxSlots[17] = R.assert(PK2.fromOhpkm(slowbroOH, modernStrategy))
  modifiedSaveFile1.updatedBoxSlots.push({ box: 13, boxSlot: 0 })
  modifiedSaveFile1.prepareForSaving()

  const result2 = buildUnknownSaveFile(
    new Uint8Array(modifiedSaveFile1.bytes),
    [G2SAV],
    EMPTY_SAVE_PARAMS
  )

  if (R.isErr(result2)) {
    throw Error(result2.error)
  }

  const modifiedSaveFile2 = result2.data as G2SAV

  expect(modifiedSaveFile2.boxes[13].boxSlots[17]?.nickname).toEqual('Slowbro')
})
