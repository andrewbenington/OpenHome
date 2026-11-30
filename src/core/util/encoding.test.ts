import { expect } from 'vitest'
import { GBStringDictInt, GBStringDictJpn } from './stringConversion'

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

test('GBStringDictJpn snapshot remains identical', () => {
  expect(GBStringDictInt).toMatchSnapshot('GBStringDictInt')
})

test('GBStringDictJpn-reverse snapshot remains identical', () => {
  const reversed: Record<string, string> = {}
  for (const [key, value] of Object.entries(GBStringDictInt)) {
    reversed[value] = key
  }
  expect(reversed).toMatchSnapshot('GBStringDictInt-reversed')
})
