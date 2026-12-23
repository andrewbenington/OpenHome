import { Option } from '@openhome-core/util/functional'
import Badge from '@openhome-ui/components/badge/Badge'
import { Dialog } from '@openhome-ui/components/dialog/Dialog'
import Fallback from '@openhome-ui/components/Fallback'
import { ArrowUpIcon, RegisteredIcon } from '@openhome-ui/components/Icons'
import LabelledInput from '@openhome-ui/components/input/LabelledInput'
import MessageRibbon from '@openhome-ui/components/MessageRibbon'
import OhoButton from '@openhome-ui/components/OhoButton'
import OhoFlex from '@openhome-ui/components/OhoFlex'
import { Item } from '@pkm-rs/pkg'
import { VisuallyHidden } from '@radix-ui/themes'
import { useRef, useState } from 'react'
import { ItemIcon } from './ItemIcon'
import './ItemTransfer.css'
import { ItemTransferSourceDisplay } from './ItemTransferSourceDisplay'
import { ItemTransferSource } from './types'
import { ItemSourceController, useItemSource } from './useItemSource'

type Source = 'source1' | 'source2'

export interface ItemTransferProps {
  source1: ItemTransferSource
  source2: ItemTransferSource
}

export function ItemTransfer(props: ItemTransferProps) {
  const { source1, source2 } = props
  const parentRef = useRef(null)
  const [selectedSourceId, setSelectedSourceId] = useState<Option<Source>>()

  const source1Controller = useItemSource(source1, source2)
  const source2Controller = useItemSource(source2, source1)

  const selectedSourceController =
    selectedSourceId === 'source1' ? source1Controller : source2Controller
  const unselectedSourceController =
    selectedSourceId === 'source2' ? source1Controller : source2Controller

  const selectedItem = selectedSourceController.selectedItem
  return (
    <div className="save-items-display">
      <OhoFlex.RowEqualSized ref={parentRef} gridColumn="1 / span 2" gap="1" mx="1" mt="1">
        <ItemTransferSourceDisplay
          side="left"
          sourceController={source1Controller}
          destController={source2Controller}
          active={selectedSourceId === 'source1'}
          onSelect={() => {
            setSelectedSourceId('source1')
            document.getElementById(AMOUNT_INPUT_ID)?.focus()
          }}
        />
        <ItemTransferSourceDisplay
          side="right"
          sourceController={source2Controller}
          destController={source1Controller}
          active={selectedSourceId === 'source2'}
          onSelect={() => {
            setSelectedSourceId('source2')
            document.getElementById(AMOUNT_INPUT_ID)?.focus()
          }}
        />
      </OhoFlex.RowEqualSized>
      <div className="item-transfer-card">
        <OhoFlex.ColFullWidth gap="1">
          {selectedItem?.index &&
          (selectedSourceController.database.maxAllowed(selectedItem.index) === 1 ||
            unselectedSourceController.database.maxAllowed(selectedItem.index) === 1) ? (
            <SingletonItemControls
              key={selectedItem?.index}
              sourceController={selectedSourceController}
              destController={unselectedSourceController}
              side={selectedSourceId === 'source1' ? 'right' : 'left'}
            />
          ) : (
            <ItemTransferControls
              key={selectedItem?.index}
              sourceController={selectedSourceController}
              destController={unselectedSourceController}
              side={selectedSourceId === 'source1' ? 'right' : 'left'}
            />
          )}
          <div className="card-sm-radius" style={{ flex: 1 }}>
            <OhoFlex.Row gap="6">
              <LabelledInput.Checkbox
                label="Show Empty Slots"
                checked={selectedSourceController.filter.includeEmpty}
                onCheckedChange={(includeEmpty) =>
                  selectedSourceController.updateFilter({ includeEmpty })
                }
              />
              <LabelledInput.Checkbox
                label="Show Unobtained"
                checked={selectedSourceController.filter.includeUnobtained}
                onCheckedChange={(includeUnobtained) =>
                  selectedSourceController.updateFilter({ includeUnobtained })
                }
              />
              <OhoFlex.Spacer />
              <LabelledInput.Checkbox
                label="Show Unsupported"
                checked={selectedSourceController.filter.includeUnsupported}
                onCheckedChange={(includeUnsupported) =>
                  selectedSourceController.updateFilter({ includeUnsupported })
                }
              />
            </OhoFlex.Row>
          </div>
        </OhoFlex.ColFullWidth>
      </div>
    </div>
  )
}

type ItemTransferControlsProps = {
  sourceController: ItemSourceController
  destController: ItemSourceController
  side: 'left' | 'right'
}

const AMOUNT_INPUT_ID = 'item-transfer-amount-input'

