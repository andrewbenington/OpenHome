import useBackend from '@openhome-core/backend/useBackend'
import { PKMInterface } from '@openhome-core/pkm/interfaces'
import { OhpkmIdentifier } from '@openhome-core/pkm/Lookup'
import { OHPKM, SyncUpdate } from '@openhome-core/pkm/OHPKM'
import { Gen1IntlSave } from '@openhome-core/save/Gen1IntlSave'
import { Gen1JpSave } from '@openhome-core/save/Gen1JpSave'
import { getSaveRef, SAV, SaveIdentifier } from '@openhome-core/save/interfaces'
import { SAVClass, SaveFileParameters } from '@openhome-core/save/types'
import { buildSaveFile, getPossibleSaveTypes } from '@openhome-core/save/util/load'
import { $R, Errorable, Option, R, Result } from '@openhome-core/util/functional'
import {
  OPENHOME_BOX_SLOTS,
  useBanksAndBoxes,
} from '@openhome-ui/state-zustand/banks-and-boxes/store'
import { AppInfoContext } from '@openhome-ui/state/appInfo'
import { useConvertStrategies } from '@openhome-ui/state/convert-strategies'
import { useItemBag } from '@openhome-ui/state/items'
import { OhpkmStoreData } from '@openhome-ui/state/ohpkm'
import { IdentifierNotPresentError, useOhpkmStore } from '@openhome-ui/state/ohpkm/useOhpkmStore'
import { pokedexUpdatesFromSave } from '@openhome-ui/util/pokedex'
import {
  Generation,
  Item,
  Language,
  OriginGame,
  OriginGames,
  OriginGameWithData,
} from '@pkm-rs/pkg'
import { useContext, useRef } from 'react'
import {
  EmptySlot,
  MonLocation,
  MonWithLocation,
  OpenSavesState,
  SaveMonLocation,
  SavesContext,
} from './reducer'
import { useMonLocationsInternal } from './useMonLocationsInternal'

export type SavesAndBanksManager = Required<Omit<OpenSavesState, 'error' | 'homeData'>> & {
  allOpenSaves: readonly SAV[]

  importMonsToLocation: (mons: PKMInterface[], startingAt: MonLocation) => Promise<OpenSavesState>

  addSave(save: SAV): Promise<Result<SAV, OpenSaveError>>
  buildAndOpenSave: (params?: SaveFileParameters) => Promise<Result<Option<SAV>, OpenSaveError>>
  removeSave(save: SAV): void
  saveBoxNavigateLeft(save: SAV): void
  saveBoxNavigateRight(save: SAV): void
  saveFromIdentifier: (identifier: SaveIdentifier) => SAV

  getMonAtLocation(location: MonLocation): Promise<Option<PKMInterface>>
  getMonsAtLocations(locations: MonLocation[]): Promise<PKMInterface[]>
  countMonsAtLocations(locations: MonLocation[]): number
  getPendingMon(location: MonLocation): Option<PKMInterface | OhpkmIdentifier | EmptySlot>
  overwriteOhpkmAtLocation(location: MonLocation, mon: Option<OhpkmIdentifier>): Promise<void>
  setMonHeldItem(item: Item | undefined, location: MonLocation): Promise<Errorable<null>>
  moveMon(source: MonWithLocation, dest: MonLocation): Promise<Result<null>>
  moveMultipleMons(toMove: MonLocation[], dest: MonLocation): Promise<MoveMonError[]>
  recoverMonToBox(id: OhpkmIdentifier, bankIndex: number): void

  releaseMonAtLocation(location: MonLocation): void
  releaseMonsById(...ids: OhpkmIdentifier[]): void
  trackedMonsToRelease: OhpkmIdentifier[]

  // Bulk operations
  moveBoxToBank(save: SAV): Promise<MovedPokemonCount>
  moveSaveToBank(save: SAV): Promise<MovedPokemonCount>

  // OHPKM modification
  moveMonItemToBag: (monLocation: MonLocation) => Promise<void>
  giveItemToMon: (monLocation: MonLocation, item: Item) => Promise<void>
  revertMonAbility: (monId: OhpkmIdentifier) => Promise<Result<null, IdentifierNotPresentError>>

  allMonsInCurrentBank: () => OhpkmIdentifier[]
}

export const SCAN_FULL_STORE_AND_FIX_HANDLERS = true

export function MissingOhpkmData(identifier: string) {
  return R.Err(`Missing OHPKM data for identifier ${identifier}`)
}

