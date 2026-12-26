import { PK7 } from '@openhome-core/pkm'
import { OHPKM } from '@openhome-core/pkm/OHPKM'
import { R } from '@openhome-core/util/functional'
import { EXTRA_SAVE_TYPES, OFFICIAL_SAVE_TYPES } from '@openhome-ui/state/appInfo'
import { ConvertStrategies } from '@pkm-rs/pkg'
import { fail } from 'assert'
import fs, { readFileSync } from 'fs'
import path from 'path'
import { beforeAll, describe, expect, test } from 'vitest'
import { BW2SAV } from '../BW2SAV'
import { BWSAV } from '../BWSAV'
import { DPSAV } from '../DPSAV'
import { G2SAV } from '../G2SAV'
import { G3SAV } from '../G3SAV'
import { Gen1IntlSave } from '../Gen1IntlSave'
import { Gen6Save } from '../Gen6Save'
import { Gen7AlolaSave } from '../Gen7AlolaSave'
import { LegendsArceusSave } from '../Gen89/LegendsArceus'
import { SwordShieldSave } from '../Gen89/SwordShieldSave'
import { HGSSSAV } from '../HGSSSAV'
import { PtSAV } from '../PtSAV'
import { G3RRSAV } from '../radicalred/G3RRSAV'
import { G3UBSAV } from '../unbound/G3UBSAV'
import { walkFiles } from '../util/__test__/monSupport.test'
import { buildUnknownSaveFile } from '../util/load'
import { EMPTY_SAVE_PARAMS, PathData } from '../util/path'
import { initializeWasm } from './init'

beforeAll(initializeWasm)

function saveTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'save-files', ...pathElements)
}

const saveTypesByFilename = {
  'gen2/crystal.sav': 'Crystal',
  'gen3/ruby.sav': 'Ruby',
  'gen3/sapphire.sav': 'Sapphire',
  'gen3/emerald.sav': 'Emerald',
  'gen3/firered.sav': 'FireRed',
  'gen3/radicalred.sav': 'Radical Red',
  'gen3/unbound.sav': 'Unbound',
  'gen5/black.sav': 'Black',
  'gen5/white.sav': 'White',
  'gen7-alola/ultrasun': 'Ultra Sun',
  'gen8-swsh/sword': 'Sword',
  'gen8-la/legendsarceus': 'Legends: Arceus',
}

const allSaveTypes = [
  Gen1IntlSave,
  G2SAV,
  G3SAV,
  G3RRSAV,
  G3UBSAV,
  DPSAV,
  PtSAV,
  HGSSSAV,
  BWSAV,
  BW2SAV,
  Gen6Save,
  Gen7AlolaSave,
  SwordShieldSave,
  LegendsArceusSave,
]

describe('Save file detection - single possibility', () => {
  for (const [fileName, gameName] of Object.entries(saveTypesByFilename)) {
    test(`${fileName} should be Pokémon ${gameName}`, () => {
      const result = buildUnknownSaveFile(
        new Uint8Array(fs.readFileSync(path.join(__dirname, 'save-files', fileName))),
        allSaveTypes,
        EMPTY_SAVE_PARAMS
      )

      if (R.isErr(result)) {
        throw new Error(result.error)
      }

      const saveFile = result.data

      expect(saveFile.gameNameFull).toBe(gameName)
    })
  }
})

describe('Handler trainers', () => {
  let ultraSunSave: Gen7AlolaSave
  let emeraldSave: G3SAV
  let saveBytes: Uint8Array

  beforeAll(() => {
    const savePath = saveTestFilePath('gen7-alola', 'ultrasun')

    saveBytes = new Uint8Array(readFileSync(savePath))

    const parsedPath: PathData = {
      raw: 'save-files/ultrasun',
      name: 'ultrasun',
      dir: 'save-files',
      ext: '',
      sep: '/',
    }

    ultraSunSave = new Gen7AlolaSave(saveBytes, { path: parsedPath })

    emeraldSave = new G3SAV(
      readFileSync(saveTestFilePath('gen3', 'emerald.sav')),
      EMPTY_SAVE_PARAMS
    )

    if (emeraldSave === undefined) {
      fail(`Failed to build save file: got undefined`)
      return
    }
  })

  test('handler trainer data is preserved through OHPKM', () => {
    const pk3 = emeraldSave.getMonAt(5, 0)
    if (!pk3) {
      fail('No PK3 found in Emerald save at box 0 slot 0')
    }

    expect(pk3.trainerID).toBe(emeraldSave.tid)
    const original = OHPKM.fromMonInSave(pk3, emeraldSave)

    // Trade to Ultra Sun
    original.tradeToSave(ultraSunSave)
    // Ultra Sun trainer should be in handlers list
    expect(original.handlers.map((h) => h.id)).toContain(ultraSunSave.tid)
    expect(original.handlerName).toBe(ultraSunSave.name)
    expect(original.isCurrentHandler).toBeTruthy()

    // Ultra Sun trainer should be in handlers list
    const pk7 = R.assert(PK7.fromOhpkm(original, ConvertStrategies.getDefault()))

    expect(pk7.handlerName).toBe(ultraSunSave.name)
    expect(pk7.isCurrentHandler).toBeTruthy()

    // Trade back to Emerald
    original.tradeToSave(emeraldSave)
    expect(original.handlerName).toBe('')
    expect(original.handlerAffection).toBe(0)
    expect(original.handlerFriendship).toBe(0)
    expect(original.isCurrentHandler).toBe(false)
  })

  test('gen 4 empty slot bytes are expected', () => {
    expect(Array.from(HGSSSAV.emptySlotBytes())).toMatchSnapshot()
  })

  test('gen 5 empty slot bytes are expected', () => {
    expect(Array.from(BWSAV.emptySlotBytes())).toMatchSnapshot()
  })
})

describe('save data snapshots', async (test) => {
  for await (const filePath of walkFiles(saveTestFilePath())) {
    const pathData: PathData = { ...path.parse(filePath), raw: filePath, sep: '/' }
    if (pathData.name.startsWith('.')) continue

    const bytes = new Uint8Array(await fs.promises.readFile(filePath))
    const result = buildUnknownSaveFile(bytes, [...OFFICIAL_SAVE_TYPES, ...EXTRA_SAVE_TYPES], {
      path: pathData,
    })

    test(pathData.name, () => {
      if (R.isErr(result)) {
        expect.fail(result.error)
      }

      const save = result.data

      const saveInfo = {
        trainerId: save.tid,
        secretId: save.sid,
        displayId: save.displayID,
        trainerName: save.name,
        game: save.gameNameFull,
        plugin: save.pluginIdentifier,
        language: save.language,
      }

      expect(saveInfo).toMatchSnapshot(`save-file-data-${pathData.name}`)
    })
  }
})
