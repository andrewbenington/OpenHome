import { Option, partition, range } from '@openhome-core/util/functional'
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
      return { ...prev, selectedLocations: [], anchorSelections: [] }
    })
  }

  const isSelected = (location: MonLocation) => selectedLocationKeys.has(locationKey(location))

  const getSelectionState = (location: MonLocation): LocationSelectState =>
    selectedLocationKeys.has(locationKey(location))
      ? locationIsAnchor(multiSelectState, location)
        ? 'selected-anchor'
        : 'selected-nonanchor'
      : 'unselected'

  const toggleLocationSelected = (location: MonLocation) => {
    useMultiSelectState.setState((prev) => {
      const thisKey = locationKey(location)
      const newSelection = !isSelected(location)
      const selectedLocations = newSelection
        ? [...prev.selectedLocations, location]
        : prev.selectedLocations.filter((other) => locationKey(other) !== thisKey)

      const existingAnchor = getAnchorForLocation(prev, location)
      let anchorSelections = prev.anchorSelections
      if (!existingAnchor && newSelection) {
        anchorSelections.push(location)
      } else if (locationIsAnchor(prev, location) && !newSelection) {
        anchorSelections = anchorSelections.filter((other) => locationKey(other) !== thisKey)
        const firstSelection = selectedLocations
          .filter((other) => locationsInSameBox(location, other))
          .at(0)
        if (firstSelection) {
          anchorSelections.push(firstSelection)
        }
      }

      return {
        selectedLocations,
        multiSelectEnabled: true,
        anchorSelections,
      }
    })
  }

  // like shift + click in desktop file explorers
  const selectContiguousLocationsInBox = (location: MonLocation) => {
    useMultiSelectState.setState((prev) => {
      const { matching: boxSelections, nonmatching: selectionsOutsideBox } = partition(
        multiSelectState.selectedLocations,
        (other) => locationsInSameBox(location, other)
      )

      const anchor = getAnchorForLocation(prev, location)

      if (!anchor) {
        return {
          ...prev,
          selectedLocations: [...selectionsOutsideBox, location],
          multiSelectEnabled: true,
          anchorSelections: [...prev.anchorSelections, location],
        }
      }

      const selectRange =
        location.boxSlot < anchor.boxSlot
          ? range(location.boxSlot, anchor.boxSlot + 1)
          : range(anchor.boxSlot, location.boxSlot + 1)
      const updatedBoxSelections: MonLocation[] = selectRange.map((boxSlot) => ({
        ...anchor,
        boxSlot,
      }))
      return {
        ...prev,
        selectedLocations: [...selectionsOutsideBox, ...updatedBoxSelections],
        multiSelectEnabled: true,
      }
    })
  }

  return {
    ...multiSelectState,
    clearSelections,
    isSelected,
    getSelectionState,
    toggleLocationSelected,
    selectContiguousLocationsInBox,
  }
}

export type MultiSelectState = {
  multiSelectEnabled: boolean
  selectedLocations: MonLocation[]
  anchorSelections: MonLocation[]
}

export type LocationSelectState = 'unselected' | 'selected-nonanchor' | 'selected-anchor'

export type MultiSelectController = ReturnType<typeof useMultiSelect>

export function defaultMultiSelectState(): MultiSelectState {
  return {
    multiSelectEnabled: false,
    selectedLocations: [],
    anchorSelections: [],
  }
}

export const MultiSelectContext = createContext<
  [MultiSelectState, Dispatch<SetStateAction<MultiSelectState>>]
>([defaultMultiSelectState(), () => null])

function locationsInSameBox(a: MonLocation, b: MonLocation): boolean {
  return a.isHome === b.isHome && a.bank === b.bank && a.box === b.box
}

function locationsEqual(a: MonLocation, b: MonLocation): boolean {
  return locationsInSameBox(a, b) && a.boxSlot === b.boxSlot
}

function getAnchorForLocation(state: MultiSelectState, location: MonLocation): Option<MonLocation> {
  return state.anchorSelections.find((anchor) => locationsInSameBox(anchor, location))
}

function locationIsAnchor(state: MultiSelectState, location: MonLocation) {
  const anchor = getAnchorForLocation(state, location)
  return anchor !== undefined && locationsEqual(location, anchor)
}
