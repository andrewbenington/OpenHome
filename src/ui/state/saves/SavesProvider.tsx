import { AppBackend } from '@openhome-core/backend/appBackend'
import useBackend from '@openhome-core/backend/useBackend'
import { SAVClass } from '@openhome-core/save/types'
import { $R, Option, partitionResults, R, range, Result } from '@openhome-core/util/functional'
import { NowOrLater } from '@openhome-core/util/promise'
import { Dialog } from '@openhome-ui/components/dialog/Dialog'
import PromptDialog from '@openhome-ui/components/dialog/PromptDialog'
import { ErrorIcon } from '@openhome-ui/components/Icons'
import { useDisplayError } from '@openhome-ui/hooks/displayError'
import { Button, Callout, Flex } from '@radix-ui/themes'
import {
  ReactNode,
  useCallback,
  useEffect,
  useEffectEvent,
  useReducer,
  useRef,
  useState,
} from 'react'
import { useNavigate } from 'react-router'
import { useBanksAndBoxes } from '../../state-zustand/banks-and-boxes/store'
import { useConvertStrategies } from '../convert-strategies'
import { useItemBag } from '../items'
import { useOhpkmStore } from '../ohpkm'
import { openSavesReducer, SavesContext } from './reducer'
import { formatSaveError, SaveError } from './useSaves'

export type SavesProviderProps = {
  children: ReactNode
}

type SaveTypeCallback = (saveType?: NowOrLater<SAVClass>) => unknown

