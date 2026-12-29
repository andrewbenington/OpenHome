import { PA8, PK2, PK3, PK4, PK5, PK7, PK8, PK9 } from '@openhome-core/pkm'
import { NationalDex } from '@openhome-core/resources/consts/NationalDex'
import { SwordShieldSave } from '@openhome-core/save/Gen89/SwordShieldSave'
import PB8LUMI from '@openhome-core/save/luminescentplatinum/PB8LUMI'
import { emptyPathData } from '@openhome-core/save/util/path'
import { R } from '@openhome-core/util/functional'
import { Stats } from '@openhome-core/util/types'
import {
  ConvertStrategies,
  ConvertStrategy,
  ExtraFormIndex,
  HyperTraining,
  Language,
  OriginGame,
  SpeciesForm,
} from '@pkm-rs/pkg'
import fs from 'fs'
import { readFileSync } from 'node:fs'
import path from 'path'
import { assert, beforeAll, describe, expect, test } from 'vitest'
import { getFormatLocationString } from '../MetLocation'
import { OHPKM } from '../OHPKM'
import { initializeWasm } from './init'

beforeAll(initializeWasm)

export function pkmTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'pkm-files', ...pathElements)
}

function pkmTestFileBytes(...pathElements: string[]): Uint8Array {
  return new Uint8Array(fs.readFileSync(pkmTestFilePath(...pathElements)))
}

export function saveTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'save-files', ...pathElements)
}

describe('gen 3 conversion to OHPKM V2 and back is lossless', async () => {
  const files = fs.readdirSync(pkmTestFilePath('pk3')).filter((f) => f.endsWith('.pkm'))
  await initializeWasm()

  for (const file of files) {
    const bytes = new Uint8Array(fs.readFileSync(pkmTestFilePath('pk3', file)))
    const original = PK3.fromBytes(bytes.buffer)
    original.refreshChecksum()

    const v2 = OHPKM.fromMonUnknownSave(original, ConvertStrategies.getDefault())
    test(`ohpkm v2 genders match - ${file}`, () => {
      assert(original.gender === v2.gender)
    })

    test(`ohpkm v2 game of origin match - ${file}`, () => {
      assert(original.gameOfOrigin === v2.gameOfOrigin)
    })

    const roundTrip = R.assert(PK3.fromOhpkm(v2, ConvertStrategies.getDefault()))

    test(`round trip game of origin match - ${file}`, () => {
      if (original.gameOfOrigin !== roundTrip.gameOfOrigin) {
        throw new Error(
          `Game of origin mismatch after round trip: original=${original.gameOfOrigin} roundTrip=${roundTrip.gameOfOrigin}`
        )
      }
    })

    roundTrip.refreshChecksum()
    test(`ability nums match - ${file}`, () => {
      assert(original.abilityNum === roundTrip.abilityNum)
    })

    test(`pids match - ${file}`, () => {
      if (original.personalityValue !== roundTrip.personalityValue) {
        throw new Error(
          `PID mismatch: original=${original.personalityValue} roundTrip=${roundTrip.personalityValue}`
        )
      }
    })

    test(`genders match - ${file}`, () => {
      assert(original.gender === roundTrip.gender)
    })

    test(`ribbons match - ${file}`, () => {
      expect(original.ribbons).toEqual(roundTrip.ribbons)
    })

    test(`moves match - ${file}`, () => {
      expect(original.moves, 'move indices').toEqual(roundTrip.moves)
      expect(original.movePP, 'move PP').toEqual(roundTrip.movePP)
      expect(original.movePPUps, 'move PP Ups').toEqual(roundTrip.movePPUps)
    })

    const expectedBytes = new Uint8Array(original.toBytes())
    const actualBytes = new Uint8Array(roundTrip.toBytes())

    test(`bytes match - ${file}`, () => {
      if (!expectedBytes.every((v, i) => v === actualBytes[i])) {
        // first compare JSON to give a more readable outputAZcdsvx bfdgn
        const other = PK3.fromBytes(actualBytes.buffer)
        expect(original.toJson(), 'original -> roundTrip').toEqual(roundTrip.toJson())
        expect(roundTrip.toJson(), 'roundTrip -> other').toEqual(other.toJson())
        throw new Error(diffSpans(expectedBytes, actualBytes))
      }
    })
  }

  test(`pid bit flipped to avoid making shiny`, () => {
    const bytes = new Uint8Array(fs.readFileSync(pkmTestFilePath('pk3', 'z006 - Salamence.pkm')))
    const original = PK3.fromBytes(bytes.buffer)
    const v2 = OHPKM.fromMonUnknownSave(original, ConvertStrategies.getDefault())
    const roundTrip = R.assert(PK3.fromOhpkm(v2, ConvertStrategies.getDefault()))

    expect(original.personalityValue, 'original PID').toEqual(3861304239)
    expect(v2.personalityValue, 'ohpkm PID').toEqual(1713820591)
    expect(v2.pidBitFlippedForShiny).toBe(true)
    expect(roundTrip.personalityValue, 'roundTrip PID').toEqual(3861304239)
  })
})

