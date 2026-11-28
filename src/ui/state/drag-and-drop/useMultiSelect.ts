import { partition, range } from '@openhome-core/util/functional'
import { createContext, Dispatch, SetStateAction, useMemo } from 'react'
import { create } from 'zustand'
import { locationKey } from '.'
import { MonLocation } from '../saves'

const useMultiSelectState = create<MultiSelectState>(defaultMultiSelectState)

export const useMultiSelectToggle = () => {
  const setEnabled = (enabled: boolean) =>
    useMultiSelectState.setState({
      multiSelectEnabled: enabled,
      selectedLocations: [],
    })
  const enabled = useMultiSelectState().multiSelectEnabled

  return { enabled, setEnabled }
}

export default function useMultiSelect() {
  const multiSelectState = useMultiSelectState()

  const selectedLocationKeys = useMemo(
    () => new Set(multiSelectState.selectedLocations.map(locationKey)),
    [multiSelectState.selectedLocations]
  )

  const clearSelections = () => {
    useMultiSelectState.setState((prev) => {
      return { ...prev, selectedLocations: [] }
    })
  }

  const isSelected = (location: MonLocation) => selectedLocationKeys.has(locationKey(location))

  const toggleLocationSelected = (location: MonLocation) => {
    useMultiSelectState.setState((prev) => {
      const thisKey = locationKey(location)
      const selectedLocations = isSelected(location)
        ? prev.selectedLocations.filter((other) => locationKey(other) !== thisKey)
        : [...prev.selectedLocations, location]

      return { selectedLocations, multiSelectEnabled: true }
    })
  }

  // like shift + click in desktop file explorers
  const selectContiguousLocationsInBox = (location: MonLocation) => {
    useMultiSelectState.setState((prev) => {
      const { matching: boxSelections, nonmatching: selectionsOutsideBox } = partition(
        multiSelectState.selectedLocations,
        (other) => locationsInSameBox(location, other)
      )

      if (boxSelections.length === 0) {
        return {
          selectedLocations: [...selectionsOutsideBox, location],
          multiSelectEnabled: true,
        }
      }

      const anchor = boxSelections[0]

      if (location.boxSlot < anchor.boxSlot) {
        const updatedBoxSelections: MonLocation[] = range(location.boxSlot, anchor.boxSlot + 1).map(
          (boxSlot) => ({ ...anchor, boxSlot })
        )
        return {
          selectedLocations: [...selectionsOutsideBox, ...updatedBoxSelections],
          multiSelectEnabled: true,
        }
      } else {
        const updatedBoxSelections: MonLocation[] = range(anchor.boxSlot, location.boxSlot + 1).map(
          (boxSlot) => ({ ...anchor, boxSlot })
        )
        return {
          selectedLocations: [...selectionsOutsideBox, ...updatedBoxSelections],
          multiSelectEnabled: true,
        }
      }
    })
  }

  return {
    ...multiSelectState,
    clearSelections,
    isSelected,
    toggleLocationSelected,
    selectContiguousLocationsInBox,
  }
}

export type MultiSelectState = {
  multiSelectEnabled: boolean
  selectedLocations: MonLocation[]
}

export type MultiSelectController = ReturnType<typeof useMultiSelect>

export function defaultMultiSelectState(): MultiSelectState {
  return {
    multiSelectEnabled: false,
    selectedLocations: [],
  }
}

export const MultiSelectContext = createContext<
  [MultiSelectState, Dispatch<SetStateAction<MultiSelectState>>]
>([defaultMultiSelectState(), () => null])

function locationsInSameBox(a: MonLocation, b: MonLocation): boolean {
  return a.isHome === b.isHome && a.bank === b.bank && a.box === b.box
}
