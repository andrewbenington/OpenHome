import { G1SAVJP } from '@openhome-core/save/G1SAVJP'
import { emptyPathData } from '@openhome-core/save/util/path'
import { R } from '@openhome-core/util/functional'
import { ConvertStrategies, Language } from '@pkm-rs/pkg'
import fs from 'fs'
import { assert } from 'node:console'
import { TextDecoder } from 'node:util' // (ESM style imports)
import path from 'path'
import { beforeAll, describe, expect, test } from 'vitest'
import { OHPKM } from '../OHPKM'
import PK1 from '../PK1'
import { initializeWasm } from './init'
;(global as any).TextDecoder = TextDecoder

beforeAll(initializeWasm)

function pkmTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'pkm-files', ...pathElements)
}

function pkmTestFileBytes(...pathElements: string[]): Uint8Array<ArrayBuffer> {
  return new Uint8Array(fs.readFileSync(pkmTestFilePath(...pathElements)))
}

function saveTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'save-files', ...pathElements)
}

function saveTestFileBytes(...pathElements: string[]): Uint8Array<ArrayBuffer> {
  return new Uint8Array(fs.readFileSync(saveTestFilePath(...pathElements)))
}

test('gen 1 transfer shininess preserved', () => {
  const ohpkm = OHPKM.fromBytes(pkmTestFileBytes('ohpkm', 'pidgey-shiny.ohpkm').buffer)

  expect(ohpkm.isShiny()).toBe(true)

  const pk1 = R.assert(PK1.fromOhpkm(ohpkm, ConvertStrategies.getDefault()))
  expect(pk1.isShiny()).toBe(true)
})

test('mons with the same species and trainer but different DVs are given differen PIDs', () => {
  const clefairy1 = PK1.fromBytes(pkmTestFileBytes('pk1', 'CLEFAIRY1.pk1').buffer)
  const clefairy2 = PK1.fromBytes(pkmTestFileBytes('pk1', 'CLEFAIRY2.pk1').buffer)

  assert(clefairy1.trainerID === clefairy2.trainerID)
  assert(clefairy1.trainerName === clefairy2.trainerName)

  assert(clefairy1.dvs.hp !== clefairy2.dvs.hp) // just checking one to make sure the DVs arent identical

  expect(
    OHPKM.fromMonUnknownSave(clefairy1, ConvertStrategies.getDefault()).personalityValue
  ).not.toBe(OHPKM.fromMonUnknownSave(clefairy2, ConvertStrategies.getDefault()).personalityValue)
})

describe('Gen 1 Japanese encoding preserves リ', () => {
  test('Conversion to/from OHPKM (pkm file)', () => {
    const pk1 = PK1.fromBytes(pkmTestFileBytes('pk1', 'machop-jp.pk1').buffer, {
      languageOverride: Language.Japanese,
    })

    expect(pk1.nickname).toBe('ワンリキー')

    const ohpkm = OHPKM.fromMonUnknownSave(pk1, ConvertStrategies.getDefault())

    expect(ohpkm.nickname).toBe('ワンリキー')
    expect(ohpkm.isNicknamed).toBe(false)

    const roundTrip = R.assert(PK1.fromOhpkm(ohpkm, ConvertStrategies.getDefault()))

    expect(roundTrip.nickname).toBe('ワンリキー')
  })

  test('Conversion to/from OHPKM (save file)', () => {
    const save = new G1SAVJP(emptyPathData, saveTestFileBytes('gen1', 'blue-jpn.SaveRAM'))
    const firstMachop = save.getMonAt(0, 0)

    expect(firstMachop?.nickname).toBe('ワンリキー')
  })

  test('file is save', () => {
    expect(G1SAVJP.fileIsSave(saveTestFileBytes('gen1', 'blue-jpn.SaveRAM')))
  })
})
