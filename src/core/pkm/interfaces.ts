import { PKM, RomHackPKM } from '@openhome-core/pkm/PKM'
import { PluginIdentifier } from '@openhome-core/tauri/spectaCommands'
import { Stats } from '@openhome-core/util/types'
import { OriginGame, SpeciesMetadata, StatsPreSplit } from '@pkm-rs/pkg'
import { AllPKMFields } from './util/pkmInterface'

// pluginIdentifier for a given plugin format is the plugin origin associated with that format. It is functionally a static field, but is an instance field to allow access from an instance of the class

// pluginOrigin is the pluginIdentifier of the save this mon was met in, if any. This is used to determine whether a mon met in a plugin save is from the same plugin or a different one.

export interface PluginPKMInterface extends PKMInterface {
  gameOfOrigin: OriginGame
  pluginIdentifier: PluginIdentifier
  pluginOrigin?: PluginIdentifier
  selectColor: string
}

export type PKMInterface = AllPKMFields & {
  getStats(): Stats | StatsPreSplit
  // If met in a plugin save, this will be the save's plugin_identifier. otherwise this is empty
  selectColor?: string
  speciesMetadata?: SpeciesMetadata
}

type OfficialFormat = PKM['format']
export type RomHackFormat = RomHackPKM['format']
export type MonFormat = OfficialFormat

export function isRomHackFormat(format: string): format is RomHackFormat {
  return format === 'PK3RR' || format === 'PK3UB' || format === 'PB8LUMI' || format === 'PK9Compass' || format === 'PK2PolishedCrystal'
}
