import {
  decodeGbStringInternational,
  decodeGbStringJapanese,
  encodeGbStringJapanese,
  encodeGen1StringInternational,
} from '@pkm-rs/pkg'
import { expect } from 'vitest'
import { GBStringDictInt, GBStringDictJpn } from './stringConversion'

test('GBStringDictJpn snapshot remains identical', () => {
  // expect(GBStringDictJpn).toMatchSnapshot('GBStringDictJpn')
  const rustDict: Record<string, string> = {}
  for (const [key] of Object.entries(GBStringDictJpn)) {
    const decoded = decodeGbStringJapanese(parseInt(key))
    if (decoded !== undefined) rustDict[key] = decoded
  }
  expect(rustDict).toMatchSnapshot('GBStringDictJpn')
})

test('GBStringDictJpn-reverse snapshot remains identical', () => {
  const rustDict: Record<string, string> = {}
  for (const [, value] of Object.entries(GBStringDictJpn)) {
    const encoded = encodeGbStringJapanese(value)
    if (encoded !== undefined) rustDict[value] = encoded.toString()
  }
  expect(rustDict).toMatchSnapshot('GBStringDictJpn-reversed')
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
