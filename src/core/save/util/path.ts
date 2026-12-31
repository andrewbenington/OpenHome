import { SaveFileParameters } from '../types'

export type PathData = {
  raw: string
  name: string
  dir: string
  ext: string
  sep: string
}

export const EMPTY_PATH_DATA: PathData = {
  raw: '',
  dir: '',
  name: '',
  sep: '/',
  ext: '',
}
export const EMPTY_SAVE_PARAMS: SaveFileParameters = {
  path: EMPTY_PATH_DATA,
}

export function splitPath(path: PathData) {
  return [...path.dir.split(path.sep).filter((seg) => seg !== ''), path.name]
}

export type PossibleSaves = {
  citra?: PathData[]
  desmume?: PathData[]
  open_emu?: PathData[]
}