describe('nickname is properly truncated in 10-character formats', async () => {
  test(`pk2`, () => {
    const feraligatrBytes = pkmTestFileBytes('ohpkm', 'feraligatr.ohpkm')

    const feraligatrOhpkm = OHPKM.fromBytes(feraligatrBytes.buffer)
    expect(feraligatrOhpkm.nickname).toEqual('Cap’n Crunch')

    const feraligatrPk2 = R.assert(PK2.fromOhpkm(feraligatrOhpkm, ConvertStrategies.getDefault()))
    expect(feraligatrPk2.nickname).toEqual('Cap’n Crun')
  })

  test(`pk3`, () => {
    const feraligatrBytes = pkmTestFileBytes('ohpkm', 'feraligatr.ohpkm')

    const feraligatrOhpkm = OHPKM.fromBytes(feraligatrBytes.buffer)
    expect(feraligatrOhpkm.nickname).toEqual('Cap’n Crunch')

    const feraligatrPk3 = R.assert(PK3.fromOhpkm(feraligatrOhpkm, ConvertStrategies.getDefault()))
    // the apostrophe doesn't currently have a mapping in gen 3. if one is added and this test
    // starts failing, adjust the nickname below to match the expected gen 3 version of "Cap’n Crun"
    expect(feraligatrPk3.nickname).toEqual('Capn Crunc')
  })

  test(`pk4`, () => {
    const feraligatrBytes = pkmTestFileBytes('ohpkm', 'feraligatr.ohpkm')

    const feraligatrOhpkm = OHPKM.fromBytes(feraligatrBytes.buffer)
    expect(feraligatrOhpkm.nickname).toEqual('Cap’n Crunch')

    const feraligatrPk4 = R.assert(PK4.fromOhpkm(feraligatrOhpkm, ConvertStrategies.getDefault()))
    expect(feraligatrPk4.nickname).toEqual('Cap’n Crun')
  })

  test(`pk5`, () => {
    const feraligatrBytes = pkmTestFileBytes('ohpkm', 'feraligatr.ohpkm')

    const feraligatrOhpkm = OHPKM.fromBytes(feraligatrBytes.buffer)
    expect(feraligatrOhpkm.nickname).toEqual('Cap’n Crunch')

    const feraligatrPk5 = R.assert(PK5.fromOhpkm(feraligatrOhpkm, ConvertStrategies.getDefault()))
    expect(feraligatrPk5.nickname).toEqual('Cap’n Crun')
  })
})

describe('OT name is properly truncated in 7-character formats', async () => {
  test(`pk2`, () => {
    const feraligatrBytes = pkmTestFileBytes('ohpkm', 'feraligatr.ohpkm')

    const feraligatrOhpkm = OHPKM.fromBytes(feraligatrBytes.buffer)
    expect(feraligatrOhpkm.trainerName).toEqual('MechaCthulhu')

    const feraligatrPk2 = R.assert(PK2.fromOhpkm(feraligatrOhpkm, ConvertStrategies.getDefault()))
    expect(feraligatrPk2.trainerName).toEqual('MechaCt')
  })

  test(`pk3`, () => {
    const feraligatrBytes = pkmTestFileBytes('ohpkm', 'feraligatr.ohpkm')

    const feraligatrOhpkm = OHPKM.fromBytes(feraligatrBytes.buffer)
    expect(feraligatrOhpkm.trainerName).toEqual('MechaCthulhu')

    const feraligatrPk3 = R.assert(PK3.fromOhpkm(feraligatrOhpkm, ConvertStrategies.getDefault()))
    expect(feraligatrPk3.trainerName).toEqual('MechaCt')
  })

  test(`pk4`, () => {
    const feraligatrBytes = pkmTestFileBytes('ohpkm', 'feraligatr.ohpkm')

    const feraligatrOhpkm = OHPKM.fromBytes(feraligatrBytes.buffer)
    expect(feraligatrOhpkm.trainerName).toEqual('MechaCthulhu')

    const feraligatrPk4 = R.assert(PK4.fromOhpkm(feraligatrOhpkm, ConvertStrategies.getDefault()))
    expect(feraligatrPk4.trainerName).toEqual('MechaCt')
  })

  test(`pk5`, () => {
    const feraligatrBytes = pkmTestFileBytes('ohpkm', 'feraligatr.ohpkm')

    const feraligatrOhpkm = OHPKM.fromBytes(feraligatrBytes.buffer)
    expect(feraligatrOhpkm.trainerName).toEqual('MechaCthulhu')

    const feraligatrPk5 = R.assert(PK5.fromOhpkm(feraligatrOhpkm, ConvertStrategies.getDefault()))
    expect(feraligatrPk5.trainerName).toEqual('MechaCt')
  })
})

