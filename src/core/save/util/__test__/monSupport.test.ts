import { NationalDex } from '@openhome-core/resources/consts/NationalDex'
import { Gen6Save } from '@openhome-core/save/Gen6Save'
import {
  EXTRA_SAVE_TYPES,
  isOfficialSaveType,
  OFFICIAL_SAVE_TYPES,
} from '@openhome-ui/state/appInfo'
import { ExtraFormIndex, OriginGames } from '@pkm-rs/pkg'
import { describe, expect, test } from 'vitest'
import { supportsMon } from '..'
import { G8LumiSAV } from '../../luminescentplatinum/G8LUMISAV'

import { SAVClass } from '@openhome-core/save/types'
import { R } from '@openhome-core/util/functional'
import { promises as fs } from 'fs'
import path from 'path'
import { inject } from 'vitest'
import { buildUnknownSaveFile } from '../load'
import { PathData } from '../path'

const PROJECT_ROOT = inject('projectRoot')

export function saveTestFilePath(...pathElements: string[]): string {
  return path.join(PROJECT_ROOT, 'test-files', 'save-files', ...pathElements)
}

export async function* walkFiles(dir: string): AsyncGenerator<string> {
  const entries = await fs.readdir(dir, { withFileTypes: true })
  for (const entry of entries) {
    const fullPath = path.join(dir, entry.name)
    if (entry.isDirectory()) {
      yield* walkFiles(fullPath)
    } else if (entry.isFile()) {
      yield fullPath
    }
  }
}

describe('official saves', async (test) => {
  for await (const filePath of walkFiles(saveTestFilePath())) {
    const pathData: PathData = { ...path.parse(filePath), raw: filePath, sep: '/' }
    if (pathData.name.startsWith('.')) continue

    const bytes = new Uint8Array(await fs.readFile(filePath))
    const result = buildUnknownSaveFile(pathData, bytes, [
      ...OFFICIAL_SAVE_TYPES,
      ...EXTRA_SAVE_TYPES,
    ])

    if (R.isErr(result)) {
      expect.fail(result.error)
    }

    const save = result.data

    if (!isOfficialSaveType(save)) continue

    function supportsPikachuExtraForm(extraFormIndex: ExtraFormIndex) {
      return save.supportsMon(NationalDex.Pikachu, 0, extraFormIndex)
    }

    const saveType = save.constructor as SAVClass

    if (OriginGames.isOras(save.origin)) {
      test('ORAS supports cosplay Pikachu', () => {
        function supportsPikachuExtraForm(extraFormIndex: ExtraFormIndex) {
          return supportsMon(Gen6Save, NationalDex.Pikachu, 0, extraFormIndex)
        }

        expect(supportsPikachuExtraForm(ExtraFormIndex.PikachuCosplay)).toBe(true)
        expect(supportsPikachuExtraForm(ExtraFormIndex.PikachuBelle)).toBe(true)
        expect(supportsPikachuExtraForm(ExtraFormIndex.PikachuLibre)).toBe(true)
        expect(supportsPikachuExtraForm(ExtraFormIndex.PikachuPhD)).toBe(true)
        expect(supportsPikachuExtraForm(ExtraFormIndex.PikachuRockStar)).toBe(true)
        expect(supportsPikachuExtraForm(ExtraFormIndex.PikachuPopStar)).toBe(true)
      })
    } else {
      test(`${saveType.saveTypeName} (${save.filePath.name}) save supports standard Pikachu but not Surfing Pikachu`, () => {
        expect(save.supportsMon(NationalDex.Pikachu, 0)).toBe(true)
        expect(supportsPikachuExtraForm(ExtraFormIndex.PikachuSurfing)).toBe(false)
      })
    }
  }
})

describe('Luminescent Platinum', () => {
  test('Luminescent Platinum supports its exclusive forms', () => {
    expect(supportsMon(G8LumiSAV, NationalDex.Eevee, 0, ExtraFormIndex.EeveeBandana)).toBe(true)
    expect(supportsMon(G8LumiSAV, NationalDex.Gengar, 0, ExtraFormIndex.GengarStitched)).toBe(true)
    expect(supportsMon(G8LumiSAV, NationalDex.Onix, 0, ExtraFormIndex.OnixCrystal)).toBe(true)
    expect(supportsMon(G8LumiSAV, NationalDex.Venusaur, 0, ExtraFormIndex.VenusaurClone)).toBe(true)
  })

  test('Luminescent Platinum does not support other ROM hack forms', () => {
    expect(supportsMon(G8LumiSAV, NationalDex.Pikachu, 0, ExtraFormIndex.PikachuSurfing)).toBe(
      false
    )
    expect(supportsMon(G8LumiSAV, NationalDex.Dialga, 0, ExtraFormIndex.DialgaPrimal)).toBe(false)
  })
})