function ItemTransferControls(props: ItemTransferControlsProps) {
  const [transferCount, setTransferCount] = useState<number | ''>(
    props.sourceController?.selectedItem?.count ? 1 : 0
  )

  const sourceItem = props.sourceController?.selectedItem
    ? Item.fromIndex(props.sourceController?.selectedItem.index)
    : undefined

  const button = (
    <OhoButton
      size="2"
      color="red"
      variant="classic"
      style={{ fontWeight: 'bold', height: '2.5rem', width: '12rem' }}
      onClick={() => {
        const sourceCount = props.sourceController?.selectedItem?.count ?? 0
        const destCount = props.destController?.selectedItem?.count ?? 0

        if (transferCount && sourceCount >= transferCount && sourceItem?.index) {
          const newSourceCount = sourceCount - transferCount
          const newDestCount = destCount + transferCount

          const newCountFieldValue = Math.min(transferCount, newSourceCount)

          props.sourceController.source.setItemCount(sourceItem.index, newSourceCount)
          props.destController.source.setItemCount(sourceItem.index, newDestCount)
          setTransferCount(newCountFieldValue)
        }
      }}
      disabled={!transferCount || !props.sourceController.selectedItem?.count}
    >
      {props.side === 'left' && <ArrowUpIcon />}
      Send Items
      {props.side === 'right' && <ArrowUpIcon />}
    </OhoButton>
  )

  const maxAllowed = sourceItem?.index
    ? props.destController.database.maxAllowed(sourceItem.index)
    : undefined

  const max =
    maxAllowed !== undefined && props.sourceController.selectedItem?.count
      ? Math.min(maxAllowed, props.sourceController.selectedItem.count)
      : undefined

  return (
    <OhoFlex.Row width="100%" gap="1" height="2.6rem" mt="var(--padding-radius-xs-sm)">
      {props.side === 'left' && button}
      <div className="card-sm-radius" style={{ flex: 1 }}>
        <OhoFlex.Row
          justify={props.side === 'left' ? 'end' : 'start'}
          align="center"
          gap="3"
          width="100%"
        >
          <ItemIcon item={sourceItem} style={{ width: '1.15rem', height: '1.15rem' }} />
          {sourceItem?.name ? (
            <p>{sourceItem.name}</p>
          ) : (
            <p className="select-item-message">Select Item</p>
          )}
          <p>×</p>
          <LabelledInput.Int
            id={AMOUNT_INPUT_ID}
            key={sourceItem?.index}
            value={transferCount || 0}
            min={0}
            max={max}
            onChange={(v) => setTransferCount(v ?? 0)}
            style={{ width: '3.25rem' }}
            disabled={!sourceItem || !props.sourceController.selectedItem?.count}
            autoFocus
          />
          <code>/</code>
          <OhoButton
            className="item-transfer-max-button"
            variant="ghost"
            size="1"
            style={{
              marginLeft: props.side === 'right' ? '0.25rem' : undefined,
              marginRight: props.side === 'left' ? '0.25rem' : undefined,
            }}
            onClick={() =>
              props.sourceController?.selectedItem?.count &&
              setTransferCount(props.sourceController?.selectedItem?.count)
            }
          >
            {props.sourceController?.selectedItem?.count ?? '--'}
          </OhoButton>
        </OhoFlex.Row>
      </div>
      {props.side === 'right' && button}
    </OhoFlex.Row>
  )
}

function SingletonItemControls(props: ItemTransferControlsProps) {
  const itemDataForSource = props.sourceController.selectedItem
  const itemDataForDest = itemDataForSource
    ? props.destController.getItemData(itemDataForSource.index)
    : undefined

  const registeredForSource = Boolean(itemDataForSource?.count)
  const sourceItem = itemDataForSource ? Item.fromIndex(itemDataForSource.index) : undefined
  const registeredForDest = Boolean(itemDataForDest?.count)

  const registeredIcon = registeredForDest ? <RegisteredIcon /> : null

  return (
    <OhoFlex.Row
      gap="1"
      direction={props.side === 'left' ? 'row' : 'row-reverse'}
      height="2.6rem"
      mt="var(--padding-radius-xs-sm)"
    >
      {props.destController.source.sourceType === 'OpenHome' &&
      sourceItem &&
      props.destController.database.maxAllowed(sourceItem.index) === 1 ? (
        <OhoFlex.RowCentered width="50%" mt="0">
          <OhoButton
            size="2"
            color="red"
            variant="classic"
            style={{ fontWeight: 'bold', width: 'fit-content' }}
            onClick={() => {
              if (registeredForSource && sourceItem && !registeredForDest) {
                props.destController.source.addItems(sourceItem?.index, 1)
              }
            }}
            disabled={!registeredForSource || registeredForDest}
          >
            {props.side === 'right' ? null : registeredForDest ? registeredIcon : <ArrowUpIcon />}
            {registeredForDest ? 'Registered' : 'Register'}
            {sourceItem && !registeredForDest && (
              <Badge.Item item={sourceItem} showLabel backgroundColor="var(--gray-11)" />
            )}
            {props.side === 'left' ? null : registeredForDest ? registeredIcon : <ArrowUpIcon />}
          </OhoButton>
        </OhoFlex.RowCentered>
      ) : (
        <MessageRibbon
          style={{ padding: '0.5rem', marginLeft: 'auto', marginRight: 'auto' }}
          type="warning"
        >
          You can only hold one {sourceItem?.name} in this game, so you can't move it.
        </MessageRibbon>
      )}
    </OhoFlex.Row>
  )
}
export interface SaveItemsModalProps {
  source1: ItemTransferSource
  source2: ItemTransferSource
  isOpen: boolean
  onClose?: () => void
}

export function SaveItemsModal(props: SaveItemsModalProps) {
  return (
    <Dialog.Root open={props.isOpen} onOpenChange={(open) => !open && props.onClose?.()}>
      <Dialog.Portal>
        <Dialog.Backdrop />
        <Dialog.Popup className="items-modal">
          <VisuallyHidden>
            <Dialog.Title>Pokémon Details</Dialog.Title>
            <Dialog.Description>Detailed information about the selected Pokémon</Dialog.Description>
          </VisuallyHidden>
          <Fallback>
            <ItemTransfer source1={props.source1} source2={props.source2} />
          </Fallback>
        </Dialog.Popup>
      </Dialog.Portal>
    </Dialog.Root>
  )
}