test(`no extra ribbons are added when serializing/deserializing pk4`, () => {
  const feraligatrBytes = pkmTestFileBytes('ohpkm', 'feraligatr.ohpkm')

  const feraligatrOhpkm = OHPKM.fromBytes(feraligatrBytes.buffer)
  expect(feraligatrOhpkm.ribbons).toEqual(['Alola Champion', 'Battle Tree Great'])

  const feraligatrPk4 = R.assert(PK4.fromOhpkm(feraligatrOhpkm, ConvertStrategies.getDefault()))
  expect(feraligatrPk4.ribbons).toEqual([])

  const feraligatrToFromBytes = PK4.fromBytes(feraligatrPk4.toBytes())

  expect(feraligatrToFromBytes.ribbons).toEqual([])
})

describe('evolution and form change update ohpkm', async () => {
  test(`dialga form change updates OHPKM form`, () => {
    const dialgaBytes = new Uint8Array(fs.readFileSync(pkmTestFilePath('pa8', 'dialga.pa8')))

    const dialgaPa8 = PA8.fromBytes(dialgaBytes.buffer)
    expect(dialgaPa8.nationalDex).toEqual(NationalDex.Dialga)

    const dialgaOhpkm = OHPKM.fromMonUnknownSave(dialgaPa8, ConvertStrategies.getDefault())

    expect(dialgaOhpkm.formIndex).toEqual(0)

    dialgaPa8.formIndex = 1 // origin forme

    dialgaOhpkm.syncWithGameData(dialgaPa8)
    expect(dialgaOhpkm.formIndex).toEqual(1)
  })

  test(`galar mr mime evolution updates OHPKM species/form`, () => {
    const mrMimeBytes = new Uint8Array(fs.readFileSync(pkmTestFilePath('pk8', 'mr-mime-galar.pk8')))

    const mrMimeGalarPk8 = PK8.fromBytes(mrMimeBytes.buffer)
    expect(mrMimeGalarPk8.nationalDex).toEqual(NationalDex.MrMime)
    expect(mrMimeGalarPk8.formIndex).toEqual(1)

    const mrMimeOhpkm = OHPKM.fromMonUnknownSave(mrMimeGalarPk8, ConvertStrategies.getDefault())

    expect(mrMimeOhpkm.nationalDex).toEqual(NationalDex.MrMime)
    expect(mrMimeOhpkm.formIndex).toEqual(1)

    // simulate evolution
    const mrRime = mrMimeOhpkm
    const mrRimeSpeciesForm = SpeciesForm.tryNew(NationalDex.MrRime, 0)
    assert(mrRimeSpeciesForm !== undefined)

    mrRime.speciesAndForm = mrRimeSpeciesForm

    mrMimeOhpkm.syncWithGameData(mrRime)
    expect(mrMimeOhpkm.nationalDex).toEqual(NationalDex.MrRime)
    expect(mrMimeOhpkm.formIndex).toEqual(0)
  })
})