export type OhpkmSaveImportResult = Result<Option<PKMInterface>, IdentifierNotPresentError>
export type DisplacedMonOpenHomeId = Option<OhpkmIdentifier>
export type MovedPokemonCount = number

export type MoveMonError = {
  location: MonLocation
  error: string
}

// should live somewhere else eventually
export function languagesBySaveType(saveType: SAVClass): Language[] {
  return saveType === Gen1IntlSave
    ? [Language.English, Language.SpanishSpain, Language.French, Language.German, Language.Italian]
    : []
}

// should live somewhere else eventually
export function originGamesBySaveType(saveType: SAVClass): OriginGameWithData[] {
  switch (saveType) {
    case Gen1IntlSave:
      return OriginGames.allMetadata().filter(
        (data) => data.game !== OriginGame.BlueJpn && data.generation === Generation.G1
      )
    case Gen1JpSave:
      return OriginGames.allMetadata().filter((data) => data.generation === Generation.G1)
    default:
      return []
  }
}

export function useSaves(): SavesAndBanksManager {
  const ohpkmStore = useOhpkmStore()
  const backend = useBackend()
  const [, , getEnabledSaveTypes] = useContext(AppInfoContext)
  const {
    openSavesState,
    openSavesDispatch,
    allOpenSaves,
    promptForSaveType,
    promptForSaveDetails,
  } = useContext(SavesContext)
  const filePickerOpen = useRef(false)
  const banksAndBoxes = useBanksAndBoxes()
  const { defaultConvertStrategy } = useConvertStrategies()
  const ItemBag = useItemBag()

  if (openSavesState.error) {
    throw new Error(`Error loading saves state: ${openSavesState.error}`)
  }

  const {
    getCurrentBank,

    getMonAtHomeLocation,
    homeLocationIsEmpty,
    clearAtHomeLocation,
    setAtHomeLocation,
    findHomeLocation,

    allMonsInCurrentBank,
    firstHomeBoxEmptySlot,
  } = banksAndBoxes

  const {
    getMonAtLocation,
    getMonsAtLocations,
    countMonsAtLocations,
    getPendingMon,

    moveMon,
    moveOhpkmToHome,

    overwriteMonAtSaveLocation,
    overwriteOhpkmAtLocation,
    clearMonAtSaveLocation,

    // Bulk operations
    moveBoxToBank,
    moveSaveToBank,
  } = useMonLocationsInternal()

  const saveFromIdentifier = (identifier: SaveIdentifier) =>
    openSavesState.openSaves[identifier].save

  const getMonAtSaveLocation = (location: SaveMonLocation) => {
    const save = openSavesState.openSaves[location.saveIdentifier].save
    return save.getMonAt(location.box, location.boxSlot)
  }

  const importMonsToLocation = async (
    mons: PKMInterface[],
    startingAt: MonLocation
  ): Promise<OpenSavesState> => {
    const addedMons: OHPKM[] = []
    const dest = startingAt
    const newState = { ...openSavesState }

    if (dest.isHome) {
      let nextSlot = dest

      const currentBankBoxCount = getCurrentBank().boxes.size
      for (const mon of mons) {
        while (!homeLocationIsEmpty(nextSlot) && nextSlot.box < currentBankBoxCount) {
          if (nextSlot.boxSlot >= OPENHOME_BOX_SLOTS - 1) {
            nextSlot = { ...nextSlot, boxSlot: 0, box: nextSlot.box + 1 }
          } else {
            nextSlot = { ...nextSlot, boxSlot: nextSlot.boxSlot + 1 }
          }
        }

        if (nextSlot.box < currentBankBoxCount) {
          const homeMon = mon instanceof OHPKM ? mon : OHPKM.fromMonUnknownSave(mon)
          await ohpkmStore.insertOrUpdate(homeMon)

          moveOhpkmToHome(homeMon.openhomeId, nextSlot, true)
          addedMons.push(homeMon)
        }
      }
    } else {
      let nextIndex = dest.boxSlot
      const tempSave = saveFromIdentifier(dest.saveIdentifier)

      for (const mon of mons) {
        while (
          tempSave.getMonAt(dest.box, nextIndex) &&
          nextIndex < tempSave.boxRows * tempSave.boxColumns
        ) {
          nextIndex++
        }
        if (nextIndex < tempSave.boxRows * tempSave.boxColumns) {
          const homeMon = mon instanceof OHPKM ? mon : OHPKM.fromMonInSave(mon, tempSave)

          const converted = await ohpkmStore.updateAndConvertForSave(homeMon, tempSave)
          if (R.isErr(converted)) {
            console.error(converted.error)
            continue
          }

          await overwriteMonAtSaveLocation(undefined, converted.data, dest)
          addedMons.push(homeMon)
          nextIndex++
        }
      }

      newState.openSaves[dest.saveIdentifier].save = tempSave
    }

    return { ...newState }
  }

  const saveBoxNavigateLeft = (save: SAV) => {
    openSavesDispatch({
      type: 'set_save_box',
      payload: {
        boxIndex: save.currentPCBox > 0 ? save.currentPCBox - 1 : save.getBoxCount() - 1,
        save,
      },
    })
  }

  const saveBoxNavigateRight = (save: SAV) => {
    openSavesDispatch({
      type: 'set_save_box',
      payload: {
        boxIndex: (save.currentPCBox + 1) % save.getBoxCount(),
        save,
      },
    })
  }

  function logSyncUpdates(updates: SyncUpdate[], nickname: string, ohpkmId: string) {
    const payload = { ohpkm_id: ohpkmId, event: 'game_data_sync' }

    if (updates.length > 0) {
      void backend.log('DEBUG', `synced ${nickname} with game data`, { ...payload, updates })
    }

    for (const update of updates) {
      const message = `${nickname}: ${update.message ?? `Updated ${update.field} from ${JSON.stringify(update.prevValue)} to ${JSON.stringify(update.newValue)}`}`

      void backend.log('INFO', message, payload)
    }
  }

  const addSave = async (save: SAV): Promise<Result<SAV, OpenSaveError>> => {
    try {
      await backend.addRecentSave(getSaveRef(save))
      const result = await backend.registerInPokedex(pokedexUpdatesFromSave(save))
      if (R.isErr(result)) {
        console.error('Error registering pokedex entries from save:', result.error)
      }

      // this looks for tracked Pokémon that have a handler name/gender but no other data for that handler,
      // checks to see if the save file matches the handler data, and fills out the other handler data from the save
      // file if so. This is for fixing mons from before visited save data was fully tracked.
      // if this
      if (SCAN_FULL_STORE_AND_FIX_HANDLERS) {
        await ohpkmStore.scanFullStoreAndFixHandlers(save)
      }

      const lookupResult = await ohpkmStore.loadIfTrackedBatch(save.getAllMons())
      if (R.isErr(lookupResult)) return R.Err({ type: 'OTHER', cause: lookupResult.error })

      const toUpdate: OhpkmStoreData = {}
      for (const [mon, existingOhpkm] of lookupResult.data) {
        if (existingOhpkm) {
          const updates = existingOhpkm.syncWithGameData(mon, save)
          logSyncUpdates(updates, mon.nickname, existingOhpkm.openhomeId)

          toUpdate[existingOhpkm.openhomeId] = existingOhpkm
        }

        mon.free?.()
      }

      await ohpkmStore.insertOrUpdateAll(toUpdate)
      openSavesDispatch({ type: 'add_save', payload: save })
      return R.Ok(save)
    } catch (e) {
      console.error(e)
      return R.Err({ type: 'OTHER', cause: String(e) })
    }
  }

  const buildAndOpenSave = async (
    params?: SaveFileParameters
  ): Promise<Result<Option<SAV>, OpenSaveError>> => {
    if (!params) {
      filePickerOpen.current = true
      const result = await backend.pickFile()
      filePickerOpen.current = false

      if (R.isErr(result)) {
        return R.Err({ type: 'SELECT_FILE', cause: result.error })
      }
      if (!result.data) return R.Ok(undefined)
      params = { path: result.data }
    }

    if (allOpenSaves.some((other) => other.filePath.raw === params.path.raw)) {
      return R.Err({ type: 'ALREADY_OPEN' })
    }

    const bytesResult = await backend.loadSaveFile(params.path)
    if (R.isErr(bytesResult)) {
      return R.Err({ type: 'READ_FILE', cause: bytesResult.error })
    }

    const fileBytes = bytesResult.data.fileBytes
    console.dir(fileBytes)

    const saveTypes = getPossibleSaveTypes(fileBytes, getEnabledSaveTypes())

    let saveType: Option<SAVClass>
    switch (saveTypes.length) {
      case 0:
        return R.Err({ type: 'UNRECOGNIZED' })
      case 1:
        saveType = saveTypes[0]
        break
      default:
        saveType = await promptForSaveType(saveTypes)
    }

    if (!saveType) {
      // user cancelled selection
      return R.Ok(undefined)
    }

    // Some games don't store language and/or the specific game in the save file, so prompt the user if
    // this information isn't known
    if (
      (saveType === Gen1IntlSave && (!params.game || !params.language)) ||
      (saveType === Gen1JpSave && !params.game)
    ) {
      const details = await promptForSaveDetails({
        saveType,
        guessedGame: params.game,
        possibleGames: originGamesBySaveType(saveType).map((v) => v.game),
        guessedLanguage: params.language,
        possibleLanguages: languagesBySaveType(saveType),
      })

      if (details) {
        params.game = details.game
        params.language = details.language
      } else {
        // user cancelled selection
        return R.Ok(undefined)
      }
    }

    const result = buildSaveFile(fileBytes, saveType, params)

    if (R.isErr(result)) {
      return R.Err({
        type: 'BUILD_SAVE',
        cause: result.error,
      })
    }
    const saveFile = result.data

    if (!saveFile) {
      return R.Err({ type: 'UNRECOGNIZED' })
    } else {
      return addSave(saveFile)
    }
  }

  const removeSave = (save: SAV) => {
    openSavesDispatch({ type: 'remove_save', payload: save })
  }

  const setMonHeldItem = async (
    item: Item | undefined,
    location: MonLocation
  ): Promise<Errorable<null>> => {
    const itemIndex = item?.index ?? 0
    let ohpkm: OHPKM
    if (location.isHome) {
      const identifier = getMonAtHomeLocation(location)
      if (!identifier) return R.Ok(null)

      const result = await ohpkmStore.tryLoadFromId(identifier)
      if (R.isErr(result)) {
        return MissingOhpkmData(identifier)
      }

      ohpkm = result.data
    } else {
      const mon = getMonAtSaveLocation(location)
      if (!mon) return R.Ok(null)

      const save = saveFromIdentifier(location.saveIdentifier)
      ohpkm = await ohpkmStore.loadOrStartTracking(mon, save, save)

      const converted = save.convertOhpkm(ohpkm, defaultConvertStrategy)
      if (R.isErr(converted)) {
        return R.Ok(null)
      }

      save.setMonAt(location.box, location.boxSlot, converted.data)
      save.updatedBoxSlots.push({ box: location.box, boxSlot: location.boxSlot })
    }

    ohpkm.heldItemIndex = itemIndex
    await ohpkmStore.insertOrUpdate(ohpkm)

    return R.Ok(null)
  }

  const revertMonAbility = async (
    identifier: OhpkmIdentifier
  ): Promise<Result<null, IdentifierNotPresentError>> => {
    const result = await ohpkmStore.tryLoadFromId(identifier)
    if (R.isErr(result)) return result

    const mon = result.data
    mon.revertAbilityByNum()

    await ohpkmStore.insertOrUpdate(mon)
    return R.Ok(null)
  }

  const releaseMonById = (id: OhpkmIdentifier) => {
    openSavesDispatch({ type: 'release_mon_by_id', payload: id })
    const location = findHomeLocation(id)
    if (location) {
      clearAtHomeLocation(location)
    }
  }

  const releaseMonAtLocation = (location: MonLocation) => {
    if (location.isHome) {
      const displacedMonIdentifier = getMonAtHomeLocation(location)
      clearAtHomeLocation(location)
      if (!displacedMonIdentifier) return // slot is empty

      openSavesDispatch({
        type: 'release_mon_by_id',
        payload: displacedMonIdentifier,
      })
    } else {
      const releasedMon = clearMonAtSaveLocation(location)
      $R(releasedMon).do((mon) => {
        if (mon) {
          openSavesDispatch({
            type: 'release_mon_by_id',
            payload: mon,
          })
        }
      })
    }
  }

  const releaseMonsById = (...ids: OhpkmIdentifier[]) => {
    ids.forEach(releaseMonById)
  }

  const recoverMonToBox = (id: OhpkmIdentifier, boxIndex: number) => {
    const box = getCurrentBank().boxes.get(boxIndex)
    if (!box) {
      console.error(`box does not exist (index ${boxIndex})`)
      return
    }

    const firstEmptyIndex = firstHomeBoxEmptySlot(boxIndex)
    if (firstEmptyIndex === undefined) {
      console.error(`box at index ${boxIndex} is full`)
      return
    }

    setAtHomeLocation({ bank: getCurrentBank().index, box: boxIndex, boxSlot: firstEmptyIndex }, id)
  }

  const moveMonItemToBag = async (monLocation: MonLocation) => {
    const destMon = await getMonAtLocation(monLocation)
    if (!destMon?.heldItemIndex) return
    ItemBag.addItem(destMon.heldItemIndex, 1)
    await setMonHeldItem(undefined, monLocation)
  }

  const giveItemToMon = async (monLocation: MonLocation, item: Item) => {
    const destMon = await getMonAtLocation(monLocation)
    if (!destMon) return

    ItemBag.removeItem(item.index, 1)

    // If already holding an item, move it to the bag
    if (destMon?.heldItemIndex !== undefined) {
      ItemBag.addItem(destMon.heldItemIndex, 1)
    }
    await setMonHeldItem(item, monLocation)
  }

  const moveMultipleMons = async (
    toMove: MonLocation[],
    dest: MonLocation
  ): Promise<MoveMonError[]> => {
    const targetSave = dest.isHome ? undefined : saveFromIdentifier(dest.saveIdentifier)

    const nextSaveDestination = (startBox: number, startSlot: number): MonLocation | null => {
      if (!targetSave) return null

      for (let box = startBox; box < targetSave.getBoxCount(); box++) {
        const slotStart = box === startBox ? startSlot : 0

        for (let boxSlot = slotStart; boxSlot < targetSave.boxSlotCount; boxSlot++) {
          if (!targetSave.getMonAt(box, boxSlot)) {
            return {
              isHome: false,
              saveIdentifier: targetSave.identifier,
              box,
              boxSlot,
            }
          }
        }
      }

      return null
    }

    const nextHomeDestination = (startBox: number, startSlot: number): MonLocation | null => {
      if (!dest.isHome) return null

      const currentBank = banksAndBoxes.getCurrentBank()
      const bank = dest.bank

      for (let box = startBox; box < currentBank.boxes.size; box++) {
        const slotStart = box === startBox ? startSlot : 0

        for (let boxSlot = slotStart; boxSlot < OPENHOME_BOX_SLOTS; boxSlot++) {
          const location = { bank, box, boxSlot }
          if (banksAndBoxes.homeLocationIsEmpty(location)) return { isHome: true, ...location }
        }
      }

      return null
    }

    let nextDestination: MonLocation | null = dest.isHome
      ? nextHomeDestination(dest.box, dest.boxSlot)
      : nextSaveDestination(dest.box, dest.boxSlot)

    const errors: MoveMonError[] = []

    for (const sourceLoc of toMove) {
      if (!nextDestination) break

      const currMon = await getMonAtLocation(sourceLoc)
      if (!currMon) continue

      if (
        !dest.isHome &&
        targetSave &&
        !targetSave.supportsMon(currMon.nationalDex, currMon.formIndex)
      ) {
        continue
      }

      if (
        currMon.heldItemIndex &&
        !dest.isHome &&
        targetSave &&
        !targetSave.supportsItem(currMon.heldItemIndex)
      ) {
        await moveMonItemToBag(sourceLoc)
      }

      const location = nextDestination

      await moveMon(sourceLoc, nextDestination).then(
        R.peekErr((error) => errors.push({ location, error }))
      )

      nextDestination = nextDestination.isHome
        ? nextHomeDestination(nextDestination.box, nextDestination.boxSlot + 1)
        : nextSaveDestination(nextDestination.box, nextDestination.boxSlot + 1)
    }

    return errors
  }

  return {
    ...openSavesState,
    allOpenSaves,
    importMonsToLocation,

    addSave,
    buildAndOpenSave,
    removeSave,
    saveBoxNavigateLeft,
    saveBoxNavigateRight,
    saveFromIdentifier,

    getMonAtLocation,
    getMonsAtLocations,
    countMonsAtLocations,
    getPendingMon,
    overwriteOhpkmAtLocation,
    setMonHeldItem,
    moveMon,
    moveMultipleMons,
    recoverMonToBox,

    releaseMonAtLocation,
    releaseMonsById,
    trackedMonsToRelease: openSavesState.monsToRelease.filter(
      (toRelease) => typeof toRelease === 'string'
    ),

    // Bulk operations
    moveBoxToBank,
    moveSaveToBank,
    moveMonItemToBag,
    giveItemToMon,
    revertMonAbility,

    allMonsInCurrentBank,
  }
}

