import { ConvertStrategy, Language } from '@pkm-rs/pkg'

export type PkmBuildOptions = (PkmBuildOptionsFromBytesOnly | PkmBuildOptionsConvertOnly) &
  UniversalPkmBuildOptions

type UniversalPkmBuildOptions = {
  languageOverride?: Language
}

export type PkmFromBytesOptions = PkmBuildOptionsFromBytesOnly & UniversalPkmBuildOptions

type PkmBuildOptionsFromBytesOnly = {
  encrypted?: boolean
  strategy?: never
}

type PkmBuildOptionsConvertOnly = {
  encrypted?: never
  strategy: ConvertStrategy
}
