import useBackend from '@openhome-core/backend/useBackend'
import { SaveFileParameters } from '@openhome-core/save/types'
import { getPluginIdentifier } from '@openhome-core/save/util'
import { splitPath } from '@openhome-core/save/util/path'
import { R } from '@openhome-core/util/functional'
import {
  filterUndefined,
  numericSorter,
  SortableColumn,
  stringSorter,
} from '@openhome-core/util/sort'
import { SaveRef } from '@openhome-core/util/types'
import Badge from '@openhome-ui/components/badge/Badge'
import OpenHomeCtxMenu from '@openhome-ui/components/context-menu/OpenHomeCtxMenu'
import OhoButton from '@openhome-ui/components/OhoButton'
import SortableDataGrid from '@openhome-ui/components/SortableDataGrid'
import { useDisplayError } from '@openhome-ui/hooks/displayError'
import { ErrorIcon } from '@openhome-ui/icons/Icons'
import { AppInfoContext } from '@openhome-ui/state/appInfo'
import { useSaves } from '@openhome-ui/state/saves'
import { OriginGames } from '@pkm-rs/pkg'
import { Flex } from '@radix-ui/themes'
import { useCallback, useContext, useEffect, useEffectEvent, useMemo, useState } from 'react'
import SaveCard from './SaveCard'
import { buildRecentSaveContextElements, formatTime, formatTimeSince, SaveViewMode } from './util'

interface RecentSavesProps {
  onOpen: (data: SaveFileParameters) => Promise<void>
  view: SaveViewMode
  cardSize: number
}

