import { PluginIdentifier } from '@openhome-core/tauri/spectaCommands'
import { FullMetadataLookup } from '@openhome-core/util'
import { pluralize } from '@openhome-core/util/format'
import { $R, Nullable, Option } from '@openhome-core/util/functional'
import { getPublicImageURL } from '@openhome-ui/images/images'
import { getItemIconPath } from '@openhome-ui/images/items'
import { boxIconImagePath } from '@openhome-ui/pokemon/useBoxIconImage'
import { getDetailsOfficialSave, getDetailsPluginSave } from '@openhome-ui/saves/util'
import { MonSpriteData } from '@openhome-ui/state/plugin/reducer'
import { OPENHOME_COLOR } from '@openhome-ui/util/color'
import { Item, Pokerus } from '@pkm-rs/pkg'
import { memo } from 'react'
import { HyperTrainIcon } from '../../icons/Icons'
import { BaseBadge, BaseBadgeProps } from './BaseBadge'
import { ImageBadge } from './ImageBadge'

type TopRightNumericalBadgeProps = BaseBadgeProps & {
  value?: number
  percent?: boolean
} & (
    | {
        percent?: false
        max: number
      }
    | {
        percent: true
        max?: undefined
      }
  )

function colorByPercent(percent: number) {
  if (percent < 30) return '#bbb'
  if (percent < 65) return `hsl(39, 80%, 71%)`
  if (percent < 90) return 'hsl(75, 80%, 70%)'
  if (percent < 100) return 'hsl(105, 89%, 58%)'
  return 'hsl(204, 99%, 65%)'
}

function NumericBadge({ value, percent, max: maxProp }: TopRightNumericalBadgeProps) {
  if (value === undefined) return null

  const color = colorByPercent(percent ? value : Math.min((value / maxProp) * 100, 100))
  return (
    value !== undefined &&
    (percent || value > 0) && (
      <BaseBadge className="numerical-badge" backgroundColor={color}>
        {value}
        {percent ? '%' : ''}
      </BaseBadge>
    )
  )
}

export type BadgeProps = BaseBadgeProps & {
  showIf?: Option<boolean>
  showLabel?: boolean
}

export type BadgePropsNoBackground = Omit<BadgeProps, 'backgroundColor'>

function labelIf(showLabel: Option<boolean>, label: Option<string>): Option<string> {
  return showLabel ? label : undefined
}

function AlphaBadge(props: Omit<BadgeProps, 'backgroundColor'>) {
  const label = labelIf(props.showLabel, 'Alpha')
  return (
    <ImageBadge
      tooltip="Alpha"
      src={getPublicImageURL('icons/Alpha.png')}
      backgroundColor="#f2352d"
      label={label}
      {...props}
    />
  )
}

export type ItemBadgeProps = BadgeProps & { item: Option<Item> }

function ItemBadge(props: ItemBadgeProps) {
  const label = labelIf(props.showLabel, props.item?.name ?? 'No Item')
  return (
    <ImageBadge
      src={props.item ? getItemIconPath(props.item?.index) : '/icons/no-icon.png'}
      backgroundColor={props.backgroundColor}
      label={label}
      noSillhouette
      {...props}
    />
  )
}

export type GameBadgeProps = BadgePropsNoBackground & {
  originGame?: Nullable<number>
  plugin?: Nullable<PluginIdentifier>
} & ({ withName?: boolean; withNameAbbr?: never } | { withName?: never; withNameAbbr?: boolean })

export function GameBadge(props: GameBadgeProps) {
  const details = props.plugin
    ? getDetailsPluginSave(props.plugin)
    : props.originGame
      ? getDetailsOfficialSave(props.originGame)
      : null

  if (!details) return null

  const { shortName, fullName, markIconPath, backgroundColor } = details
  if (!markIconPath) return null

  const tooltipText = props.tooltip ?? (props.withNameAbbr ? undefined : shortName)

  return (
    <ImageBadge
      tooltip={tooltipText}
      src={markIconPath}
      backgroundColor={backgroundColor}
      label={props.withNameAbbr ? shortName : props.withName ? fullName : undefined}
      {...props}
    />
  )
}

