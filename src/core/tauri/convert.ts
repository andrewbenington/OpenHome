import * as SpectaGenerated from '@openhome-core/tauri/spectaCommands'
import { OriginGameStr } from '@openhome-core/tauri/spectaCommands'
import { NullableOption, Option } from '@openhome-core/util/functional'
import * as PkmRs from '@pkm-rs/pkg'
import { OriginGames } from '@pkm-rs/pkg'

export function toSpectaGender(v: PkmRs.Gender): SpectaGenerated.Gender {
  switch (v) {
    case PkmRs.Gender.Female:
      return 'Female'

    case PkmRs.Gender.Male:
      return 'Male'

    case PkmRs.Gender.Genderless:
      return 'Genderless'

    case PkmRs.Gender.Invalid:
      return 'Invalid'
  }
}

export const toSpectaGenderNullable = convertNullable(toSpectaGender)

export function isOriginGameStr(v: string): v is OriginGameStr {
  return OriginGames.isOriginGameString(v)
}

export function parseOriginGame(v: string): Option<PkmRs.OriginGame> {
  return isOriginGameStr(v) ? PkmRs.OriginGame[v] : undefined
}

export function originToStr(v: PkmRs.OriginGame): OriginGameStr {
  return PkmRs.OriginGame[v] as OriginGameStr
}

export const originToStrNullable = convertNullable(originToStr)

export function convertNullable<P, S>(converter: (v: P) => S): (v: NullableOption<P>) => S | null {
  return (v: P | null | undefined) => (v === undefined || v === null ? null : converter(v))
}
