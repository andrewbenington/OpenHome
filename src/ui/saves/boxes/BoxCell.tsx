import useBackend from '@openhome-core/backend/useBackend'
import { bytesToPKM } from '@openhome-core/pkm/FileImport'
import { PKMInterface } from '@openhome-core/pkm/interfaces'
import { OhpkmIdentifier } from '@openhome-core/pkm/Lookup'
import { OHPKM } from '@openhome-core/pkm/OHPKM'
import { DisplayDataOhpkm } from '@openhome-core/pkm/util/pkmInterface'
import { TopRightBadgeMon } from '@openhome-ui/components/badge/TopRightBadge'
import {
  CtxMenuElementBuilder,
  Item,
  Label,
  LoadingItem,
  OpenHomeCtxMenu,
  Submenu,
} from '@openhome-ui/components/context-menu'
import { Dialog } from '@openhome-ui/components/dialog/Dialog'
import { useDisplayError, useTitledErrorDisplay } from '@openhome-ui/hooks/displayError'
import { useMonDisplay } from '@openhome-ui/hooks/monDisplay'
import useMultiSelect from '@openhome-ui/state/drag-and-drop/useMultiSelect'
import { useOhpkmStore } from '@openhome-ui/state/ohpkm'
import { MonLocation, useSaves } from '@openhome-ui/state/saves'
import { FilterableMon, filterApplies } from '@openhome-ui/util/filter'
import { PokedexUpdatableMon, toPokedexUpdatable } from '@openhome-ui/util/pokedex'
import { DISPLAY_COLOR_PRESETS, TAG_PRESETS } from '@openhome-ui/util/tags'
import { Lookup } from '@pkm-rs/pkg'
import { Flex, TextField } from '@radix-ui/themes'
import { CSSProperties, useCallback, useMemo, useState } from 'react'
import '../style.css'
import DraggableMon from './DraggableMon'
import DroppableSpace from './DroppableSpace'

type MonWithOpenHomeId = PKMInterface & { openhomeId: string }

function hasOpenHomeId(mon: { openhomeId?: string }): mon is MonWithOpenHomeId {
  return typeof mon.openhomeId === 'string'
}

interface BoxCellProps {
  title?: string
  onClick: () => void
  onDrop: (_: PKMInterface[]) => void
  disabled?: boolean
  loading?: boolean
  disabledReason?: string
  mon: BoxCellMon | undefined
  borderColor?: string
  dragID: string
  location: MonLocation
  contextMenu?: CtxMenuElementBuilder[]
  isSelected?: boolean
  onToggleSelect: () => void
  multiSelectEnabled?: boolean
  style?: CSSProperties
}

export type BoxCellMon = FilterableMon &
  TopRightBadgeMon &
  DisplayDataOhpkm & {
    heldItemIndex: number
    nickname: string

    isNicknamed?: boolean
    isShiny: () => boolean
    formArgument?: number

    openhomeId?: OhpkmIdentifier
  }

