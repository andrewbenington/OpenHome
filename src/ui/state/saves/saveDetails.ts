import { SAVClass } from '@openhome-core/save/types'
import { Option } from '@openhome-core/util/functional'
import { Language, OriginGame } from '@pkm-rs/pkg'

export type SaveDetails = {
  game?: OriginGame
  language?: Language
}

export type SaveDetailsPromptData = {
  saveType: SAVClass
  guessedGame: Option<OriginGame>
  possibleGames: OriginGame[]

  guessedLanguage: Option<Language>
  possibleLanguages: Language[]
}