describe('plugin form persistence', () => {
  test('pluginForm survives OHPKM serialization', () => {
    const starter = OHPKM.fromBytes(new Uint8Array().buffer)
    starter.pluginOrigin = 'luminescent_platinum'
    starter.extraFormIndex = ExtraFormIndex.GengarStitched

    const bytes = starter.toBytes()
    const again = OHPKM.fromBytes(bytes)
    expect(again.pluginOrigin).toEqual('luminescent_platinum')
    expect(again.extraFormIndex).toEqual(ExtraFormIndex.GengarStitched)
  })

  test('PB8LUMI → OHPKM → bytes → OHPKM → PB8LUMI roundtrip', () => {
    const stitchedGengarBytes = new Uint8Array(
      fs.readFileSync(pkmTestFilePath('romhack', 'luminescent', 'stitched-gengar.pb8lumi'))
    )

    const original = PB8LUMI.fromBytes(stitchedGengarBytes.buffer)

    expect(original.pluginOrigin).toEqual('luminescent_platinum')
    expect(original.nationalDex).toEqual(NationalDex.Gengar)
    expect(original.extraFormIndex).toEqual(ExtraFormIndex.GengarStitched)

    const ohpkm = OHPKM.fromMonUnknownSave(original, ConvertStrategies.getDefault())
    expect(ohpkm.pluginOrigin).toEqual('luminescent_platinum')

    const lumi = R.assert(PB8LUMI.fromOhpkm(ohpkm, ConvertStrategies.getDefault()))
    expect(lumi.pluginOrigin).toEqual('luminescent_platinum')
    expect(lumi.extraFormIndex).toEqual(ExtraFormIndex.GengarStitched)

    const ohFromLumi = OHPKM.fromMonUnknownSave(lumi, ConvertStrategies.getDefault())
    const roundBytes = ohFromLumi.toBytes()
    const ohAgain = OHPKM.fromBytes(roundBytes)
    expect(ohAgain.pluginOrigin).toEqual('luminescent_platinum')
    expect(ohAgain.extraFormIndex).toEqual(ExtraFormIndex.GengarStitched)

    const lumi2 = R.assert(PB8LUMI.fromOhpkm(ohAgain, ConvertStrategies.getDefault()))
    expect(lumi2.extraFormIndex).toEqual(ExtraFormIndex.GengarStitched)
  })
})

function sanitizeWasmStats(fromWasm: Stats): Stats {
  return {
    hp: fromWasm.hp,
    atk: fromWasm.atk,
    def: fromWasm.def,
    spa: fromWasm.spa,
    spd: fromWasm.spd,
    spe: fromWasm.spe,
  }
}

function sanitizeWasmHyperTraining(fromWasm: HyperTraining): HyperTraining {
  return {
    hp: fromWasm.hp,
    atk: fromWasm.atk,
    def: fromWasm.def,
    spa: fromWasm.spa,
    spd: fromWasm.spd,
    spe: fromWasm.spe,
  }
}

describe('move filter', () => {
  const HYDRO_PUMP = 56
  const RAIN_DANCE = 240
  const AQUA_TAIL = 401
  const DRAGON_DANCE = 349

  const FOCUS_ENERGY = 116
  const CRUNCH = 242
  const HURRICANE = 542

  test('non-filtered moves have no gaps', () => {
    const ohpkm = OHPKM.defaultWithSpecies(NationalDex.Gyarados, 0)
    ohpkm.moves = [AQUA_TAIL, RAIN_DANCE, HYDRO_PUMP, DRAGON_DANCE]
    ohpkm.movePP = [10, 5, 5, 20]

    const pa8 = R.assert(PA8.fromOhpkm(ohpkm, ConvertStrategies.getDefault()))
    expect(pa8.moves).toEqual([AQUA_TAIL, HYDRO_PUMP, 0, 0])
    expect(pa8.movePP).toEqual([10, 5, 0, 0])
  })

  test('if no moves are compatible, use level-up moves', () => {
    const ohpkm = OHPKM.defaultWithSpecies(NationalDex.Gyarados, 0)
    ohpkm.exp = 80000 // level 40 (slow level-up group)
    ohpkm.moves = [RAIN_DANCE, DRAGON_DANCE, 0, 0]
    ohpkm.movePP = [5, 20, 0, 0]
    ohpkm.movePPUps = [1, 2, 0, 0]

    const pa8 = R.assert(PA8.fromOhpkm(ohpkm, ConvertStrategies.getDefault()))
    expect(pa8.moves).toEqual([FOCUS_ENERGY, CRUNCH, AQUA_TAIL, HURRICANE])
    expect(pa8.movePP).toEqual([20, 10, 10, 5])
    expect(pa8.movePPUps).toEqual([0, 0, 0, 0])
  })

  test('no changes made if all moves are compatible', () => {
    const ohpkm = OHPKM.defaultWithSpecies(NationalDex.Gyarados, 0)
    ohpkm.moves = [AQUA_TAIL, RAIN_DANCE, HYDRO_PUMP, DRAGON_DANCE]
    ohpkm.movePP = [10, 5, 5, 20]
    ohpkm.movePPUps = [1, 2, 3, 1]

    const pk9 = R.assert(PK9.fromOhpkm(ohpkm, ConvertStrategies.getDefault()))
    expect(pk9.moves).toEqual([AQUA_TAIL, RAIN_DANCE, HYDRO_PUMP, DRAGON_DANCE])
    expect(pk9.movePP).toEqual([10, 5, 5, 20])
    expect(pk9.movePPUps).toEqual([1, 2, 3, 1])
  })
})

