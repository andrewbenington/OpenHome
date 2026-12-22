import { SAV } from '@openhome-core/save/interfaces'
import { Option } from '@openhome-core/util/functional'
import { useItemBag } from '@openhome-ui/state/items'
import { OpenhomeItemStorage } from '@pkm-rs/pkg'
import { useMemo } from 'react'
import { ItemTransferSource, OpenHomeItemTransfer } from './types'

export function useOpenHomeItemTransfer(): ItemTransferSource {
  const { itemCounts, addItem, removeItem, setItemCount } = useItemBag()
  const itemData = useMemo(() => {
    const counts = new Map(
      Object.entries(itemCounts).map(([indexStr, count]) => [parseInt(indexStr), count] as const)
    )
    const maxIndex = Math.max(0, ...counts.keys())

    return Array.from({ length: maxIndex }, (_, i) => i + 1) // 1..maxIndex, skips 0
      .map((index) => {
        const count = counts.get(index) ?? 0
        return {
          index,
          count,
          pouch: OpenhomeItemStorage.categoryIndexForItem(index) ?? 0,
          isObtained: count > 0,
          isFavorite: false,
        }
      })
  }, [itemCounts])

  return {
    getItemData: () => itemData,
    database: OpenHomeItemTransfer,
    sourceType: 'OpenHome',
    addItems: addItem,
    removeItems: removeItem,
    setItemCount,
  }
}
// type ItemTransferSave = SAV & Required<Pick<SAV, 'getItemInventory' | 'updateItemData'>>

export function useSaveItemTransfer(save: SAV): Option<ItemTransferSource> {
  if (save.getItemInventory === undefined || !save.updateItemData || !save.getItemDatabase) return

  const getItemInventory = () => save.getItemInventory?.() || []
  const updateItemData = save.updateItemData

  function addItems(index: number, added: number) {
    const existing = getItemInventory().find((item) => item.index === index)

    if (existing) {
      updateItemData({ ...existing, count: existing.count + added })
    } else {
      updateItemData({
        index,
        count: added,
        isNew: true,
        isObtained: true,
        isFavorite: false,
      })
    }
  }

  function removeItems(index: number, removed: number) {
    const existing = getItemInventory().find((item) => item.index === index)
    if (existing) {
      let newCount = existing.count - removed
      updateItemData({ ...existing, count: newCount > 0 ? newCount : 0 })
    }
  }

  function setItemCount(index: number, newCount: number) {
    const existing = getItemInventory().find((item) => item.index === index)
    if (existing) {
      updateItemData({ ...existing, count: newCount > 0 ? newCount : 0 })
    } else if (newCount > 0) {
      updateItemData({
        index,
        count: newCount,
        isNew: true,
        isObtained: true,
        isFavorite: false,
      })
    }
  }

  return {
    getItemData: getItemInventory,
    database: save.getItemDatabase(),
    sourceType: save.origin,
    addItems,
    removeItems,
    setItemCount,
  }
}