function OpenHomeBadge(props: BadgePropsNoBackground) {
  return (
    <BaseBadge tooltip="OpenHome" backgroundColor={OPENHOME_COLOR} color="#111" {...props}>
      OpenHome
    </BaseBadge>
  )
}

function GigantamaxBadge(props: BadgePropsNoBackground) {
  const label = labelIf(props.showLabel, 'Gigantamax')
  return (
    <ImageBadge
      tooltip="Gigantamax"
      src={getPublicImageURL('icons/GMax.png')}
      backgroundColor="#e60040"
      label={label}
      {...props}
    />
  )
}

function HyperTrainBadge(props: BadgeProps) {
  const label = labelIf(props.showLabel, 'Hyper Trained')
  return (
    <ImageBadge
      tooltip="Hyper Trained"
      src={HyperTrainIcon}
      color="black"
      label={label}
      {...props}
      backgroundColor={props.backgroundColor ?? 'var(--hyper-train-color)'}
    />
  )
}

function NsPokemonBadge(props: BadgePropsNoBackground) {
  const label = labelIf(props.showLabel, "N's Pokemon")
  return (
    <ImageBadge
      tooltip="N's Pokemon"
      src={getPublicImageURL('icons/N.png')}
      backgroundColor="#7ed67e"
      label={label}
      {...props}
    />
  )
}

function PokerusBadge(props: BadgePropsNoBackground & { pokerusByte: Option<number> }) {
  const pokerus = Pokerus.fromByte(props.pokerusByte ?? 0)
  switch (pokerus.status()) {
    case 'Uninfected':
      return null
    case 'Infected': {
      const message = `${pluralize(pokerus.daysRemaining(), 'Day')} Remaining`
      const label = labelIf(props.showLabel, message)
      return (
        <ImageBadge
          src={getPublicImageURL('icons/pokerus-infected.png')}
          color="white"
          backgroundColor="#eb3cae"
          label={label}
          tooltip={`Pokérus: ${message}`}
          {...props}
        />
      )
    }
    case 'Cured': {
      const label = labelIf(props.showLabel, 'Cured')
      return (
        <ImageBadge
          src={getPublicImageURL('icons/pokerus-cured.png')}
          backgroundColor="white"
          color="#eb3cae"
          label={label}
          tooltip="Pokérus: Cured"
          {...props}
        />
      )
    }
  }
}

function TitanBadge(props: BadgePropsNoBackground) {
  const label = labelIf(props.showLabel, 'Titan')
  return (
    <ImageBadge
      tooltip="Titan"
      src={getPublicImageURL('icons/titan.svg')}
      backgroundColor="#a0caa0"
      label={label}
      {...props}
    />
  )
}

function TotemBadge(props: BadgePropsNoBackground) {
  const label = labelIf(props.showLabel, 'Totem')
  return (
    <ImageBadge
      tooltip="Totem"
      src={getPublicImageURL('icons/totem.svg')}
      backgroundColor="#e4c30a"
      label={label}
      {...props}
    />
  )
}

type PokemonIconBadgeProps = BadgeProps & { mon: Omit<MonSpriteData, 'format'> }

function PokemonIconBadge(props: PokemonIconBadgeProps) {
  const label = labelIf(props.showLabel, FullMetadataLookup(props.mon)?.formName)
  return $R(boxIconImagePath({ ...props.mon, format: 'OHPKM' }, 'default')).match(
    (imagePath) => <ImageBadge src={imagePath} noSillhouette label={label} {...props} />,
    (err) => <div>{err}</div>
  )
}

const Badge = {
  Alpha: memo(AlphaBadge),
  Game: memo(GameBadge),
  OpenHome: memo(OpenHomeBadge),
  Gigantamax: memo(GigantamaxBadge),
  HyperTrain: memo(HyperTrainBadge),
  Image: memo(ImageBadge),
  Item: memo(ItemBadge),
  Numeric: memo(NumericBadge),
  NsPokemon: memo(NsPokemonBadge),
  PokemonIcon: memo(PokemonIconBadge),
  Pokerus: memo(PokerusBadge),
  Titan: memo(TitanBadge),
  Totem: memo(TotemBadge),
}

export default Badge