describe('OHPKM conversion strategies', () => {
  test('hyper training conversion strategy', () => {
    const PERFECT_IVS_STRATEGY: ConvertStrategy = {
      ...ConvertStrategies.getDefault(),
      ivs__maxIfHyperTrained: true,
    }
    const IGNORE_HYPER_TRAINING_STRATEGY: ConvertStrategy = {
      ...ConvertStrategies.getDefault(),
      ivs__maxIfHyperTrained: false,
    }
    const ORIGINAL_IVS = { hp: 10, atk: 10, def: 10, spa: 10, spd: 10, spe: 10 }
    const HYPER_TRAINING = { hp: true, atk: false, def: true, spa: false, spd: true, spe: false }
    const HYPER_TRAINED_IVS = { hp: 31, atk: 10, def: 31, spa: 10, spd: 31, spe: 10 }

    const original = OHPKM.defaultWithSpecies(NationalDex.Pikachu, 0)
    original.ivs = ORIGINAL_IVS
    original.hyperTraining = HYPER_TRAINING

    let pk3 = R.assert(PK3.fromOhpkm(original, PERFECT_IVS_STRATEGY))
    expect(sanitizeWasmStats(pk3.ivs), 'PK3 IVs are maxed when hyper trained').toEqual(
      HYPER_TRAINED_IVS
    )
    pk3 = R.assert(PK3.fromOhpkm(original, IGNORE_HYPER_TRAINING_STRATEGY))
    expect(
      sanitizeWasmStats(pk3.ivs),
      'PK3 IVs are unchanged when ignoring hyper training'
    ).toEqual(ORIGINAL_IVS)

    let pk8 = R.assert(PK8.fromOhpkm(original, PERFECT_IVS_STRATEGY))
    expect(sanitizeWasmStats(pk8.ivs), 'PK8 IVs are preserved (perfect ivs strategy)').toEqual(
      ORIGINAL_IVS
    )
    expect(
      sanitizeWasmHyperTraining(pk8.hyperTraining),
      'PK8 hyper training status is preserved (perfect ivs strategy)'
    ).toEqual(HYPER_TRAINING)

    pk8 = R.assert(PK8.fromOhpkm(original, IGNORE_HYPER_TRAINING_STRATEGY))
    expect(
      sanitizeWasmStats(pk8.ivs),
      'PK8 IVs are preserved (ignore hyper training strategy)'
    ).toEqual(ORIGINAL_IVS)
    expect(
      sanitizeWasmHyperTraining(pk8.hyperTraining),
      'PK8 hyper training status is preserved (ignore hyper training strategy)'
    ).toEqual(HYPER_TRAINING)
  })

  test('nickname capitalization conversion strategy', () => {
    const GAME_DEFAULT_STRATEGY: ConvertStrategy = {
      ...ConvertStrategies.getDefault(),
      nickname__capitalization: 'GameDefault',
    }
    const MODERN_STRATEGY: ConvertStrategy = {
      ...ConvertStrategies.getDefault(),
      nickname__capitalization: 'Modern',
    }

    const original = OHPKM.defaultWithSpecies(NationalDex.Pikachu, 0)
    expect(original.nickname).toEqual('Pikachu')

    let pk3 = R.assert(PK3.fromOhpkm(original, GAME_DEFAULT_STRATEGY))
    expect(pk3.nickname, 'PK3 species name is capitalized').toEqual('PIKACHU')
    pk3 = R.assert(PK3.fromOhpkm(original, MODERN_STRATEGY))
    expect(pk3.nickname, 'Modern capitalization is used').toEqual('Pikachu')

    let pk8 = R.assert(PK8.fromOhpkm(original, GAME_DEFAULT_STRATEGY))
    expect(pk8.nickname, 'PK8 species name is title case (game default)').toEqual('Pikachu')
    pk8 = R.assert(PK8.fromOhpkm(original, MODERN_STRATEGY))
    expect(pk8.nickname, 'PK8 species name is title case (modern)').toEqual('Pikachu')
  })

  const LEGALITY_STRATEGY: ConvertStrategy = {
    ...ConvertStrategies.getDefault(),
    metData__originAndLocation: 'MaximizeLegality',
  }
  const LOCATION_MATCH_STRATEGY: ConvertStrategy = {
    ...ConvertStrategies.getDefault(),
    metData__originAndLocation: 'UseLocationNameMatch',
  }

  test('met data conversion strategy', () => {
    const original = OHPKM.defaultWithSpecies(NationalDex.Pikachu, 0)
    original.gameOfOrigin = OriginGame.AlphaSapphire

    let pk4 = R.assert(PK4.fromOhpkm(original, LOCATION_MATCH_STRATEGY))
    expect(
      pk4.gameOfOrigin,
      'Alpha Sapphire converted to Sapphire in PK4 (location match strategy)'
    ).toEqual(OriginGame.Sapphire)
    expect(
      getFormatLocationString(
        pk4.metLocationIndex,
        'PK4',
        pk4.nationalDex,
        pk4.trainerID,
        pk4.trainerName,
        Language.English
      ),
      'Alpha Sapphire -> PK4 location is Hoenn with location match strategy'
    ).toContain('Hoenn')

    pk4 = R.assert(PK4.fromOhpkm(original, LEGALITY_STRATEGY))
    expect(
      pk4.gameOfOrigin,
      'Alpha Sapphire converted to Sapphire in PK4 (legality strategy)'
    ).toEqual(OriginGame.Sapphire)
    expect(
      getFormatLocationString(
        pk4.metLocationIndex,
        'PK4',
        pk4.nationalDex,
        pk4.trainerID,
        pk4.trainerName,
        Language.English
      ),
      'Alpha Sapphire -> PK4 location is Pal Park with legality strategy'
    ).toContain('Pal Park')
  })

  test('met data is preserved for original format', () => {
    const original = OHPKM.defaultWithSpecies(NationalDex.Pikachu, 0)
    original.gameOfOrigin = OriginGame.Diamond
    original.metLocationIndex = 6 // Jubilife City

    let pk4 = R.assert(PK4.fromOhpkm(original, LEGALITY_STRATEGY))
    expect(pk4.gameOfOrigin, 'Diamond origin preserved (legality strategy)').toEqual(
      OriginGame.Diamond
    )
    expect(
      getFormatLocationString(
        pk4.metLocationIndex,
        'PK4',
        pk4.nationalDex,
        pk4.trainerID,
        pk4.trainerName,
        Language.English
      ),
      'Diamond -> Original location preserved with legality strategy'
    ).toContain('Jubilife City')

    pk4 = R.assert(PK4.fromOhpkm(original, LOCATION_MATCH_STRATEGY))
    expect(pk4.gameOfOrigin, 'Diamond origin preserved (location match strategy)').toEqual(
      OriginGame.Diamond
    )
    expect(
      getFormatLocationString(
        pk4.metLocationIndex,
        'PK4',
        pk4.nationalDex,
        pk4.trainerID,
        pk4.trainerName,
        Language.English
      ),
      'Diamond -> Original location preserved with location match strategy'
    ).toContain('Jubilife City')
  })

  test('met data is preserved for transferrable format', () => {
    const original = OHPKM.defaultWithSpecies(NationalDex.Pikachu, 0)
    original.gameOfOrigin = OriginGame.OmegaRuby
    original.metLocationIndex = 280 // Granite Cave

    let pk7 = R.assert(PK7.fromOhpkm(original, LEGALITY_STRATEGY))
    expect(pk7.gameOfOrigin, 'Omega Ruby origin preserved (legality strategy)').toEqual(
      OriginGame.OmegaRuby
    )
    expect(
      pk7.metLocationIndex,
      'Omega Ruby -> PK7 location index preserved with legality strategy'
    ).toBe(280)

    pk7 = R.assert(PK7.fromOhpkm(original, LOCATION_MATCH_STRATEGY))
    expect(pk7.gameOfOrigin, 'Omega Ruby origin preserved (location match strategy)').toEqual(
      OriginGame.OmegaRuby
    )
    expect(
      getFormatLocationString(
        pk7.metLocationIndex,
        'PK7',
        pk7.nationalDex,
        pk7.trainerID,
        pk7.trainerName,
        Language.English
      ),
      'Omega Ruby -> PK7 location index is Hoenn with location match strategy'
    ).toContain('Hoenn')
  })
})

