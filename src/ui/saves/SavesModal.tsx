import { SaveFileParameters } from '@openhome-core/save/types'
import { R } from '@openhome-core/util/functional'
import { Dialog } from '@openhome-ui/components/dialog/Dialog'
import OhoButton from '@openhome-ui/components/OhoButton'
import SideTabs from '@openhome-ui/components/side-tabs/SideTabs'
import { CardsIcon, GridIcon } from '@openhome-ui/icons/Icons'
import { AppInfoAction, AppInfoContext } from '@openhome-ui/state/appInfo'
import { saveErrorMessage, saveErrorTitle, useSaves } from '@openhome-ui/state/saves'
import { Button, Flex, Slider } from '@radix-ui/themes'
import { useCallback, useContext, useState } from 'react'
import 'react-data-grid/lib/styles.css'
import useDebounce from '../hooks/debounce'
import { useDisplayError } from '../hooks/displayError'
import RecentSaves from './RecentSaves'
import SaveFolders from './SaveFolders'
import SuggestedSaves from './SuggestedSaves'
import { SaveViewMode } from './util'

export interface SavesModalProps {
  open?: boolean
  onClose: () => void
}

const SavesModal = (props: SavesModalProps) => {
  const { open, onClose } = props
  const [{ settings }, dispatchAppInfoState] = useContext(AppInfoContext)
  const { buildAndOpenSave } = useSaves()
  const displayError = useDisplayError()

  // these are kept as a local state to reduce lag
  const [cardSize, setCardSize] = useState(settings.saveCardSize)
  const [viewMode, setViewMode] = useState<SaveViewMode>(settings.saveViewMode)
  const debouncedUpdateCardSize = useDebounce(
    (size: number, dispatch: React.Dispatch<AppInfoAction>) => {
      dispatch({ type: 'set_icon_size', payload: size })
    },
    500
  )

  const openSaveAndCloseModal = useCallback(
    async (params?: SaveFileParameters) =>
      buildAndOpenSave(params).then(
        R.match(
          (save) => {
            if (save) onClose?.()
          },
          (err) => displayError(saveErrorTitle(err.type), saveErrorMessage(err))
        )
      ),
    [buildAndOpenSave, displayError, onClose]
  )

  return (
    <Dialog.Container
      open={open}
      onOpenChange={(open) => !open && onClose?.()}
      style={{
        width: '95vw',
        minWidth: 800,
        height: 'calc(90vh - 32px)',
        overflow: 'hidden',
        padding: 0,
      }}
    >
      <SideTabs.Root defaultValue="recents">
        <SideTabs.TabList>
          <OhoButton
            onClickAsync={() => openSaveAndCloseModal()}
            size="1"
            style={{ width: '100%' }}
            variant="solid"
            color="red"
          >
            Open File
          </OhoButton>
          <SideTabs.Tab value="recents">Recents</SideTabs.Tab>
          <SideTabs.Tab value="suggested">Suggested</SideTabs.Tab>
          <SideTabs.Tab value="folders">Save Folders</SideTabs.Tab>
          <div style={{ flex: 1 }} />
          {viewMode === 'card' && (
            <label style={{ margin: 4, color: 'white' }}>
              Icon Size
              <Slider
                value={[cardSize]}
                step={20}
                onValueChange={(newSize) => {
                  setCardSize(newSize[0])
                  debouncedUpdateCardSize(newSize[0], dispatchAppInfoState)
                }}
                min={100}
                max={350}
                style={{ padding: '4px 0px 8px' }}
              />
            </label>
          )}
          <Flex direction="row" justify="center" width="100%">
            <Button
              value="card"
              onClick={() => {
                if (viewMode === 'card') return
                setViewMode('card')
                dispatchAppInfoState({
                  type: 'set_save_view',
                  payload: 'card',
                })
              }}
              variant={viewMode === 'card' ? 'solid' : 'soft'}
              style={{
                borderTopRightRadius: 0,
                borderBottomRightRadius: 0,
              }}
            >
              <CardsIcon />
            </Button>
            <Button
              value="grid"
              onClick={() => {
                if (viewMode === 'grid') return
                setViewMode('grid')
                dispatchAppInfoState({
                  type: 'set_save_view',
                  payload: 'grid',
                })
              }}
              variant={viewMode === 'grid' ? 'solid' : 'soft'}
              style={{
                borderTopLeftRadius: 0,
                borderBottomLeftRadius: 0,
              }}
            >
              <GridIcon />
            </Button>
          </Flex>
        </SideTabs.TabList>
        <SideTabs.Panel value="recents">
          <RecentSaves onOpen={openSaveAndCloseModal} view={viewMode} cardSize={cardSize} />
        </SideTabs.Panel>
        <SideTabs.Panel value="suggested">
          <SuggestedSaves onOpen={openSaveAndCloseModal} view={viewMode} cardSize={cardSize} />
        </SideTabs.Panel>
        <SideTabs.Panel value="folders">
          <SaveFolders />
        </SideTabs.Panel>
      </SideTabs.Root>
    </Dialog.Container>
  )
}

export default SavesModal
