import { assert, describe, expect, test } from 'vitest'
import path from 'path'

function saveTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'save-files', ...pathElements)
}


describe("I can view a Polished Crystal Pokemon's information", () => {

})