describe('gen 3 ability during OHPKM conversion', () => {
  test('2nd ability is left alone if present in gen 3', () => {
    const withShellArmorBytes = new Uint8Array(
      fs.readFileSync(pkmTestFilePath('ohpkm', 'crawdaunt-shell-armor.ohpkm'))
    )
    const withShellArmor = OHPKM.fromBytes(withShellArmorBytes.buffer)
    expect(withShellArmor.abilityNum).toEqual(2)
    expect(withShellArmor.ability?.index).toEqual(75) // Shell Armor

    const shellArmorkpk3 = R.assert(PK3.fromOhpkm(withShellArmor, ConvertStrategies.getDefault()))

    expect(shellArmorkpk3.abilityNum, 'Shell Armor: Expected ability num from PID').toEqual(2)
    expect(shellArmorkpk3.ability?.index).toEqual(75) // Shell Armor

    withShellArmor.syncWithGameData(shellArmorkpk3)
    expect(withShellArmor.abilityNum, 'Ability num should not be updated from PK3').toEqual(2)
    expect(
      withShellArmor.abilityIndex.index,
      'Ability index should not be updated from PK3'
    ).toEqual(75)
  })
})

describe('OHPKM game data sync', () => {
  test('Tera type is updated (non-stellar)', () => {
    const original = OHPKM.defaultWithSpecies(NationalDex.Pikachu, 0)
    const converted = R.assert(PK9.fromOhpkm(original, ConvertStrategies.getDefault()))

    converted.teraTypeOverride = { Standard: 'Bug' }

    original.syncWithGameData(converted)

    expect(original.teraTypeOverride).toEqual({ Standard: 'Bug' })
  })

  test('Tera type is updated (stellar)', () => {
    const original = OHPKM.defaultWithSpecies(NationalDex.Pikachu, 0)
    const converted = R.assert(PK9.fromOhpkm(original, ConvertStrategies.getDefault()))

    converted.teraTypeOverride = 'Stellar'

    original.syncWithGameData(converted)

    expect(original.teraTypeOverride).toEqual('Stellar')
  })
})

