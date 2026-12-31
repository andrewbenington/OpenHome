import { R } from '@openhome-core/util/functional'
import { Errorable } from '../../util/functional'
import { SAV } from '../interfaces'
import { SAVClass, SaveFileParameters } from '../types'

export const getPossibleSaveTypes = (
  bytes: Uint8Array,
  supportedSaveTypes: SAVClass[]
): SAVClass[] => {
  return supportedSaveTypes.filter((saveType) => saveType.fileIsSave(bytes))
}

export const buildUnknownSaveFile = (
  fileBytes: Uint8Array,
  supportedSaveTypes: SAVClass[],
  params: SaveFileParameters
): Errorable<SAV> => {
  const saveTypes = getPossibleSaveTypes(fileBytes, supportedSaveTypes)

  if (saveTypes.length > 1) {
    return R.Err(
      `Could not distinguish between multiple possible save types for ${params.path.name}: ` +
        saveTypes.map((st) => st.saveTypeName).join(', ')
    )
  }

  const saveType = saveTypes.at(0)

  if (!saveType) {
    return R.Err(`Could not detect save type: ${params.path.raw}`)
  }

  return buildSaveFile(fileBytes, saveType, params)
}

export const buildSaveFile = (
  fileBytes: Uint8Array,
  saveType: SAVClass,
  params: SaveFileParameters
): Errorable<SAV> => {
  try {
    const saveFile = new saveType(fileBytes, params)
    return R.Ok(saveFile)
  } catch (e) {
    return R.Err(String(e))
  }
}
