import Database from 'better-sqlite3'
import * as fs from 'fs'
import {
  itemEmeraldExpnGetAll,
  itemGen1GetAll,
  type ItemGen1GetAllRow,
  itemGen2GetAll,
  type ItemGen2GetAllRow,
  itemGen3GetAll,
  type ItemGen3GetAllRow,
  itemGetAll,
  itemRadicalRedGetAll,
  itemUnboundGetAll,
  itemPolishedCrystalGetAll
} from './queries.ts'


function optionalToRust<T, S>(value: T | null | undefined, tranformer?: (v: T) => S): string {
  if (value !== undefined && value !== null) {
    return `Some(${tranformer ? tranformer(value) : value})`
  } else {
    return 'None'
  }
}

function convertItem(index: number, name: string): string {
  return `ItemMetadata {
    id: ${index},
    name: "${name}",
}`
}

async function generateModern() {
  const allItems = await itemGetAll(new Database('generate/pkm.db'))

  let output = `// THIS FILE WAS GENERATED VIA generate/gen_items.ts
// DO NOT EDIT!
// To update this file, make the appropriate changes in generate/pkm.db (sqlite) and rerun 'pnpm generate'

use crate::items::ItemMetadata;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

pub const ITEM_MAX: usize = ALL_ITEMS.len() - 1;

#[allow(clippy::missing_const_for_fn)]
#[wasm_bindgen(js_name = "getAllItems")]
#[cfg(feature = "wasm")]
pub fn get_all_items() -> Vec<ItemMetadata> {
    ALL_ITEMS.to_vec()
}

`

  output +=
    `pub static ALL_ITEMS: &[ItemMetadata] = &[\n` +
    allItems.map(({ id, name }) => convertItem(id, name)).join(',\n') +
    '];'

  const filename = 'pkm_rs_resources/src/items/items_modern.rs'
  fs.writeFileSync(filename, output)
  console.info(`Rust code written to ${filename}`)
}

function convertItemPastGen(
  row: ItemGen1GetAllRow | ItemGen2GetAllRow | ItemGen3GetAllRow
): string {
  return `&ItemMetadataPastGen {
    id: ${row.id},
    modern_id: ${optionalToRust(row.modernId)},
    name: "${row.name}",
}`
}

async function generateGen1() {
  const allItems = await itemGen1GetAll(new Database('generate/pkm.db'))

  let output = `// THIS FILE WAS GENERATED VIA generate/gen_items.ts
// DO NOT EDIT!
// To update this file, make the appropriate changes in generate/pkm.db (sqlite) and rerun 'pnpm generate'

use crate::items::{ItemGen1, ItemMetadataPastGen};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

pub const ITEM_MAX_GEN1: usize = ${allItems.length};

#[allow(clippy::missing_const_for_fn)]
#[wasm_bindgen(js_name = "getAllItemsGen1")]
#[cfg(feature = "wasm")]
pub fn get_all_items_gen1() -> Vec<ItemMetadataPastGen> {
    ALL_ITEMS_GEN1.into_iter().copied().collect()
}

impl ItemGen1 {
    pub fn from_modern_index(modern_index: u16) -> Option<Self> {
        match modern_index {`

  const alreadyProcessed: Set<number> = new Set()
  for (const item of allItems.toSorted((a, b) => (a.modernId ?? 0) - (b.modernId ?? 0))) {
    if (item.modernId && !alreadyProcessed.has(item.modernId)) {
      output += `
            ${item.modernId} => Self::new(${item.id}),`
      alreadyProcessed.add(item.modernId)
    }
  }
  output += ` _ => None,
         }
    }
}

`

  output +=
    `pub static ALL_ITEMS_GEN1: [&ItemMetadataPastGen; ITEM_MAX_GEN1] = [\n` +
    allItems.map(convertItemPastGen).join(',\n') +
    '];'

  const filename = 'pkm_rs_resources/src/items/items_gen1.rs'
  fs.writeFileSync(filename, output)
  console.info(`Rust code written to ${filename}`)
}

