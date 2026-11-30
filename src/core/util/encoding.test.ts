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
  expect(GBStringDictInt).toMatchSnapshot('GBStringDictInt')
})

test('GBStringDictInt-reverse snapshot remains identical', () => {
  const reversed: Record<string, string> = {}
  for (const [key, value] of Object.entries(GBStringDictInt)) {
    reversed[value] = key
  }
  expect(reversed).toMatchSnapshot('GBStringDictInt-reversed')
})

// test('GBStringDictInt snapshot remains identical - rust', () => {
//   const rustDict: Record<string, string> = {}
//   for (const [key, value] of Object.entries(GBStringDictInt)) {
//     const decoded = decodeGbStringInternational(parseInt(key, 16))
//     if (decoded !== undefined) rustDict[value] = decoded
//   }
//   expect(GBStringDictInt).toMatchSnapshot('GBStringDictInt')
// })

// test('GBStringDictInt-reversed snapshot remains identical - rust', () => {
//   const rustDict: Record<string, string> = {}
//   for (const [key, value] of Object.entries(GBStringDictInt)) {
//     const encoded = encodeGbStringInternational(value)
//     if (encoded !== undefined) rustDict[key] = encoded.toString()
//   }
//   expect(GBStringDictInt).toMatchSnapshot('GBStringDictInt-reversed')
// })

const MACHOP_NAME_JPN = 'ワンリキー'

test("Machop's Japanese name is preserved through encoding and decoding", () => {
  const emptyBuffer = new Uint8Array(20).buffer
  const dataView = new DataView(emptyBuffer)
  writeGameBoyStringToBytes(dataView, MACHOP_NAME_JPN, 0, 6, true, 'Jpn')
  const reencoded = readGameBoyStringFromBytes(dataView, 0, 6, 'Jpn')

  expect(reencoded).toBe('ワンリキー')
})
