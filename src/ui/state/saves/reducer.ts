import { PKMInterface } from '@openhome-core/pkm/interfaces'
import { OhpkmIdentifier } from '@openhome-core/pkm/Lookup'
import { PkmFormSpecifiers } from '@openhome-core/pkm/util/pkmInterface'
import { SAV, SaveIdentifier, saveToStringIdentifier } from '@openhome-core/save/interfaces'
import { SAVClass } from '@openhome-core/save/types'
import { Option } from '@openhome-core/util/functional'
import { createContext, Dispatch, Reducer } from 'react'
import { SaveDetails, SaveDetailsPromptData } from './saveDetails'

type OpenSave = {
  index: number
  save: SAV
}

export type OpenSavesState = {
  monsToRelease: (OhpkmIdentifier | PKMInterface)[]
  openSaves: Record<SaveIdentifier, OpenSave>
  pendingMonLocations: PendingMonLocation[] // when moving a mon outside of its original save for the first time, there is a delay before the OHPKM data is created and added to the store. in the meantime, these locations have temporary pokemon data stored in pendingMonLocations so the boxes can immediately show the changes.
  error?: string
}

export type HomeMonLocation = {
  box: number
  boxSlot: number
  isHome: true
  bank: number
  save?: undefined
}

export type SaveMonLocation = {
  box: number
  boxSlot: number
  isHome: false
  bank?: undefined
  saveIdentifier: SaveIdentifier
}

export type MonLocation = SaveMonLocation | HomeMonLocation

export const EMPTY_SLOT = Symbol('EmptySlot')
export type EmptySlot = typeof EMPTY_SLOT

export function isNotEmpty<T>(v: symbol | T): v is Exclude<T, symbol> {
  return v !== EMPTY_SLOT
}

export type PendingSaveMonLocation = SaveMonLocation & {
  mon: OhpkmIdentifier | PKMInterface | EmptySlot
}
export type PendingHomeMonLocation = HomeMonLocation & {
  mon: OhpkmIdentifier | PKMInterface | EmptySlot
}
export type PendingMonLocation = PendingSaveMonLocation | PendingHomeMonLocation

export function isMonLocation(obj: object | undefined): obj is MonLocation {
  return obj !== undefined && 'box' in obj && 'boxSlot' in obj
}

export function locationsEq(first: MonLocation, second: MonLocation): boolean {
  if (first.isHome) {
    if (second.isHome) return homeLocationsEq(first, second)
  } else if (!second.isHome) {
    return saveLocationsEq(first, second)
  }
  return false
}

export function homeLocationsEq(first: HomeMonLocation, second: HomeMonLocation): boolean {
  return first.bank === second.bank && first.box === second.box && first.boxSlot === second.boxSlot
}

export function saveLocationsEq(first: SaveMonLocation, second: SaveMonLocation): boolean {
  return (
    first.saveIdentifier === second.saveIdentifier &&
    first.box === second.box &&
    first.boxSlot === second.boxSlot
  )
}

export type BoxVisibleData = PkmFormSpecifiers & {
  isShiny: () => boolean
  heldItemIndex: number
}

export type MonWithLocation = MonLocation & {
  mon: BoxVisibleData
}

export type OpenSavesAction =
  /*
   *  SAVE FILES
   */
  | {
      type: 'add_save'
      payload: SAV
    }
  | {
      type: 'remove_save'
      payload: SAV
    }
  | {
      type: 'set_save_box'
      payload: { save: SAV; boxIndex: number }
    }
  | {
      type: 'close_all_saves'
      payload?: undefined
    }
  | {
      type: 'add_pending_mon_locations'
      payload: PendingMonLocation[]
    }
  | {
      type: 'remove_pending_mon_locations'
      payload: MonLocation[]
    }
  /*
   *  POKEMON
   */
  | {
      type: 'release_mon_by_id'
      payload: OhpkmIdentifier | PKMInterface
    }
  | {
      type: 'clear_mons_to_release'
      payload?: undefined
    }
  /*
   *  OTHER
   */
  | {
      type: 'clear_updated_box_slots'
      payload?: undefined
    }
  | {
      type: 'set_error'
      payload: string | undefined
    }

export const openSavesReducer: Reducer<OpenSavesState, OpenSavesAction> = (
  state: OpenSavesState,
  action: OpenSavesAction
) => {
  const { type, payload } = action

  switch (type) {
    /*
     *  BANKS
     */
    case 'add_save': {
      const saveIdentifier = saveToStringIdentifier(payload)

      return {
        ...state,
        openSaves: {
          ...state.openSaves,
          [saveIdentifier]: {
            save: payload,
            index: Object.values(state.openSaves).length,
            currentPCBdox: payload.currentPCBox,
          },
        },
      }
    }
    case 'remove_save': {
      delete state.openSaves[saveToStringIdentifier(payload)]
      return { ...state, openSaves: { ...state.openSaves } }
    }
    case 'set_error': {
      return {
        ...state,
        error: payload,
      }
    }
    case 'set_save_box': {
      const { save } = payload
      const identifier = saveToStringIdentifier(payload.save)

      save.currentPCBox = payload.boxIndex
      const newState: OpenSavesState = {
        ...state,
        openSaves: {
          ...state.openSaves,
          [identifier]: {
            ...state.openSaves[identifier],
            save,
          },
        },
      }

      return newState
    }
    case 'release_mon_by_id': {
      if (!state.monsToRelease.includes(action.payload)) {
        state.monsToRelease.push(action.payload)
      }
      return { ...state }
    }
    case 'clear_updated_box_slots': {
      for (const data of Object.values(state.openSaves)) {
        data.save.updatedBoxSlots = []
      }
      return { ...state, openSaves: { ...state.openSaves } }
    }
    case 'clear_mons_to_release': {
      return { ...state, monsToRelease: [] }
    }
    case 'close_all_saves': {
      Object.values(state.openSaves).forEach(({ save }) => save.free())
      return { ...state, openSaves: {} }
    }
    case 'add_pending_mon_locations': {
      return {
        ...state,
        pendingMonLocations: [
          ...state.pendingMonLocations.filter(
            (pending) => !action.payload.some((loc) => locationsEq(loc, pending))
          ),
          ...action.payload,
        ],
      }
    }
    case 'remove_pending_mon_locations': {
      return {
        ...state,
        pendingMonLocations: state.pendingMonLocations.filter(
          (pending) => !action.payload.some((loc) => locationsEq(loc, pending))
        ),
      }
    }
  }
}

export type SavesContextValue = {
  openSavesState: OpenSavesState
  openSavesDispatch: Dispatch<OpenSavesAction>
  allOpenSaves: SAV[]
  promptForSaveType: (possibleSaveTypes: SAVClass[]) => Promise<Option<SAVClass>>
  promptForSaveDetails: (data: SaveDetailsPromptData) => Promise<Option<SaveDetails>>
}

const initialState: OpenSavesState = {
  monsToRelease: [],
  openSaves: {},
  pendingMonLocations: [],
}

export const SavesContext = createContext<SavesContextValue>({
  openSavesState: initialState,
  openSavesDispatch: () => {},
  allOpenSaves: [],
  promptForSaveType: () => Promise.resolve(undefined),
  promptForSaveDetails: () => Promise.resolve(undefined),
})
