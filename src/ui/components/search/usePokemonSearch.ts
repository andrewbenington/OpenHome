import { Filter } from '@openhome-core/tauri/spectaCommands'
import { Nullable, Option, R } from '@openhome-core/util/functional'
import { O } from '@openhome-core/util/option'
import { isThenable } from '@openhome-core/util/promise'
import { usePokemonTable } from '@openhome-ui/hooks/pokemonTable'
import useOhpkmGrid, { OhpkmRowData } from '@openhome-ui/ohpkmGrid'
import { useOhpkmStore } from '@openhome-ui/state/ohpkm'
import { OriginGame } from '@pkm-rs/pkg'
import { useState } from 'react'
import { SearchController } from './controllers'

export type PokemonSearchController = SearchController<OhpkmRowData> & {
  nickname: Nullable<string>
  setNickname: (name: Nullable<string>) => void
  knownMove: Nullable<string>
  setKnownMove: (name: Nullable<string>) => void
  originGame: Nullable<OriginGame>
  setOriginGame: (name: Nullable<OriginGame>) => void
}

export function usePokemonSearch(...prefilter: Filter[]): PokemonSearchController {
  const [nickname, setNickname] = useState<Nullable<string>>(null)
  const [knownMove, setKnownMove] = useState<Nullable<string>>(null)
  const [originGame, setOriginGame] = useState<Nullable<OriginGame>>(null)
  const [selectedId, setSelectedId] = useState<Option<string>>()
  const ohpkmStore = useOhpkmStore()
  const { preloadRowData } = useOhpkmGrid()

  const filters: Filter[] = prefilter ?? []
  if (knownMove) filters.push({ moveTextPrefixEng: knownMove })
  if (nickname) filters.push({ nicknamePrefix: nickname })
  if (originGame) filters.push({ originGame })

  const table = usePokemonTable('ohpkm-search', filters)

  function clearFields() {
    setNickname(null)
    setKnownMove(null)
    setOriginGame(null)
  }

  function reset() {
    clearFields()
    setSelectedId(undefined)
  }

  function getSelectedMon() {
    if (!selectedId) return undefined

    const lookupResult = ohpkmStore.getById(selectedId)
    if (!lookupResult) return undefined

    return isThenable(lookupResult)
      ? O.after(lookupResult).map(preloadRowData).get()
      : preloadRowData(lookupResult)
  }

  return {
    nickname,
    setNickname,
    knownMove,
    setKnownMove,
    originGame,
    setOriginGame,

    fieldsEmpty: !nickname,
    clearFields,

    loading: table.query.isLoading,
    results: table.currentRows,
    getResults: () =>
      table.query
        .refetch()
        .then(
          (results) => results.data?.pages.filter(R.isOk).flatMap((page) => page.data.results) ?? []
        ),

    getRowId: (mon) => mon.openhomeId,
    selectedId,
    setSelectedId,
    getSelectedItem: getSelectedMon,

    reset,
  }
}
