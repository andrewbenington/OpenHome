import { OHPKM } from '@openhome-core/pkm/OHPKM'
import { R } from '@openhome-core/util/functional'
import { ConvertStrategies, Language, Lookup } from '@pkm-rs/pkg'
import { fail } from 'assert'
import { readFileSync } from 'fs'
import path from 'path'
import { assert, beforeAll, describe, expect, test } from 'vitest'
import { G3RRSAV } from '../radicalred/G3RRSAV'
import PK3RR from '../radicalred/PK3RR'
import { PathData } from '../util/path'
import { initializeWasm } from './init'

beforeAll(initializeWasm)

function saveTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'save-files', 'gen3', ...pathElements)
}

describe('G3RRSAV - Radical Red Save File Read Test', () => {
  let radicalRedSave: G3RRSAV
  let saveBytes: Uint8Array

  beforeAll(() => {
    const savePath = saveTestFilePath('radicalred.sav')
    saveBytes = new Uint8Array(readFileSync(savePath))

    const parsedPath: PathData = {
      raw: 'save-files/radicalred.sav',
      name: 'radical red',
      dir: 'save-files',
      ext: '.sav',
      sep: '/',
    }

    radicalRedSave = new G3RRSAV(saveBytes, { path: parsedPath })
  })

  test('should load initial save data correctly', () => {
    expect(radicalRedSave.name).toBe('Radical')
  })

  test('should print the first Pokémon in the first box', () => {
    const firstPokemon = radicalRedSave.boxes[0].boxSlots[0]

    if (firstPokemon) {
      // display_mon(firstPokemon)

      expect(firstPokemon.nickname).toBe('Von')
      expect(firstPokemon.trainerID).toBe(10334)
      expect(firstPokemon.trainerName).toBe('Radical')
      expect(firstPokemon.moves[0]).toBe(33) // Tackle
      expect(firstPokemon.moves[1]).toBe(336) // Howl
      expect(firstPokemon.nationalDex).toBe(261)
      expect(Lookup.speciesName(firstPokemon.nationalDex, Language.English)).toBe('Poochyena')
    } else {
      fail('No Pokémon found in the first box, first slot.')
    }

    const secondPokemon = radicalRedSave.boxes[1].boxSlots[1]

    if (secondPokemon) {
      // display_mon(secondPokemon)

      expect(secondPokemon.nickname).toBe('Cin')
      expect(secondPokemon.trainerID).toBe(10334)
      expect(secondPokemon.trainerName).toBe('Radical')
    } else {
      fail('No Pokémon found in the second box, second slot.')
    }

    const sevii_lokix = radicalRedSave.boxes[0].boxSlots[3]

    if (sevii_lokix) {
      // display_mon(sevii_lokix)

      expect(sevii_lokix.nickname).toBe('Lokix')
      expect(sevii_lokix.trainerID).toBe(10334)
      expect(sevii_lokix.trainerName).toBe('Radical')
    } else {
      fail('Sevii Lokix not found.')
    }

    const lastpokemon = radicalRedSave.boxes[0].boxSlots[29]

    if (lastpokemon) {
      // display_mon(lastpokemon)

      expect(lastpokemon.nickname).toBe('Crabrawler')
      expect(lastpokemon.trainerID).toBe(10334)
      expect(lastpokemon.trainerName).toBe('Radical')
    } else {
      fail('No Pokémon found in the second box, second slot.')
    }

    const slowbroG = radicalRedSave.boxes[1].boxSlots[5]

    if (slowbroG) {
      // display_mon(slowbroG)

      expect(slowbroG.nickname).toBe('Nobo')
      expect(slowbroG.trainerID).toBe(10334)
      expect(slowbroG.trainerName).toBe('Radical')
    } else {
      fail('No Pokémon found in the second box, second slot.')
    }
  })
})

describe('G3RRSAV - Radical Red Save File Write Test', () => {
  let radicalRedSave: G3RRSAV
  let saveBytes: Uint8Array
  const savePathData: PathData = {
    raw: 'save-files/radicalred.sav',
    name: 'radical red',
    dir: 'save-files',
    ext: '.sav',
    sep: '/',
  }

  beforeAll(() => {
    const savePath = saveTestFilePath('radicalred.sav')

    saveBytes = new Uint8Array(readFileSync(savePath))

    radicalRedSave = new G3RRSAV(saveBytes, { path: savePathData })
    const firstMon = radicalRedSave.boxes[0].boxSlots[0]

    if (firstMon) {
      const newMon = OHPKM.fromMonInSave(firstMon, radicalRedSave)

      newMon.nickname = 'ModTest'
      radicalRedSave.boxes[0].boxSlots[0] = R.assert(
        PK3RR.fromOhpkm(newMon, ConvertStrategies.getDefault())
      )
      // radicalRedSave.boxes[0].pokemon[0].heldItemIndex = 123;
      // radicalRedSave.boxes[0].pokemon[0].moves[0] = 101;

      radicalRedSave.updatedBoxSlots.push({ box: 0, boxSlot: 0 })
    }
  })

  test('should modify a Pokémon and save changes to a new file', () => {
    const BOX = 3
    const SLOT = 4
    // Modify the nickname, held item, or other properties of the first Pokémon in the first box
    const modifiedSave = new G3RRSAV(saveBytes, { path: savePathData })
    const mon = modifiedSave.getMonAt(BOX, SLOT)

    expect(mon).toBeDefined()
    assert(mon !== undefined)

    mon.nickname = 'ModTest'
    modifiedSave.setMonAt(BOX, SLOT, mon)
    modifiedSave.prepareForSaving()

    const rebuiltSave = new G3RRSAV(R.assert(modifiedSave.prepareWriter()).bytes, {
      path: savePathData,
    })
    expect(rebuiltSave.getMonAt(BOX, SLOT)?.nickname).toBe('ModTest')
  })
})
