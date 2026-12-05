import { PK7 } from '@openhome-core/pkm'
import { xorChecksum16BitLe } from '@openhome-core/util/byteLogic'
import { R } from '@openhome-core/util/functional'
import { readFileSync } from 'fs'
import path from 'path'
import { assert, beforeAll, describe, expect, test } from 'vitest'
import { MemeKey, pokedexAndSaveFileMemeKey } from '../encryption/MemeKey'
import { Gen7AlolaSave } from '../Gen7AlolaSave'
import { PathData } from '../util/path'
import { initializeWasm } from './init'

beforeAll(initializeWasm)

function saveTestFilePath(...pathElements: string[]): string {
  return path.join(__dirname, 'save-files', 'gen7-alola', ...pathElements)
}

describe('gen 7 save files', () => {
  let ultraSunSave: Gen7AlolaSave
  let saveBytes: Uint8Array

  beforeAll(() => {
    const savePath = saveTestFilePath('ultrasun')

    saveBytes = new Uint8Array(readFileSync(savePath))

    const parsedPath: PathData = {
      raw: 'save-files/ultrasun',
      name: 'ultrasun',
      dir: 'save-files',
      ext: '',
      separator: '/',
    }

    ultraSunSave = new Gen7AlolaSave(parsedPath, saveBytes)
  })

  test('should have expected trainer name', () => {
    expect(ultraSunSave.name).toBe('RoC')
  })

  test('first mon is as expected', () => {
    expect(ultraSunSave.getMonAt(0, 0)?.nickname === 'Bulbasaur')
  })

  test("wasm decryption doesn't modify original bytes", () => {
    const bulbasaurBytes = ultraSunSave.getMonAt(0, 0)?.toPCBytes()
    assert(bulbasaurBytes !== undefined)

    const firstPull = PK7.fromBytes(bulbasaurBytes, { encrypted: true })
    const secondPull = PK7.fromBytes(bulbasaurBytes, { encrypted: true })

    expect(firstPull.calculateChecksum()).toBe(secondPull.calculateChecksum())
  })
})

describe('moon save file', () => {
  let moonSav: Gen7AlolaSave
  let saveBytes: Uint8Array

  beforeAll(() => {
    const savePath = saveTestFilePath('moon')
    saveBytes = new Uint8Array(readFileSync(savePath))

    const parsedPath: PathData = {
      raw: 'save-files/moon',
      name: 'moon',
      dir: 'save-files',
      ext: '',
      separator: '/',
    }

    moonSav = new Gen7AlolaSave(parsedPath, saveBytes)
  })

  test('should have expected trainer name', () => {
    expect(moonSav.name).toBe('RoC')
  })

  test('output of to_bytes doesnt change', () => {
    const writer = R.assert(moonSav.prepareWriter())
    expect(xorChecksum16BitLe(writer.bytes)).toBe(0x3065)
  })

  test('first mon is as expected', () => {
    expect(moonSav.getMonAt(0, 0)?.nickname === 'Bulbasaur')
  })
})

describe('meme key', () => {
  let saveBytes: Uint8Array

  beforeAll(() => {
    const savePath = saveTestFilePath('moon')

    saveBytes = new Uint8Array(readFileSync(savePath))
  })

  test('meme key values are accurate', () => {
    const memeKey = new MemeKey(saveBytes)
    expect(memeKey.getPrivateKeyU16()).toBe(
      '775455668fff3cba3026c2d0b26b8085895958341157aeb03b6b0495ee57803e2186eb6cb2eb62a71df18a3c9c6579077670961b3a6102dabe5a194ab58c3250aed597fc78978a326db1d7b28dcccb2a3e014edbd397ad33b8f28cd525054251'
    )
    expect(memeKey.getPublicKeyU16()).toBe('5224')
    expect(memeKey.getModU16()).toBe(
      'd9040000fb0400000e28000008280000de0400003b060000da0400005ec800000628000056130000f50400001e060000ee0400004e5b01005b14000007300000f304000057070000c0060000f90400000f2800005918000053200000ef04000028'
    )
  })

  test('meme key aes encrypt', () => {
    const memeKey = new MemeKey(pokedexAndSaveFileMemeKey)
    expect(memeKey.getAesEncryptedFirst100Hex(saveBytes)).toBe(
      '2d0070051d0070054d007004dd007000cd007004ed00700d9040000fb0400000e28000008280000de0400003b060000da0400005ec800000628000056130000f50400001e060000ee0400004e5b01005b14000007300000f304000057070000c0060000'
    )
  })

  // only using the first 1000 bytes, because creating a hex string using the output of the whole save file results in an enormous string that takes forever to build

  test('rsa public key', () => {
    const memeKey = new MemeKey(pokedexAndSaveFileMemeKey)
    expect(memeKey.getRsaPublicHex(saveBytes.slice(0, 1000))).toBe(
      '2aba82bedb9bf467703ab8047adb8179614ec3e5467da6a63eb9fa05e4bdbc2eea3e1c24d3080fc9ceebb5a29957ec6d7b39cdcaf3ad0d0425a139c23f893205b130150a01d40307e3db93700afbb7481927ffaff89631f7d93d8f5595328e21'
    )
  })

  test('rsa private key', () => {
    const memeKey = new MemeKey(pokedexAndSaveFileMemeKey)
    expect(memeKey.getRsaPrivateHex(saveBytes.slice(0, 1000))).toBe(
      '1fd81da0c10c63dcf3cbd1d0703190477736ee9cdba46ce8dee9bcaeace1457f79b0ffd9ea8031f60c56ccacc8acdea4c7bc54e540308673e35c15d1b907034627fb65a427d7f4b1ff2b6c84e6058698ac62dd66b74db21c7c301bf55d9e5fde'
    )
  })

  // Use this when testing LGPE in Rust

  // test('sign meme data in place', () => {
  //   const signed = SignMemeDataInPlace(saveBytes.slice(0, 1000))
  //   expect(bytesBeHexString(signed)).toBe(
  //     '2d0070051d0070054d007004dd007000cd007004ed00700d9040000fb0400000e28000008280000de0400003b060000da0400005ec800000628000056130000f50400001e060000ee0400004e5b01005b14000007300000f304000057070000c0060000f90400000f2800005918000053200000ef04000028050000522400000d540000e0040000f70400001a06000046120000f004000003050000740700000b3c0000f8040000f105000001b80700df040000f6080000ec050000ef050000ed050000470e0000390800000a040000ee050000581400003708000000090000550b000009040000e40400004305000042050000190600003f0400004c040000ed0400008a060000a7060000730700001b070000580b00000f0500006f070000ec0400000e050000450a0000e1040000538b00000c050000740400007504000076040000770400004405000088070000890700008a0700008b0700008c0700008d0700008e0700008f070000900700009107000092070000930700009407000095070000960700009707000098070000e70400005c040000410500005a0800001a05000094060040a60600409306000095060000ea0000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000ab0f33c17012f8228d4119f14d5d9cd8031b502b33463e092a60d64780003631dbe6b2716c695828b35c41d815ab72eeee0df950936f56d5d0bfee96c5a2a2f1202953265253d508cd2bc54cea4d56ede3c93ce418b9cc0566cccfa32bd42833'
  //   )
  // })
})