export function moveMonWithinSave(save: SAV, source: SaveMonLocation, dest: SaveMonLocation) {
  const sourceMon = save.getMonAt(source.box, source.boxSlot)
  const displacedMon = save.getMonAt(dest.box, dest.boxSlot)
  save.setMonAt(dest.box, dest.boxSlot, sourceMon)
  save.updatedBoxSlots.push({ box: dest.box, boxSlot: dest.boxSlot })
  save.setMonAt(source.box, source.boxSlot, displacedMon)
  save.updatedBoxSlots.push({ box: source.box, boxSlot: source.boxSlot })
}

export type OpenSaveError =
  | {
      type: 'ALREADY_OPEN'
    }
  | {
      type: 'SELECT_FILE'
      cause: string
    }
  | {
      type: 'READ_FILE'
      cause: string
    }
  | {
      type: 'UNRECOGNIZED'
    }
  | {
      type: 'BUILD_SAVE'
      cause: string
    }
  | {
      type: 'OTHER'
      cause: string
    }

export type OpenSaveErrorType = OpenSaveError['type']

export function saveErrorTitle(errorType: OpenSaveErrorType): string {
  switch (errorType) {
    case 'SELECT_FILE':
      return 'Error Selecting File'
    case 'READ_FILE':
      return 'Error Reading File'
    case 'UNRECOGNIZED':
      return 'Error Detecting Save'
    case 'BUILD_SAVE':
      return 'Save File Invalid'
    case 'ALREADY_OPEN':
      return 'Already Open'
    case 'OTHER':
      return 'Error Opening Save'
  }
}