describe('OHPKM sync updates learned moves', () => {
  const THUNDER_SHOCK = 84
  const AGILITY = 97
  const SKULL_BASH = 130
  const THUNDER = 87
  const VOLT_TACKLE = 344

  test('Move sync pulls in current moves', () => {
    const original = OHPKM.defaultWithSpecies(NationalDex.Pikachu, 0)
    original.moves = [THUNDER_SHOCK, 0, 0, 0]

    original.populateLearnedMoves()
    expect(Array.from(original.learnedMovesWasm)).toEqual([THUNDER_SHOCK])
  })

  test('Current moves are added', () => {
    const original = OHPKM.defaultWithSpecies(NationalDex.Pikachu, 0)
    original.moves = [84, 0, 0, 0]
    original.populateLearnedMoves()

    const converted = R.assert(PK9.fromOhpkm(original, ConvertStrategies.getDefault()))

    converted.moves = [SKULL_BASH, AGILITY, THUNDER, VOLT_TACKLE]

    original.syncWithGameData(converted)

    const expected = [THUNDER_SHOCK, SKULL_BASH, AGILITY, THUNDER, VOLT_TACKLE]
    const actual = Array.from(original.learnedMovesWasm)

    expect(actual).toEqual(expect.arrayContaining(expected))
    expect(actual).toHaveLength(5)
  })
})