function BoxCell(props: BoxCellProps) {
  const { onClick, onDrop, disabled, disabledReason, mon, borderColor, dragID } = props
  const { location, onToggleSelect, multiSelectEnabled } = props
  const { filter, topRightIndicator, showItem, showShiny } = useMonDisplay()
  const backend = useBackend()
  const displayError = useDisplayError()
  const displayTitledError = useTitledErrorDisplay()

  const { releaseMonAtLocation, moveMonItemToBag } = useSaves()
  const ohpkmStore = useOhpkmStore()
  const { updateMonTags, updateMonDisplayColor, setMonNickname } = ohpkmStore
  const [renameOpen, setRenameOpen] = useState(false)
  const [renameValue, setRenameValue] = useState('')
  const monDisplayState = useMonDisplay()
  const { showBackgroundColor } = monDisplayState
  const { selectContiguousLocationsInBox, isSelected, getSelectionState } = useMultiSelect()

  const isFilteredOut = useMemo(() => {
    return (
      Object.values(filter).some((val) => val !== undefined) &&
      (mon === undefined || !filterApplies(filter, mon))
    )
  }, [filter, mon])

  const selectionState = useMemo(() => {
    return getSelectionState(location)
  }, [getSelectionState, location])

  const onDropFromFiles = useCallback(
    async (files: FileList) => {
      const importedMons: PKMInterface[] = []
      const pokedexUpdateMons: PokedexUpdatableMon[] = []

      for (let i = 0; i < files.length; i++) {
        const file = files[i]
        const bytes = new Uint8Array(await file.arrayBuffer())
        const [extension] = file.name.split('.').slice(-1)

        try {
          const mon = bytesToPKM(bytes, extension.toUpperCase())
          importedMons.push(mon)
          pokedexUpdateMons.push(toPokedexUpdatable(mon))
        } catch (e) {
          displayError('Error Importing Pokémon', `${String(e)}`)
        }

        await backend.registerInPokedex(pokedexUpdateMons)
      }
      onDrop(importedMons)
    },
    [backend, displayError, onDrop]
  )

  const getBackgroundDetails = () => {
    if (disabled) {
      return {
        backgroundBlendMode: 'multiply',
        backgroundColor: '#555',
      }
    }
    return {
      backgroundColor: '#0000',
    }
  }

  const openRenameDialog = useCallback(() => {
    if (!mon) return
    setRenameValue(mon.isNicknamed ? mon.nickname : '')
    setRenameOpen(true)
  }, [mon])

  const confirmRename = useCallback(async () => {
    if (!(mon instanceof OHPKM)) return
    await setMonNickname(
      mon.openhomeId,
      renameValue.trim() || Lookup.speciesName(mon.nationalDex, mon.language)
    )
    setRenameOpen(false)
  }, [renameValue, setMonNickname, mon])

  const tagSubmenu = useMemo(() => {
    if (!mon || !hasOpenHomeId(mon)) return undefined
    const monId = mon.openhomeId

    const builder = Submenu.label('Set Tag')
    for (const preset of TAG_PRESETS) {
      builder.with(Item.label(preset.label).action(() => updateMonTags(monId, [preset])))
    }
    builder.with(Item.label('Clear Tag').action(() => updateMonTags(monId, undefined)))
    return builder
  }, [mon, updateMonTags])

  const displayColorSubmenu = useMemo(() => {
    if (!mon || !hasOpenHomeId(mon)) return undefined
    const monId = mon.openhomeId

    const builder = Submenu.label('Set Display Color')
    for (const preset of DISPLAY_COLOR_PRESETS) {
      builder.with(Item.label(preset.name).action(() => updateMonDisplayColor(monId, preset.color)))
    }
    builder.with(
      Item.label('Clear Display Color').action(() => updateMonDisplayColor(monId, undefined))
    )
    return builder
  }, [mon, updateMonDisplayColor])

  const contextMenuItems = mon
    ? [
        Label.mon(mon),
        Item.label('Change Nickname').action(openRenameDialog),
        tagSubmenu,
        displayColorSubmenu,
        mon.heldItemIndex > 0
          ? LoadingItem.label('Move Item to Bag').action(() => moveMonItemToBag(location))
          : undefined,
        Item.label('Move To Release Area').action(() => releaseMonAtLocation(location)),
      ]
    : undefined

  const dragData = useMemo(
    () => (location && mon ? { ...location, mon } : undefined),
    [location, mon]
  )

  const monDisplayColor = mon?.displayColor

  const cellBackgroundColor = useMemo(() => {
    if (disabled || isFilteredOut) return '#555'
    if (selectionState === 'selected-anchor') return '#96eab6bb'
    if (selectionState === 'selected-nonanchor') return mon ? '#4ade8080' : '#4ade8020'
    if (monDisplayColor && showBackgroundColor) return monDisplayColor
    return '#6662'
  }, [disabled, isFilteredOut, selectionState, monDisplayColor, showBackgroundColor, mon])

  const handleClick = useCallback(
    (e: React.MouseEvent) => {
      // Box Slot Click Handler:
      // - If the slot is empty, do nothing
      // - If multi select is on, toggle selection for the slot unless the option key is held
      //   - The option key acts as a selection bypass, allowing the user to see the Pokémon details even in multi-select mode
      // - If multi select is off, show the Pokémon details unless the shift key is held
      //.  - The shift key lets the user immediately start multi selecting even if multi select was off

      if (!mon) return

      const shouldSelect = !e.altKey && (multiSelectEnabled || e.shiftKey)

      if (shouldSelect) {
        if (e.shiftKey) {
          selectContiguousLocationsInBox(location)
        } else {
          onToggleSelect()
        }
      } else {
        onClick()
      }
    },
    [multiSelectEnabled, mon, onClick, onToggleSelect, location, selectContiguousLocationsInBox]
  )

  const handleMouseEnter = useCallback(
    (e: React.MouseEvent) => {
      if (
        !dragData &&
        multiSelectEnabled &&
        e.buttons === 1 &&
        mon &&
        onToggleSelect &&
        !isSelected
      ) {
        onToggleSelect()
      }
    },
    [dragData, multiSelectEnabled, mon, onToggleSelect, isSelected]
  )

  return (
    <>
      <OpenHomeCtxMenu sections={[contextMenuItems, props.contextMenu]}>
        <div
          className="box-cell"
          style={{
            backgroundColor: cellBackgroundColor,
            borderColor: selectionState === 'unselected' ? borderColor : undefined,
            borderStyle: borderColor ? 'solid' : undefined,
            ...props.style,
          }}
          onDrop={(e) => {
            e.preventDefault()
            e.stopPropagation()
            onDropFromFiles(e.dataTransfer.files).catch(displayTitledError('Error importing file'))
          }}
          onMouseEnter={handleMouseEnter}
          title={disabledReason}
        >
          {mon ? (
            <DroppableSpace dropID={dragID} dropData={location} disabled={disabled}>
              <DraggableMon
                className="draggable-mon"
                onClick={handleClick}
                mon={mon}
                style={{
                  width: '100%',
                  height: '100%',
                  opacity: props.loading ? 0.6 : 1,
                  ...getBackgroundDetails(),
                }}
                dragData={dragData}
                dragID={dragID}
                isSelected={selectionState !== 'unselected'}
                disabled={disabled || isFilteredOut}
                topRightIndicator={topRightIndicator}
                showItem={showItem}
                showShiny={showShiny}
                monDisplayState={monDisplayState}
              />
            </DroppableSpace>
          ) : (
            <DroppableSpace dropID={dragID} dropData={location} disabled={disabled} />
          )}
        </div>
      </OpenHomeCtxMenu>
      {mon instanceof OHPKM && (
        <>
          <Dialog.Container open={renameOpen} onOpenChange={setRenameOpen}>
            <Dialog.Title>Rename {mon.nickname}</Dialog.Title>
            <Dialog.Description>Enter a nickname for this Pokémon</Dialog.Description>
            <Flex direction="column" gap="3" mt="3">
              <TextField.Root
                value={renameValue}
                onChange={(e) => setRenameValue(e.target.value)}
                placeholder={Lookup.speciesName(mon.nationalDex, mon.language)}
              />
              <Dialog.Actions>
                <Dialog.Close>Cancel</Dialog.Close>
                <Dialog.Action type="reset" onClick={() => setRenameValue('')}>
                  Reset
                </Dialog.Action>
                <Dialog.Close type="submit" onClickAsync={confirmRename}>
                  Save
                </Dialog.Close>
              </Dialog.Actions>
            </Flex>
          </Dialog.Container>
        </>
      )}
    </>
  )
}

export default BoxCell