export function saveErrorMessage(error: OpenSaveError): string {
  switch (error.type) {
    case 'SELECT_FILE':
    case 'READ_FILE':
    case 'BUILD_SAVE':
    case 'OTHER':
      return error.cause
    case 'UNRECOGNIZED':
      return 'The selected file was not recognized as a supported save file.'
    case 'ALREADY_OPEN':
      return 'The selected save file is already open'
  }
}

export type SaveErrorType =
  | 'TransactionStart'
  | 'TransactionCommit'
  | 'IdentifierNotTracked'
  | 'PkmConversion'
  | 'SaveItemBagData'
  | 'SaveWriter'
  | 'Backend'
  | 'ReloadLookup'

export type SaveError = { _SaveErrorType: SaveErrorType; message: string }

export const SaveError: Record<SaveErrorType, (message: string) => SaveError> = {
  TransactionStart: (message: string): SaveError => ({
    _SaveErrorType: 'TransactionStart',
    message,
  }),
  TransactionCommit: (message: string): SaveError => ({
    _SaveErrorType: 'TransactionCommit',
    message,
  }),
  IdentifierNotTracked: (message: string): SaveError => ({
    _SaveErrorType: 'IdentifierNotTracked',
    message,
  }),
  PkmConversion: (message: string): SaveError => ({
    _SaveErrorType: 'PkmConversion',
    message,
  }),
  SaveItemBagData: (message: string): SaveError => ({
    _SaveErrorType: 'SaveItemBagData',
    message,
  }),
  SaveWriter: (message: string): SaveError => ({
    _SaveErrorType: 'SaveWriter',
    message,
  }),
  Backend: (message: string): SaveError => ({
    _SaveErrorType: 'Backend',
    message,
  }),
  ReloadLookup: (message: string): SaveError => ({
    _SaveErrorType: 'ReloadLookup',
    message,
  }),
}

function formatErrorType(errorType: SaveErrorType): string {
  switch (errorType) {
    case 'TransactionStart':
      return 'Error opening transaction'
    case 'TransactionCommit':
      return 'Error committing transaction'
    case 'IdentifierNotTracked':
      return 'Encountered identifier without tracking data'
    case 'PkmConversion':
      return 'Error converting OHPKM for save'
    case 'SaveItemBagData':
      return 'Error saving item bag'
    case 'SaveWriter':
      return 'Error encrypting or writing save to bytes'
    case 'Backend':
      return 'Unexpected backend error'
    case 'ReloadLookup':
      return 'Error reloading lookup tables'
  }
}

export function formatSaveError(error: SaveError) {
  return `${formatErrorType(error._SaveErrorType)}: ${error.message}`
}