export default function RecentSaves(props: RecentSavesProps) {
  const { onOpen, view, cardSize } = props
  const backend = useBackend()
  const [recentSaves, setRecentSaves] = useState<Record<string, SaveRef>>()
  const savesAndBanks = useSaves()
  const [, , getEnabledSaveTypes] = useContext(AppInfoContext)
  const displayError = useDisplayError()
  const [savePathLoading, setSavePathLoading] = useState<string>()

  const openSavePaths = useMemo(
    () => Object.fromEntries(savesAndBanks.allOpenSaves.map((save) => [save.filePath.raw, true])),
    [savesAndBanks.allOpenSaves]
  )

  const getRecentSaves = useCallback(async () => {
    await backend.getRecentSaves().then(
      R.match(
        (recents) => {
          const extraSaveIdentifiers = getEnabledSaveTypes()
            .map(getPluginIdentifier)
            .filter(filterUndefined)

          // filter out saves from plugins that aren't enabled
          const filteredRecents = Object.entries(recents).filter(
            ([, ref]) =>
              ref.pluginIdentifier === null || extraSaveIdentifiers.includes(ref.pluginIdentifier)
          )

          setRecentSaves(Object.fromEntries(filteredRecents))
        },
        (err) => {
          displayError('Error Getting Recents', err)
          setRecentSaves({})
        }
      )
    )
  }, [backend, displayError, getEnabledSaveTypes])

  const removeRecentSave = useCallback(
    (path: string) =>
      backend.removeRecentSave(path).then(
        R.match(
          async () => getRecentSaves(),
          (err) => {
            displayError('Could Not Remove Save', err)
            return Promise.resolve()
          }
        )
      ),
    [backend, getRecentSaves, displayError]
  )

  const getRecentSavesEvent = useEffectEvent(getRecentSaves)

  useEffect(() => {
    void getRecentSavesEvent()
  }, [])

  const columns: SortableColumn<SaveRef>[] = [
    {
      key: 'open',
      name: '',
      width: '5rem',
      renderCell: (renderParams) => {
        const saveRef = renderParams.row
        return saveRef.valid ? (
          <OhoButton
            className="save-grid-button"
            onClickAsync={async (e) => {
              e.preventDefault()
              setSavePathLoading(saveRef.filePath.raw)
              await new Promise((r) => setTimeout(r, 0))
              await onOpen(saveParamsFromRef(saveRef))
            }}
            loading={savePathLoading !== undefined}
            disabled={saveRef.filePath.raw in openSavePaths}
            title={saveRef.filePath.raw in openSavePaths ? 'Save is already open' : undefined} //! this check should be elsewhere. why is the render function checking if the save is open
          >
            Open
          </OhoButton>
        ) : (
          <button
            className="save-grid-button save-grid-error-button"
            onClick={() =>
              displayError('Invalid Save', 'File is missing, renamed, or inaccessbile')
            }
          >
            <ErrorIcon />
          </button>
        )
      },
      cellClass: 'centered-cell',
    },
    {
      key: 'game',
      name: 'Game',
      width: '10rem',
      renderValue: (value) => (
        <div className="flex-row-centered">
          <Badge.Game
            originGame={value.game ?? undefined}
            plugin={value.pluginIdentifier}
            withName
            tooltip={value.filePath.raw}
          />
        </div>
      ),
      sortFunction: numericSorter((val) => val.game ?? -1),
      getFilterValue: (val) => OriginGames.gameNameShort(val.game ?? -1),
      cellClass: 'centered-cell',
    },
    {
      key: 'trainerDetails',
      name: 'Trainer',
      width: '10rem',
      renderValue: (save) => `${save.trainerName} (${save.trainerID})`,
      sortFunction: stringSorter((save) => `${save.trainerName} (${save.trainerID})`),
    },
    {
      key: 'lastOpened',
      name: 'Last Opened',
      width: '10rem',
      renderValue: (save) => (save.lastOpened ? formatTimeSince(save.lastOpened) : ''),
      sortFunction: numericSorter((val) => val.lastOpened ?? -1),
    },
    {
      key: 'lastModified',
      name: 'Last Modified',
      width: '15rem',
      renderValue: (save) => (save.lastModified ? formatTime(save.lastModified) : ''),
      sortFunction: numericSorter((val) => val.lastModified ?? -1),
    },
    {
      key: 'filePath',
      name: 'Path',
      minWidth: 300,
      renderValue: (save) => (
        <Flex wrap="wrap" direction="row" gap="1" title={save.filePath.raw} align="start" mt="1">
          {splitPath(save.filePath).map((segment, i) => (
            <div
              key={`${save.filePath.raw}_${i}`}
              style={{
                borderRadius: 3,
                fontSize: segment === save.filePath.name ? 12 : 10,
                fontWeight: segment === save.filePath.name ? 'bold' : 'normal',
                lineHeight: 1,
              }}
            >
              {segment}
              {segment !== save.filePath.name && ' >'}
            </div>
          ))}
        </Flex>
      ),
    },
  ]

  const recentSaveContextElements = useCallback(
    (saveRef: SaveRef) => buildRecentSaveContextElements(saveRef, backend, removeRecentSave),
    [backend, removeRecentSave]
  )

  const modifiedColumns = columns.map((column) => {
    const newColumn = { ...column }
    if (newColumn.renderCell) {
      const renderCell = newColumn.renderCell
      newColumn.renderCell = (props) => (
        <OpenHomeCtxMenu elements={recentSaveContextElements(props.row)}>
          <Flex height="100%" align="center" justify="center" width="100%">
            {renderCell(props)}
          </Flex>
        </OpenHomeCtxMenu>
      )
    } else if (newColumn.renderValue) {
      const renderValue = newColumn.renderValue
      newColumn.renderValue = (value) => {
        const rendered = renderValue(value)
        const justify = typeof rendered === 'string' ? 'start' : 'center'
        return (
          <OpenHomeCtxMenu
            key={`save-row-${value.filePath.raw}`}
            elements={recentSaveContextElements(value)}
          >
            <Flex height="100%" align="center" justify={justify} width="100%">
              {rendered}
            </Flex>
          </OpenHomeCtxMenu>
        )
      }
    } else {
      newColumn.renderValue = (value) => {
        const justify = typeof value === 'string' ? 'start' : 'center'
        return (
          <OpenHomeCtxMenu
            key={`save-row-${value.filePath.raw}`}
            elements={recentSaveContextElements(value)}
          >
            <Flex height="100%" align="center" justify={justify} width="100%">
              {value[column.key] as string | number | null}
            </Flex>
          </OpenHomeCtxMenu>
        )
      }
    }
    return newColumn
  })

  return view === 'grid' ? (
    <SortableDataGrid
      rows={Object.values(recentSaves ?? {}).map((save, i) => ({
        ...save,
        index: i,
      }))}
      columns={modifiedColumns}
      defaultSort="lastOpened"
      defaultSortOrder="DESC"
      rowClass={(row) => (row.valid ? undefined : 'datagrid-error-row')}
      enableVirtualization={false}
    />
  ) : (
    <Flex wrap="wrap" direction="row" justify="center" m="4" gap="2">
      {Object.values(recentSaves ?? {})
        .sort((a, b) => (b.lastOpened ?? 0) - (a.lastOpened ?? 0))
        .map((save) => (
          <OpenHomeCtxMenu
            key={save.filePath.raw}
            elements={buildRecentSaveContextElements(save, backend, removeRecentSave)}
          >
            <SaveCard
              save={save}
              onOpen={() => onOpen(saveParamsFromRef(save))}
              onRemove={() => removeRecentSave(save.filePath.raw)}
              size={cardSize}
            />
          </OpenHomeCtxMenu>
        ))}
    </Flex>
  )
}

function saveParamsFromRef(ref: SaveRef): SaveFileParameters {
  return { path: ref.filePath, game: ref.game ?? undefined, language: ref.language ?? undefined }
}
