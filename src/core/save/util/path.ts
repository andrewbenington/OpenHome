export type PathData = {
  raw: string
  name: string
  dir: string
  ext: string
  sep: string
}

export const emptyPathData: PathData = {
  raw: '',
  dir: '',
  name: '',
  sep: '/',
  ext: '',
}

export function splitPath(path: PathData) {
  return [...path.dir.split(path.sep).filter((seg) => seg !== ''), path.name]
}

export type PossibleSaves = {
  citra?: PathData[]
  desmume?: PathData[]
  open_emu?: PathData[]
}