async function generateGen2() {
  const allItems = await itemGen2GetAll(new Database('generate/pkm.db'))

  let output = `// THIS FILE WAS GENERATED VIA generate/gen_items.ts
// DO NOT EDIT!
// To update this file, make the appropriate changes in generate/pkm.db (sqlite) and rerun 'pnpm generate'

use crate::items::{ItemGen2, ItemMetadataPastGen};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

pub const ITEM_MAX_GEN2: usize = ${allItems.length};

#[allow(clippy::missing_const_for_fn)]
#[wasm_bindgen(js_name = "getAllItemsGen2")]
#[cfg(feature = "wasm")]
pub fn get_all_items_gen2() -> Vec<ItemMetadataPastGen> {
    ALL_ITEMS_GEN2.into_iter().copied().collect()
}

impl ItemGen2 {
    pub fn from_modern_index(modern_index: u16) -> Option<Self> {
        match modern_index {`

  const alreadyProcessed: Set<number> = new Set()
  for (const item of allItems.toSorted((a, b) => (a.modernId ?? 0) - (b.modernId ?? 0))) {
    if (item.modernId && !alreadyProcessed.has(item.modernId)) {
      output += `
            ${item.modernId} => Self::new(${item.id}),`
      alreadyProcessed.add(item.modernId)
    }
  }
  output += ` _ => None,
         }
    }
}

`

  output +=
    `pub static ALL_ITEMS_GEN2: [&ItemMetadataPastGen; ITEM_MAX_GEN2] = [\n` +
    allItems.map(convertItemPastGen).join(',\n') +
    '];'

  const filename = 'pkm_rs_resources/src/items/items_gen2.rs'
  fs.writeFileSync(filename, output)
  console.info(`Rust code written to ${filename}`)
}

async function generateGen3() {
  const allItems = await itemGen3GetAll(new Database('generate/pkm.db'))

  let output = `// THIS FILE WAS GENERATED VIA generate/gen_items.ts
// DO NOT EDIT!
// To update this file, make the appropriate changes in generate/pkm.db (sqlite) and rerun 'pnpm generate'

use crate::items::{ItemGen3, ItemMetadataPastGen};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[cfg(feature = "randomize")]
use pkm_rs_types::randomize::Randomize;
#[cfg(feature = "randomize")]
use rand::RngExt;

pub const ITEM_MAX_GEN3: usize = ${allItems.length};

#[allow(clippy::missing_const_for_fn)]
#[wasm_bindgen(js_name = "getAllItemsGen3")]
#[cfg(feature = "wasm")]
pub fn get_all_items_gen3() -> Vec<ItemMetadataPastGen> {
    ALL_ITEMS_GEN3.into_iter().copied().collect()
}

impl ItemGen3 {
    pub fn from_modern_index(modern_index: u16) -> Option<Self> {
        match modern_index {`

  const alreadyProcessed: Set<number> = new Set()
  for (const item of allItems.toSorted((a, b) => (a.modernId ?? 0) - (b.modernId ?? 0))) {
    if (item.modernId && !alreadyProcessed.has(item.modernId)) {
      output += `
            ${item.modernId} => Self::new(${item.id}),`
      alreadyProcessed.add(item.modernId)
    }
  }
  output += ` _ => None,
         }
    }
}

#[cfg(feature = "randomize")]
impl Randomize for ItemGen3 {
    fn randomized<R: rand::Rng>(rng: &mut R) -> Self {
        Self::new(rng.random_range(1..=ITEM_MAX_GEN3) as u16)
            .expect("all indices 1..ITEM_MAX_GEN3 are valid item indices")
    }
}

`

  output +=
    `pub static ALL_ITEMS_GEN3: [&ItemMetadataPastGen; ITEM_MAX_GEN3] = [\n` +
    allItems.map(convertItemPastGen).join(',\n') +
    '];'

  const filename = 'pkm_rs_resources/src/items/items_gen3.rs'
  fs.writeFileSync(filename, output)
  console.info(`Rust code written to ${filename}`)
}

async function generateRadicalRed() {
  const allItems = await itemRadicalRedGetAll(new Database('generate/pkm.db'))

  let output = `// THIS FILE WAS GENERATED VIA generate/gen_items.ts
// DO NOT EDIT!
// To update this file, make the appropriate changes in generate/pkm.db (sqlite) and rerun 'pnpm generate'

use crate::items::ItemMetadataPastGen;
use crate::items::types_extra::ItemRadicalRed;

pub const ITEM_MAX_RADICAL_RED: usize = ${allItems.length};

impl ItemRadicalRed {
    pub fn from_modern_index(modern_index: u16) -> Option<Self> {
        match modern_index {`

  const alreadyProcessed: Set<number> = new Set()
  for (const item of allItems.toSorted((a, b) => (a.modernId ?? 0) - (b.modernId ?? 0))) {
    if (item.modernId && !alreadyProcessed.has(item.modernId)) {
      output += `
            ${item.modernId} => Self::new(${item.id}),`
      alreadyProcessed.add(item.modernId)
    }
  }
  output += ` _ => None,
         }
    }
}

`

  output +=
    `pub static ALL_ITEMS_RADICAL_RED: [&ItemMetadataPastGen; ITEM_MAX_RADICAL_RED] = [\n` +
    allItems.map(convertItemPastGen).join(',\n') +
    '];'

  const filename = 'pkm_rs_resources/src/items/items_radical_red.rs'
  fs.writeFileSync(filename, output)
  console.info(`Rust code written to ${filename}`)
}

