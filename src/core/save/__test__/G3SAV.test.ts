import { R } from '@openhome-core/util/functional'
import { Language, Lookup } from '@pkm-rs/pkg'
import { fail } from 'assert'
import fs from 'fs'
import path from 'path'
import { describe, expect, test } from 'vitest'
import { G3SAV } from '../G3SAV'
import { buildUnknownSaveFile } from '../util/load'
import { emptyPathData } from '../util/path'
import { initializeWasm } from './init'

function saveTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'save-files', 'gen3', ...pathElements)
}

describe('G3SAV - Gen 3 Save File Read Test', async () => {
  await initializeWasm()

  const result = buildUnknownSaveFile(
    emptyPathData,
    new Uint8Array(fs.readFileSync(saveTestFilePath('emerald.sav'))),

    [G3SAV]
  )

  if (!R.isOk(result)) {
    fail(`Failed to build save file: ${result.error}`)
    return
  }

  const emeraldSaveFile = result.data

  if (emeraldSaveFile === undefined) {
    fail(`Failed to build save file: got undefined`)
    return
  }

  test('should load initial save data correctly', () => {
    expect(emeraldSaveFile.name).toBe('RoC')
  })

  test('should print the first Pokémon in the first box', () => {
    const firstPokemon = emeraldSaveFile.getMonAt(0, 0)

    if (firstPokemon) {
      // display_mon(firstPokemon)

      expect(firstPokemon.nickname).toBe('BULBASAUR')
      expect(firstPokemon.trainerID).toBe(56345)
      expect(firstPokemon.trainerName).toBe('RoC')
      expect(firstPokemon.moves[0]).toBe(33) // Tackle
      expect(firstPokemon.moves[1]).toBe(45) // Growl
      expect(firstPokemon.nationalDex).toBe(1)
      expect(firstPokemon.exp).toBe(135)
      expect(Lookup.speciesName(firstPokemon.nationalDex, Language.English)).toBe('Bulbasaur')
    } else {
      fail('No Pokémon found in the first box, first slot.')
    }

    const secondPokemon = emeraldSaveFile.getMonAt(1, 1)

    if (secondPokemon) {
      expect(secondPokemon.nickname).toBe('NIDORAN♂')
      expect(secondPokemon.trainerID).toBe(30706)
      expect(secondPokemon.trainerName).toBe('RoC')
    } else {
      fail('No Pokémon found in the second box, second slot.')
    }
  })
})
