import {G2SAV} from "@openhome-core/save/G2SAV.ts";
import {emptyPathData} from "@openhome-core/save/util/path.ts";
import {Gen2PolishedCrystalSave} from "@openhome-core/save/rom_hacks/polished_crystal/Gen2PolishedCrystalSave.ts";
import {saveTestFilePath} from "@openhome-core/pkm/__test__/Ohpkm.test.ts";
import fs from 'fs'
import { assert, beforeAll, describe, expect, test } from 'vitest'


describe('Summary info of tests loads properly', () => {
  test("Can retrieve nickname properly", () =>  {

    const saveBytes = fs.readFileSync(saveTestFilePath('gen2-polished-crystal', 'standard.sav'))
    const save = new Gen2PolishedCrystalSave(emptyPathData, new Uint8Array(saveBytes))
    let heracross = save.getMonAt(0, 0);
    expect(heracross?.nickname).toEqual("Heracross");

  })
})