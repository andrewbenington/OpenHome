import { MonFormat } from '@openhome-core/pkm/interfaces'
import {
  formatMatchesOrigin,
  Language,
  Lookup,
  NationalDex,
  OriginGame,
  OriginGames,
  PkmFormat,
} from '@pkm-rs/pkg'

const GEN3_TRADE_STRING = 'in a trade' // todo: i18n
const DISTANT_LAND_STRING = 'in a distant land' // todo: i18n
const FARAWAY_PLACE_STRING = 'in a faraway place' // todo: i18n

export function getLocationStringOrOrigin(
  game: OriginGame,
  index: number,
  format: PkmFormat | 'OHPKM',
  nationalDex: NationalDex,
  trainerID: number,
  trainerName: string,
  language: Language,
  egg = false
) {
  let regionString = `in the ${OriginGames.gameSettingName(game)} region` // todo: i18n

  if (game === OriginGame.Go) {
    return 'in Pokémon GO' // todo: i18n
  } else if (format === 'OHPKM' || formatMatchesOrigin(format, game)) {
    return getLocationString(game, index, nationalDex, trainerID, trainerName, language, egg)
  } else if (format === 'PK2PolishedCrystal' && formatMatchesOrigin(format, game)) {
    return getLocationString(game, index, nationalDex, trainerID, trainerName, language, egg)
  }
  else if (format === 'PK2' && !OriginGames.isGameboy(game)) {
    return GEN3_TRADE_STRING
  } else if (format === 'PK3' && !OriginGames.isGba(game)) {
    return GEN3_TRADE_STRING
  } else if (['COLOPKM', 'XDPKM'].includes(format) && game !== OriginGame.ColosseumXd) {
    return DISTANT_LAND_STRING
  } else if (
    format === 'PK4' &&
    !(
      (game >= OriginGame.HeartGold && game <= OriginGame.Platinum) ||
      game === OriginGame.BattleRevolution
    )
  ) {
    if (game === OriginGame.ColosseumXd) return DISTANT_LAND_STRING
    return game <= OriginGame.LeafGreen ? regionString : FARAWAY_PLACE_STRING
  } else if (format === 'PK5' && !(game >= OriginGame.White && game <= OriginGame.Black2)) {
    if (game === OriginGame.ColosseumXd) return DISTANT_LAND_STRING
    return game <= OriginGame.Platinum ? regionString : FARAWAY_PLACE_STRING
  } else if (format === 'PK6' && !(game >= OriginGame.X && game <= OriginGame.OmegaRuby)) {
    if (game === OriginGame.ColosseumXd) return DISTANT_LAND_STRING
    return game <= OriginGame.Black2 ? regionString : FARAWAY_PLACE_STRING
  } else if (format === 'PK7' && !(game >= OriginGame.Sun && game <= OriginGame.UltraMoon)) {
    if (game === OriginGame.ColosseumXd) return DISTANT_LAND_STRING
    return game <= OriginGame.OmegaRuby || OriginGames.isGameboy(game)
      ? regionString
      : FARAWAY_PLACE_STRING
  } else if (format === 'PK8' && !OriginGames.isSwSh(game)) {
    return game <= OriginGame.LetsGoEevee ? regionString : FARAWAY_PLACE_STRING
  } else if (format === 'PB8' && !OriginGames.isBdsp(game)) {
    if (game === OriginGame.LegendsArceus) return 'in the Sinnoh region of old' // todo: i18n
    if (OriginGames.isFrlgSwitch(game)) return DISTANT_LAND_STRING
    return game <= OriginGame.Shield ? regionString : FARAWAY_PLACE_STRING
  } else if (format === 'PA8' && game !== OriginGame.LegendsArceus) {
    if (OriginGames.isBdsp(game)) return 'in the Sinnoh region made new' // todo: i18n
    if (OriginGames.isFrlgSwitch(game)) return DISTANT_LAND_STRING
    return game <= OriginGame.ShiningPearl ? regionString : FARAWAY_PLACE_STRING
  } else if (format === 'PK9' && !OriginGames.isScarletViolet(game)) {
    if (OriginGames.isFrlgSwitch(game)) return DISTANT_LAND_STRING
    return game <= OriginGame.Violet ? regionString : FARAWAY_PLACE_STRING
  } else if (format === 'PA9' && game !== OriginGame.LegendsZa) {
    if (OriginGames.isFrlgSwitch(game)) return DISTANT_LAND_STRING
    return game <= OriginGame.LegendsZa ? regionString : FARAWAY_PLACE_STRING
  }
  return regionString
}

