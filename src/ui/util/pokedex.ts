import { PKMInterface } from '@openhome-core/pkm/interfaces'
import { SAV } from '@openhome-core/save/interfaces'
import { toSpectaGenderNullable } from '@openhome-core/tauri/convert'
import * as SpectaGenerated from '@openhome-core/tauri/spectaCommands'
import { OriginGameStr } from '@openhome-core/tauri/spectaCommands'
import { Option } from '@openhome-core/util/functional'
import { OriginGame, OriginGames } from '@pkm-rs/pkg'

export type PokedexEntry = SpectaGenerated.PokedexEntry
export type PokedexLevel = SpectaGenerated.PokedexLevel
export type Pokedex = SpectaGenerated.Pokedex
export type PokedexUpdatableMon = SpectaGenerated.PokedexUpdatableMonWasm
export type PokedexUpdateFields = SpectaGenerated.PokedexUpdateFieldsWasm

function isOriginGameStr(v: string): v is OriginGameStr {
  return OriginGames.isOriginGameString(v)
}

export function parseOriginGame(v: string): Option<OriginGame> {
  return isOriginGameStr(v) ? OriginGame[v] : undefined
}

export function originToStr(v: OriginGame): OriginGameStr {
  return OriginGame[v] as OriginGameStr
}

export function getDexUpdatableMons(saveFile: SAV) {
  const pokedexUpdates: PokedexUpdatableMon[] = []

  for (const mon of saveFile.getAllMons()) {
    pokedexUpdates.push(toPokedexUpdatable(mon))

    mon.free?.()
  }

  return pokedexUpdates
}

// function pokedexCaughtEntryFromMon(
//   mon: PKMInterface,
//   game: Option<OriginGame | SpectaGenerated.PluginIdentifier>
// ): SpectaGenerated.FormEntry {
//   const gameString = typeof game === 'number' ? OriginGame[game] : undefined
//   const originGame = gameString && isOriginGameStr(gameString) ? gameString : undefined

//   const usePluginGame = game && isPluginGame(game)

//   return {
//     level: mon.isShiny() ? 'ShinyCaught' : 'Caught',
//     games: originGame && !usePluginGame ? [originGame] : [],
//     extra: usePluginGame ? [game] : [],
//     flags: pokedexFlagsFromMon(mon),
//     shiny_leaves: mon.shinyLeaves?.toByte() ?? 0,
//   }
// }

// function pokedexFlagsFromMon(mon: PKMInterface): SpectaGenerated.PokedexFlag[] {
//   const flags: SpectaGenerated.PokedexFlag[] = []
//   if (mon.gender === Gender.Male) {
//     flags.push('Male')
//   } else if (mon.gender === Gender.Female) {
//     flags.push('Female')
//   }

//   if (mon.isNsPokemon) {
//     flags.push('NsPokemon')
//   }
//   if (mon.canGigantamax) {
//     flags.push('Gigantamax')
//   }
//   if (mon.isAlpha) {
//     flags.push('Alpha')
//   }
//   if (mon.metadata?.formName.toLowerCase().includes('totem')) {
//     flags.push('Totem')
//   }
//   if (mon.ribbons?.includes('Titan Mark')) {
//     flags.push('Titan')
//   }

//   return flags
// }

export function toPokedexUpdatable(
  mon: PKMInterface,
  game?: OriginGame | SpectaGenerated.PluginIdentifier
): PokedexUpdatableMon {
  return {
    nationalDex: mon.nationalDex,
    formIndex: mon.formIndex,
    fields: toDexUpdateFields(mon, game),
  }
}

export function toDexUpdateFields(
  mon: PKMInterface,
  game?: OriginGame | SpectaGenerated.PluginIdentifier
): PokedexUpdateFields {
  return {
    gender: toSpectaGenderNullable(mon.gender),
    heldItemIndex: mon.heldItemIndex,
    level: mon.level ?? 1,
    moves: mon.moves.filter((move) => move !== 0),
    origin:
      game === undefined
        ? null
        : typeof game === 'string'
          ? { Extra: game }
          : { Official: originToStr(game) },
    isShiny: mon.isShiny(),
    isAlpha: mon.isAlpha ?? false,
    isNsPokemon: mon.isNsPokemon ?? false,
    isTitan: mon.ribbons?.includes('Titan Mark') ?? false,
    canGigantamax: mon.canGigantamax ?? false,
    shinyLeaves: mon.shinyLeaves?.toByte() ?? null,
  }
}

// const DRAGON_ASCENT = 620

// export function updatesFromMon(
//   mon: PKMInterface,
//   game?: OriginGame | SpectaGenerated.PluginIdentifier
// ): PokedexUpdate[] {
//   const pokedexUpdates: PokedexUpdate[] = []
//   pokedexUpdates.push({
//     nationalDex: mon.nationalDex,
//     formIndex: mon.formIndex,
//     data: pokedexCaughtEntryFromMon(mon, game),
//   })

//   if (isMegaStone(mon.heldItemIndex)) {
//     const megasForStone = megaFormsForStone(mon.heldItemIndex)
//     if (megasForStone.length) {
//       const usePluginGame = game && isPluginGame(game)
//       const gameString = typeof game === 'number' ? OriginGame[game] : undefined
//       const originGame = gameString && isOriginGameStr(gameString) ? gameString : undefined

//       for (const mega of megasForStone) {
//         pokedexUpdates.push({
//           nationalDex: mega.nationalDex,
//           formIndex: mega.formIndex,
//           data: {
//             level: 'Caught',
//             games: originGame && !usePluginGame ? [originGame] : [],
//             extra: usePluginGame ? [game] : [],
//             flags: [],
//             shiny_leaves: 0,
//           },
//         })
//       }
//     }
//   }

//   if (isBattleFormItem(mon.nationalDex, mon.heldItemIndex)) {
//     pokedexUpdates.push({
//       nationalDex: mon.nationalDex,
//       formIndex: displayIndexAdder(mon.heldItemIndex)(mon.formIndex),
//       data: pokedexCaughtEntryFromMon(mon, game),
//     })
//   }

//   // Totem forms have separate indexes, so the totem flag needs to be set for the form the
//   // totem is based on.
//   if (isAcquirableTotemForm(mon.nationalDex, mon.formIndex)) {
//     const totemBaseForm = acquirableTotemBaseForm(mon.nationalDex)
//     if (totemBaseForm) {
//       pokedexUpdates.push({
//         nationalDex: mon.nationalDex,
//         formIndex: totemBaseForm.formIndex,
//         data: pokedexCaughtEntryFromMon(mon, game),
//       })
//     }
//   }

//   // Rayquaza has no mega stone, so use the Dragon Ascent move instead
//   if (
//     mon.nationalDex === NationalDex.Rayquaza &&
//     mon.moves.some((moveId) => moveId === DRAGON_ASCENT)
//   ) {
//     pokedexUpdates.push({
//       nationalDex: NationalDex.Rayquaza,
//       formIndex: 1,
//       data: pokedexCaughtEntryFromMon(mon, game),
//     })
//   }

//   return pokedexUpdates
// }
