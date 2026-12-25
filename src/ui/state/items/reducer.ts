import { Reducer } from 'react'

/*
 *  STATE
 */
export type ItemBagState = {
  itemCounts: Record<number, number>
  modified: boolean
  error?: string
}

// add_item and remove_item should be deprecated in favor of set_item_count, which conforms to React's preference of stateless modifiers.
// e.g. set_item_count will have the same effect no matter how many times it is called, whereas duplicate add_item and remove_item will case duplicate
// adds/deletes if called multiple times
export type ItemBagAction =
  | { type: 'load_item_bag'; payload: Record<number, number> }
  | { type: 'add_item'; payload: { index: number; qty: number } } // DEPRECATED; transition to set_item_count whenever possible
  | { type: 'remove_item'; payload: { index: number; qty: number } } // DEPRECATED; transition to set_item_count whenever possible
  | { type: 'set_item_count'; payload: { index: number; qty: number } }
  | { type: 'clear_modified' }
  | { type: 'set_error'; payload?: string }

export const itemBagReducer: Reducer<ItemBagState, ItemBagAction> = (state, action) => {
  switch (action.type) {
    case 'load_item_bag':
      return {
        ...state,
        itemCounts: action.payload,
        loaded: true,
        modified: false,
        error: undefined,
      }
    case 'add_item': {
      // DEPRECATED; transition to set_item_count whenever possible
      const qty = (state.itemCounts[action.payload.index] ?? 0) + action.payload.qty
      return {
        ...state,
        itemCounts: { ...state.itemCounts, [action.payload.index]: qty },
        modified: true,
      }
    }
    case 'remove_item': {
      // DEPRECATED; transition to set_item_count whenever possible
      const { index, qty } = action.payload
      const next = { ...state.itemCounts }
      const newQty = (next[index] ?? 0) - qty
      if (newQty <= 0) delete next[index]
      else next[index] = newQty
      return { ...state, itemCounts: next, modified: true }
    }
    case 'set_item_count': {
      const { index, qty } = action.payload
      const next = { ...state.itemCounts }
      const newQty = qty
      if (newQty <= 0) delete next[index]
      else next[index] = newQty
      return { ...state, itemCounts: next, modified: true }
    }
    case 'clear_modified':
      return { ...state, modified: false }
    case 'set_error':
      return { ...state, error: action.payload }
    default:
      return state
  }
}