export const getLocationString = (
  game: OriginGame,
  index: number,
  nationalDex: NationalDex,
  trainerID: number,
  trainerName: string,
  language: Language,
  egg = false
) => {
  let regionString = `in the ${OriginGames.gameSettingName(game)} region` // todo: i18n
  let isEeveelution = [133, 134, 135, 136, 196, 197, 470, 471, 720].includes(nationalDex)
  let isGcnMetAt254 = game === OriginGame.ColosseumXd && index === 254

  if (!index) {
    if (game === OriginGame.ColosseumXd) {
      if (isEeveelution) {
        return 'from dad' // todo: i18n
      }
      return DISTANT_LAND_STRING
    }
    if (OriginGames.isGameboy(game)) {
      return regionString
    }
    return 'an undefined location' // todo: i18n
  }

  if (isGcnMetAt254 && [196, 197].includes(nationalDex)) {
    return 'old friend' // todo: i18n
  }

  // TODO: non-English Trainer names
  if (
    isGcnMetAt254 &&
    [213, 246, 247, 248, 307, 308, 311].includes(nationalDex) &&
    trainerID === 37149 &&
    trainerName === 'DUKING'
  ) {
    return `from ${trainerName}` // todo: i18n
  }

  if (
    (OriginGames.isGameboy(game) && [30013, 30017].includes(index)) ||
    (OriginGames.isFrlgSwitch(game) && index === 254)
  ) {
    return regionString
  }

  if (OriginGames.isGba(game) && index === 254) {
    return GEN3_TRADE_STRING
  }
  if (
    ((game >= OriginGame.HeartGold && game <= OriginGame.Platinum) ||
      game === OriginGame.BattleRevolution) &&
    index === 2001
  ) {
    return 'in a link trade' // todo: i18n
  }
  if (
    (OriginGames.isLetsGo(game) && index === 30001) ||
    (game >= OriginGame.White && game <= OriginGame.Black2 && index === 30002)
  ) {
    return 'in a Link Trade' // todo: i18n
  }

  if (game === OriginGame.BattleRevolution && index === 0x37) {
    return 'in Pokétopia' // todo: i18n
  }

  if (game <= OriginGame.White && index === 30001) {
    return 'at the Poké Transfer Lab' // todo: i18n
  }

  if (OriginGames.isSwSh(game) && index >= 59994 && index <= 60000) {
    return 'in a faraway place' // todo: i18n
  }

  const location = Lookup.locationName(game, language, index)
  if (!location) return `[LOCATION INDEX ${index}]` // todo: i18n

  if (egg) {
    return `from ${location}`
  } else if (
    (OriginGames.isBdsp(game) || (game >= OriginGame.Sword && game != OriginGame.PolishedCrystal && index < 30000)) &&
    language === Language.English
  ) {
    // handle english nominatives for relevant locations in all switch games
    // contributions welcome for non-english!
    return location
  } else if (
    (OriginGames.isSwSh(game) || game === OriginGame.LegendsArceus) &&
    language !== Language.English &&
    index < 30000
  ) {
    return location // handle supported non-English nominative locations
  } else if (location?.startsWith('Route')) {
    return `on ${location}`
  } else return `in ${location}`
}

const ORIGIN_GAME_BY_FORMAT: { [key: string]: OriginGame } = {
  PK1: OriginGame.Red,
  PK2: OriginGame.Crystal,
  PK3: OriginGame.Emerald,
  PK4: OriginGame.HeartGold,
  PK5: OriginGame.Black2,
  PK6: OriginGame.OmegaRuby,
  PK7: OriginGame.UltraMoon,
  PB7: OriginGame.LetsGoPikachu,
  PK8: OriginGame.Sword,
  PB8: OriginGame.BrilliantDiamond,
  PA8: OriginGame.LegendsArceus,
  PK9: OriginGame.Violet,
  PA9: OriginGame.LegendsZa,
  PK2PolishedCrystal : OriginGame.PolishedCrystal
}

export const getFormatLocationString = (
  index: number,
  format: MonFormat,
  nationalDex: NationalDex,
  trainerID: number,
  trainerName: string,
  language: Language,
  egg = false
) => {
  return getLocationString(
    ORIGIN_GAME_BY_FORMAT[format],
    index,
    nationalDex,
    trainerID,
    trainerName,
    language,
    egg
  )
}
