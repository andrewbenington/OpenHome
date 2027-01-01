import { PKMInterface } from '@openhome-core/pkm/interfaces'
import { RibbonTitles } from '@openhome-core/resources'
import { ModernRibbon } from '@pkm-rs/pkg'

export function formatTitleAndNickname(mon: PKMInterface) {
  return mon.affixedRibbon
    ? mon.affixedRibbon === (ModernRibbon.Partner as number)
      ? `${mon.trainerName}'s ${mon.nickname}`
      : `${mon.nickname} ${RibbonTitles[mon.affixedRibbon]}`
    : mon.nickname
}
