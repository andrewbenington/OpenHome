import { initializeWasm } from '@openhome-core/pkm/__test__/init'
import { G2SAV } from '@openhome-core/save/G2SAV'
import { emptyPathData } from '@openhome-core/save/util/path'
import { browser } from '@wdio/globals'
import { expect } from 'expect-webdriverio'
import fs from 'node:fs'
import path from 'node:path'
import { OpenHomeUi } from './helpers'

function saveTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, '..', 'sample-data-dir', 'test_saves', ...pathElements)
}

export let crystalSaveFile: G2SAV

describe('Accessing a save mon', () => {
  before(async () => {
    const saveBytes = fs.readFileSync(saveTestFilePath('crystal-shinies.sav'))
    await initializeWasm()
    crystalSaveFile = new G2SAV(emptyPathData, saveBytes)
  })

  afterEach(async () => {
    await browser.refresh()
    await new Promise((r) => setTimeout(r, 500))
  })

  it('should display a Pokémon in a save and switch to the stats tab successfully', async () => {
    await OpenHomeUi.openAnySave()

    await OpenHomeUi.findAndClick('.draggable-mon')
    await OpenHomeUi.findAndClick('button=Stats')

    const hpHeader = await OpenHomeUi.find('th=HP')
    await expect(hpHeader).toHaveText('HP')
  })

  it('should show mon context menu', async () => {
    await OpenHomeUi.openAnySave()

    await OpenHomeUi.findAndRightClick('.draggable-mon')
    await OpenHomeUi.find('.ContextMenuLabel', { expectedText: 'RATICATE' })
  })

  it('should drag a save mon into a Home box, which converts it to OHPKM', async () => {
    await OpenHomeUi.openAnySave()

    const monElement = await OpenHomeUi.find('.draggable-mon')
    const firstHomeSlot = await OpenHomeUi.findHomeSlot(0, 0)

    await OpenHomeUi.dragAndDrop(monElement, firstHomeSlot)

    const ohpkm = firstHomeSlot.$('.draggable-mon')
    await ohpkm.click()

    expect(await OpenHomeUi.getFileTypeSelectValue()).toBe('OHPKM')
  })

  it('should drag a Home mon into a save box, where it continues being displayed as OHPKM', async () => {
    await OpenHomeUi.openAnySave()

    const homeMon = await OpenHomeUi.homeMonElement(0, 5)
    const saveSlot = await OpenHomeUi.findSaveSlot(crystalSaveFile, 0, 5)

    await OpenHomeUi.dragAndDrop(homeMon, saveSlot)
    const saveMon = await saveSlot.$('.draggable-mon').getElement()

    await saveMon.click()

    expect(await OpenHomeUi.getFileTypeSelectValue()).toBe('OHPKM')
  })

  it('should show a plugin sprite', async () => {
    const chimchar = await OpenHomeUi.homeMonElement(0, 1)
    await chimchar.click()

    await OpenHomeUi.findAndClick('button=Summary')
    await OpenHomeUi.selectOption('.file-type-select', 'PK6')

    expect(await OpenHomeUi.getFileTypeSelectValue()).toBe('PK6')

    const monImage = await OpenHomeUi.find('.summary-image')
    expect(await monImage.getAttribute('src')).toContain('gen-6-sprites')
  })
})
