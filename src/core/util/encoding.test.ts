import { decodeGbStringInternational, encodeGen1StringInternational } from '@pkm-rs/pkg'
import { expect } from 'vitest'
import {
  GBStringDictInt,
  GBStringDictJpn,
  readGameBoyStringFromBytes,
  writeGameBoyStringToBytes,
} from './stringConversion'

test('GBStringDictJpn snapshot remains identical', () => {
  expect(GBStringDictJpn).toMatchSnapshot('GBStringDictJpn')
})

test('GBStringDictJpn-reverse snapshot remains identical', () => {
  const reversed: Record<string, string> = {}
  for (const [key, value] of Object.entries(GBStringDictJpn)) {
    reversed[value] = key
  }
  expect(reversed).toMatchSnapshot('GBStringDictJpn-reversed')
})

test('GBStringDictInt snapshot remains identical', () => {
  const rustDict: Record<string, string> = {}
  for (const [key] of Object.entries(GBStringDictInt)) {
    const decoded = decodeGbStringInternational(parseInt(key))
    if (decoded !== undefined) rustDict[key] = decoded
  }
  expect(rustDict).toMatchSnapshot('GBStringDictInt')
})

test('GBStringDictInt-reverse snapshot remains identical', () => {
  const rustDict: Record<string, string> = {}
  for (const [, value] of Object.entries(GBStringDictInt)) {
    const encoded = encodeGen1StringInternational(value)
    if (encoded !== undefined) rustDict[value] = encoded.toString()
  }
  expect(rustDict).toMatchSnapshot('GBStringDictInt-reversed')
})

const MACHOP_NAME_JPN = 'ワンリキー'

test("Machop's Japanese name is preserved through encoding and decoding", () => {
  const emptyBuffer = new Uint8Array(20).buffer
  const dataView = new DataView(emptyBuffer)
  writeGameBoyStringToBytes(dataView, MACHOP_NAME_JPN, 0, 6, true, 'Jpn')
  const reencoded = readGameBoyStringFromBytes(dataView, 0, 6, 'Jpn')

  expect(reencoded).toBe('ワンリキー')
})