export default function SavesProvider({ children }: SavesProviderProps) {
  const backend = useBackend()

  const [releaseWarningDisplayed, setReleaseWarningDisplayed] = useState(false)
  const [saving, setSaving] = useState(false)
  const [changesSavedDisplayed, setChangesSavedDisplayed] = useState(false)
  const displayError = useDisplayError()
  const [openSavesState, openSavesDispatch] = useReducer(openSavesReducer, {
    monsToRelease: [],
    openSaves: {},
    pendingMonLocations: [],
  })
  const { defaultConvertStrategy } = useConvertStrategies()
  const disambiguationResolver = useRef<Option<SaveTypeCallback>>(undefined)
  const [disambiguationSaveTypes, setDisambiguationSaveTypes] = useState<Option<SAVClass[]>>()
  const navigate = useNavigate()
  const ohpkmStore = useOhpkmStore()
  const { reloadBankStore } = useBanksAndBoxes()
  const itemBag = useItemBag()

  const promptDisambiguation = useCallback(async (possibleSaveTypes: SAVClass[]) => {
    setDisambiguationSaveTypes(possibleSaveTypes)

    return new Promise<Option<SAVClass>>((resolve) => {
      disambiguationResolver.current = resolve
    })
  }, [])

  const allOpenSaves = Object.values(openSavesState.openSaves)
    .sort((a, b) => a.index - b.index)
    .map((data) => data.save)

  const saveChanges = useCallback(
    async (releaseWarningAccepted: boolean): Promise<Result<null, SaveError[]>> => {
      if (saving) return R.Ok(null)

      const shouldReleasePokemon = openSavesState.monsToRelease.length > 0
      if (shouldReleasePokemon && !releaseWarningAccepted) {
        setReleaseWarningDisplayed(true)
        return R.Ok(null)
      }

      setSaving(true)
      const result = await backend.startTransaction()

      if (R.isErr(result)) {
        displayError('Error Starting Save Transaction', result.error)
        setSaving(false)
        return R.Err([SaveError.TransactionStart(result.error)])
      }

      // Write appropriate trainer data to handler fields
      for (const save of allOpenSaves) {
        for (const boxNum of range(save.getBoxCount())) {
          for (const boxSlot of range(save.boxSlotCount)) {
            const data = save.getMonAt(boxNum, boxSlot)
            if (!data) continue

            const trackedData = await ohpkmStore.loadIfTracked(data)
            if (!trackedData) continue

            trackedData.tradeToSave(save)

            const converted = save.convertOhpkm(trackedData, defaultConvertStrategy)
            if (R.isErr(converted)) {
              return Promise.resolve(R.Err([SaveError.PkmConversion(converted.error)]))
            }
            $R(save.convertOhpkm(trackedData, defaultConvertStrategy)).map((mon) =>
              save.setMonAt(boxNum, boxSlot, mon)
            )
          }
        }
      }

      const { successes: saveWriters, failures } = partitionResults(
        allOpenSaves.map((save) => save.prepareWriter())
      )

      if (failures.length) {
        await backend.rollbackTransaction()
        setSaving(false)
        return R.Err(failures.map(SaveError.SaveWriter))
      }

      const promises = [
        backend.writeAllSaveFiles(saveWriters),
        backend.deleteHomeMons(
          openSavesState.monsToRelease.filter(
            (monOrIdentifier) => typeof monOrIdentifier === 'string'
          )
        ),
      ]

      if (itemBag.modified) {
        const saveBagResult = await backend.saveItemBag(itemBag.itemCounts)
        if (R.isErr(saveBagResult)) {
          displayError('Error Saving Bag', saveBagResult.error)
          await backend.rollbackTransaction()
          setSaving(false)
          return R.Err([SaveError.SaveItemBagData(saveBagResult.error)])
        }
        await itemBag.refetchStoredBag()
      }

      const results = (await Promise.all(promises)).flat()
      const errors = results.filter(R.isErr).map((r) => r.error)

      if (errors.length) {
        displayError('Error Saving', errors)
        await backend.rollbackTransaction()
        setSaving(false)
        return R.Err(errors.map(SaveError.Backend))
      }

      const syncedStateResult = await backend.saveSyncedState()
      if (R.isErr(syncedStateResult)) {
        displayError('Error Saving', syncedStateResult.error)
        setSaving(false)
        return R.Err([SaveError.Backend(syncedStateResult.error)])
      }

      const commitResult = await backend.commitTransaction()
      if (R.isErr(commitResult)) {
        setSaving(false)
        return R.Err([SaveError.TransactionCommit(commitResult.error)])
      }

      openSavesDispatch({ type: 'clear_updated_box_slots' })
      openSavesDispatch({ type: 'clear_mons_to_release' })

      setChangesSavedDisplayed(true)

      setSaving(false)
      return R.Ok(null)
    },
    [
      saving,
      backend,
      allOpenSaves,
      openSavesState.monsToRelease,
      itemBag,
      displayError,
      ohpkmStore,
      defaultConvertStrategy,
    ]
  )

  const clearOhpkmCache = useEffectEvent(ohpkmStore.clearCache)
  const reloadItemBag = useEffectEvent(itemBag.refetchStoredBag)
  const saveChangesEvent = useEffectEvent(saveChanges)

  const clearOhpkmCache = useEffectEvent(ohpkmStore.clearCache)

  useEffect(() => {
    let ignore = false
    // returns a function to stop listening
    const stopListening = AppBackend.onMenuEvents({
      save: async () =>
        saveChangesEvent(false).then(
          R.peekErr((errors) => displayError('Error saving changes', errors.map(formatSaveError)))
        ),
      reset: async () => {
        if (ignore) return
        openSavesDispatch({ type: 'clear_mons_to_release' })
        await Promise.all([reloadBankStore(), reloadItemBag()])
        clearOhpkmCache()
        openSavesDispatch({ type: 'close_all_saves' })
      },
    })

    // the "stop listening" function should be called when the effect returns,
    // otherwise duplicate listeners will exist
    return () => {
      ignore = true
      stopListening()
    }
  }, [openSavesDispatch, reloadBankStore, displayError])

  if (openSavesState.error) {
    return (
      <Callout.Root>
        <Callout.Icon>
          <ErrorIcon />
        </Callout.Icon>
        <Callout.Text>{openSavesState.error}</Callout.Text>
      </Callout.Root>
    )
  }

  function hideReleaseWarning() {
    setReleaseWarningDisplayed(false)
  }

  async function saveChangesReleaseConfirmed() {
    const result = await saveChanges(true)
    hideReleaseWarning()
    return result
  }

  function dismissSavedMessage() {
    setChangesSavedDisplayed(false)
  }

  return (
    <>
      <SavesContext
        value={{
          openSavesState,
          openSavesDispatch,
          allOpenSaves: Object.values(openSavesState.openSaves)
            .filter((data) => !!data)
            .sort((a, b) => a.index - b.index)
            .map((data) => data.save),
          promptDisambiguation,
        }}
      >
        <div />
        {children}
      </SavesContext>
      <SaveDisambiguationDialog
        open={Boolean(disambiguationSaveTypes)}
        saveTypes={disambiguationSaveTypes}
        onSelect={async (selected) => {
          setDisambiguationSaveTypes(undefined)
          disambiguationResolver.current?.(selected)
          await navigate('/home')
        }}
      />
      <PromptDialog
        title={`Release ${openSavesState.monsToRelease.length} Pokémon`}
        open={releaseWarningDisplayed}
        description={`Are you sure you want to release ${openSavesState.monsToRelease.length} Pokémon? This will permanently delete each Pokémon and its associated tracking data. This action cannot be undone.`}
        actions={[
          { uniqueLabel: 'Cancel', action: hideReleaseWarning, type: 'cancel' },
          {
            uniqueLabel: `Release ${openSavesState.monsToRelease.length} Pokémon`,
            action: saveChangesReleaseConfirmed,
            type: 'destructive',
          },
        ]}
      />
      <PromptDialog
        title={saving ? 'Saving Changes...' : 'Changes Saved'}
        open={changesSavedDisplayed || saving}
        onClose={dismissSavedMessage}
        description={
          saving
            ? 'Saving changes...'
            : 'All changes to boxes, save files, Pokédex, and settings have been saved.'
        }
        actions={[{ uniqueLabel: 'Ok', action: dismissSavedMessage }]}
      />
    </>
  )
}

interface SaveDisambiguationDialogProps {
  open: boolean
  saveTypes?: SAVClass[]
  onSelect?: SaveTypeCallback
}

function SaveDisambiguationDialog({ open, saveTypes, onSelect }: SaveDisambiguationDialogProps) {
  return (
    <Dialog.Container open={open} onOpenChange={(open) => !open && onSelect?.()}>
      <Dialog.Title>Ambiguous Save Type</Dialog.Title>
      <Dialog.Description>Select a save type to proceed:</Dialog.Description>
      <Flex gap="1" mt="1" direction="column">
        {saveTypes?.map((saveType) => (
          <Button
            key={saveType.saveTypeID}
            onClick={() => onSelect?.(saveType)}
            style={{ width: '100%', minHeight: 36, height: 'fit-content' }}
          >
            {saveType.saveTypeName}
          </Button>
        ))}
      </Flex>
      <Dialog.Actions>
        <Dialog.Close>Cancel</Dialog.Close>
      </Dialog.Actions>
    </Dialog.Container>
  )
}
