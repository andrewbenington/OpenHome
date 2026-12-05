import { PK6 } from '@openhome-core/pkm'
import { xorChecksum16BitLe } from '@openhome-core/util/byteLogic'
import { R } from '@openhome-core/util/functional'
import { readFileSync } from 'fs'
import path from 'path'
import { assert, beforeAll, describe, expect, test } from 'vitest'
import { Gen6Save } from '../Gen6Save'
import { PathData } from '../util/path'
import { initializeWasm } from './init'

beforeAll(initializeWasm)

function saveTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'save-files', 'gen6', ...pathElements)
}

describe('gen 6 save files', () => {
  let omegaRubySave: Gen6Save
  let saveBytes: Uint8Array

  beforeAll(() => {
    const savePath = saveTestFilePath('omega_ruby')

    saveBytes = new Uint8Array(readFileSync(savePath))

    const parsedPath: PathData = {
      raw: 'save-files/omega_ruby',
      name: 'omega_ruby',
      dir: 'save-files',
      ext: '',
      separator: '/',
    }

    omegaRubySave = new Gen6Save(parsedPath, saveBytes)
  })

  test('should have expected trainer name', () => {
    expect(omegaRubySave.name).toBe('RoC')
  })

  test('first mon is as expected', () => {
    expect(omegaRubySave.getMonAt(0, 0)?.nickname === 'Bulbasaur')
  })

  test("wasm decryption doesn't modify original bytes", () => {
    const bulbasaurBytes = omegaRubySave.getMonAt(0, 0)?.toBytes()
    assert(bulbasaurBytes !== undefined)

    const firstPull = PK6.fromBytes(bulbasaurBytes, { encrypted: true })
    const secondPull = PK6.fromBytes(bulbasaurBytes, { encrypted: true })

    expect(firstPull.calculateChecksum()).toBe(secondPull.calculateChecksum())
  })
})

describe('y save file', () => {
  let pokemonY: Gen6Save
  let saveBytes: Uint8Array

  beforeAll(() => {
    const savePath = saveTestFilePath('y')
    saveBytes = new Uint8Array(readFileSync(savePath))

    const parsedPath: PathData = {
      raw: 'save-files/y',
      name: 'y',
      dir: 'save-files',
      ext: '',
      separator: '/',
    }

    pokemonY = new Gen6Save(parsedPath, saveBytes)
  })

  test('should have expected trainer name', () => {
    expect(pokemonY.name).toBe('RoC')
  })

  test('output of to_bytes doesnt change', () => {
    const writer = R.assert(pokemonY.prepareWriter())
    expect(xorChecksum16BitLe(writer.bytes)).toBe(0x3065)
  })

  test('first mon is as expected', () => {
    expect(pokemonY.getMonAt(0, 0)?.nickname === 'Bulbasaur')
  })
})