async function generateUnbound() {
  const allItems = await itemUnboundGetAll(new Database('generate/pkm.db'))

  let output = `// THIS FILE WAS GENERATED VIA generate/gen_items.ts
// DO NOT EDIT!
// To update this file, make the appropriate changes in generate/pkm.db (sqlite) and rerun 'pnpm generate'

use crate::items::ItemMetadataPastGen;
use crate::items::types_extra::ItemUnbound;

pub const ITEM_MAX_UNBOUND: usize = ${allItems.length};

impl ItemUnbound {
    pub fn from_modern_index(modern_index: u16) -> Option<Self> {
        match modern_index {`

  const alreadyProcessed: Set<number> = new Set()
  for (const item of allItems.toSorted((a, b) => (a.modernId ?? 0) - (b.modernId ?? 0))) {
    if (item.modernId && !alreadyProcessed.has(item.modernId)) {
      output += `
            ${item.modernId} => Self::new(${item.id}),`
      alreadyProcessed.add(item.modernId)
    }
  }
  output += ` _ => None,
         }
    }
}

`

  output +=
    `pub static ALL_ITEMS_UNBOUND: [&ItemMetadataPastGen; ITEM_MAX_UNBOUND] = [\n` +
    allItems.map(convertItemPastGen).join(',\n') +
    '];'

  const filename = 'pkm_rs_resources/src/items/items_unbound.rs'
  fs.writeFileSync(filename, output)
  console.info(`Rust code written to ${filename}`)
}

// oxlint-disable-next-line no-unused-vars
async function generateEmeraldExpn() {
  const allItems = await itemEmeraldExpnGetAll(new Database('generate/pkm.db'))

  let output = `// THIS FILE WAS GENERATED VIA generate/gen_items.ts
// DO NOT EDIT!
// To update this file, make the appropriate changes in generate/pkm.db (sqlite) and rerun 'pnpm generate'

use crate::items::ItemMetadataPastGen;
use crate::items::types_extra::ItemEmeraldExpn;

pub const ITEM_MAX_EMERALD_EXPN: usize = ${allItems.length};

impl ItemEmeraldExpn {
    pub fn from_modern_index(modern_index: u16) -> Option<Self> {
        match modern_index {`

  const alreadyProcessed: Set<number> = new Set()
  for (const item of allItems.toSorted((a, b) => (a.modernId ?? 0) - (b.modernId ?? 0))) {
    if (item.modernId && !alreadyProcessed.has(item.modernId)) {
      output += `
            ${item.modernId} => Self::new(${item.id}),`
      alreadyProcessed.add(item.modernId)
    }
  }
  output += ` _ => None,
         }
    }
}

`

  output +=
    `pub static ALL_ITEMS_EMERALD_EXPN: [&ItemMetadataPastGen; ITEM_MAX_EMERALD_EXPN] = [\n` +
    allItems.map(convertItemPastGen).join(',\n') +
    '];'

  const filename = 'pkm_rs_resources/src/items/items_emerald_expn_2.rs'
  fs.writeFileSync(filename, output)
  console.info(`Rust code written to ${filename}`)
}

async function generatePolishedCrystal() {
  const allItems = await itemPolishedCrystalGetAll(new Database('generate/pkm.db'))

  let output = `// THIS FILE WAS GENERATED VIA generate/gen_items.ts
// DO NOT EDIT!
// To update this file, make the appropriate changes in generate/pkm.db (sqlite) and rerun 'pnpm generate'

use crate::items::ItemMetadataPastGen;
use crate::items::types_extra::ItemPolishedCrystal;

pub const ITEM_MAX_POLISHED_CRYSTAL: usize = ${allItems.length};

impl ItemPolishedCrystal {
    pub fn from_modern_index(modern_index: u16) -> Option<Self> {
        match modern_index {`

  const alreadyProcessed: Set<number> = new Set()
  for (const item of allItems.toSorted((a, b) => (a.modernId ?? 0) - (b.modernId ?? 0))) {
    if (item.modernId && !alreadyProcessed.has(item.modernId)) {
      output += `
            ${item.modernId} => Self::new(${item.id}),`
      alreadyProcessed.add(item.modernId)
    }
  }
  output += ` _ => None,
         }
    }
}

`

  output +=
    `pub static ALL_ITEMS_POLISHED_CRYSTAL: [&ItemMetadataPastGen; ITEM_MAX_POLISHED_CRYSTAL] = [\n` +
    allItems.map(convertItemPastGen).join(',\n') +
    '];'

  const filename = 'pkm_rs_resources/src/items/items_polished_crystal.rs'
  fs.writeFileSync(filename, output)
  console.info(`Rust code written to ${filename}`)
}

await Promise.all([
  generateModern(),
  generateGen1(),
  generateGen2(),
  generateGen3(),
  generateRadicalRed(),
  generateUnbound(),
  generatePolishedCrystal()
  // generateEmeraldExpn(),
])