describe('OHPKM sync updates SwSh data', () => {
  test('dynamax level', () => {
    const slowbroBytes = new Uint8Array(fs.readFileSync(pkmTestFilePath('ohpkm', 'slowbro.ohpkm')))
    const slowbroOhpkm = OHPKM.fromBytes(slowbroBytes.buffer)

    const slowbroPk8 = R.assert(PK8.fromOhpkm(slowbroOhpkm, ConvertStrategies.getDefault()))
    expect(slowbroPk8.dynamaxLevel).toBe(0)

    slowbroPk8.dynamaxLevel = 10
    slowbroOhpkm.syncWithGameData(slowbroPk8)

    expect(slowbroOhpkm.dynamaxLevel, 'increased dynamax level is synced properly').toBe(10)

    slowbroPk8.dynamaxLevel = 0
    slowbroOhpkm.syncWithGameData(slowbroPk8)

    expect(slowbroOhpkm.dynamaxLevel, 'lower dynamax level is ignored').toBe(10)
  })

  test('tr flags', () => {
    const slowbroBytes = new Uint8Array(fs.readFileSync(pkmTestFilePath('ohpkm', 'slowbro.ohpkm')))
    const slowbroOhpkm = OHPKM.fromBytes(slowbroBytes.buffer)

    const slowbroPk8 = R.assert(PK8.fromOhpkm(slowbroOhpkm, ConvertStrategies.getDefault()))

    const moveIndexes = [53, 67, 89, 94, 247, 285, 414, 528]
    moveIndexes.forEach((index) => {
      slowbroPk8.setTrMoveSwSh(index)
      expect(slowbroPk8.hasTrSwSh(index), `TR move ${index} is set properly`).toBe(true)
    })
    slowbroOhpkm.syncWithGameData(slowbroPk8)

    moveIndexes.forEach((index) =>
      expect(slowbroOhpkm.hasTrSwSh(index), `TR move ${index} is synced properly`).toBe(true)
    )
  })

  test('trainer friendship (existing handler)', () => {
    const savePath = saveTestFilePath('gen8-swsh', 'sword')
    const swordSaveBytes = new Uint8Array(readFileSync(savePath))
    const swordSave = new SwordShieldSave(emptyPathData, swordSaveBytes)

    const flapplePk8 = swordSave.getMonAt(1, 3)
    if (!flapplePk8) {
      throw Error('Expected Flapple at box 2, slot 4')
    }

    expect(flapplePk8.handlerFriendship).toBe(50)

    const flappleOhpkm = OHPKM.fromMonInSave(flapplePk8, swordSave, ConvertStrategies.getDefault())

    // constructing from mon in save should preserve friendship
    const initialhandlerData = flappleOhpkm.findKnownHandler(
      swordSave.tid,
      swordSave.sid,
      OriginGame.Sword
    )
    expect(initialhandlerData).not.toBeUndefined()
    expect(initialhandlerData?.friendship).toBe(50)

    flapplePk8.handlerFriendship = 100
    flappleOhpkm.syncWithGameData(flapplePk8, swordSave)

    // sync should have updated friendship
    const updatedhandlerData = flappleOhpkm.findKnownHandler(
      swordSave.tid,
      swordSave.sid,
      OriginGame.Sword
    )
    expect(updatedhandlerData).not.toBeUndefined()
    expect(updatedhandlerData?.friendship).toBe(100)
  })

  test('trainer friendship (new handler)', () => {
    const savePath = saveTestFilePath('gen8-swsh', 'sword-friendship-update')
    const swordSaveBytes = new Uint8Array(readFileSync(savePath))
    const swordSave = new SwordShieldSave(emptyPathData, swordSaveBytes)

    const golduckPk8 = swordSave.getMonAt(0, 0)
    if (!golduckPk8) {
      throw Error('Expected Flapple at box 2, slot 4')
    }

    expect(golduckPk8.handlerFriendship).toBe(255)

    const ohpkmFilePath = pkmTestFilePath('ohpkm', 'stanley-friendship-update.ohpkm')
    const ohpkmFileBytes = new Uint8Array(readFileSync(ohpkmFilePath))
    const golduckOhpkm = OHPKM.fromBytes(ohpkmFileBytes.buffer)

    golduckOhpkm.syncWithGameData(golduckPk8, swordSave)

    // sync should have updated friendship
    const updatedhandlerData = golduckOhpkm.findKnownHandler(
      swordSave.tid,
      swordSave.sid,
      OriginGame.Sword
    )
    expect(updatedhandlerData).not.toBeUndefined()
    expect(updatedhandlerData?.friendship).toBe(255)
  })
})

function diffSpans(
  a: Uint8Array,
  b: Uint8Array,
  radix = 16,
  expected = 'expected',
  actual = 'actual'
): string {
  const len = Math.max(a.length, b.length)
  let i = 0

  function hex(n: number) {
    return n.toString(16).padStart(2, '0')
  }

  let out = ''

  while (i < len) {
    if (a[i] === b[i]) {
      i++
      continue
    }

    const start = i
    while (i < len && a[i] !== b[i]) i++
    const end = i - 1

    const aHex = []
    const bHex = []

    for (let j = start; j <= end; j++) {
      aHex.push(a[j] !== undefined ? hex(a[j]) : '--')
      bHex.push(b[j] !== undefined ? hex(b[j]) : '--')
    }

    const prefix = radix === 16 ? '0x' : ''
    out += `Mismatch ${prefix}${start.toString(radix)}-${prefix}${end.toString(radix)} (len=${end - start + 1})\n`
    out += `  ${expected}: ${aHex.join(' ')}\n`
    out += `  ${actual}: ${bHex.join(' ')}\n\n`
  }

  if (out === '') {
    return 'No differences found (arrays match).'
  }

  return out.trim()
}
