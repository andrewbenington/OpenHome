import Badge from '@openhome-ui/components/badge/Badge'
import { FormUnlockConditions, Item, NationalDex, UnlockCondition } from '@pkm-rs/pkg'
import { Card, Separator } from '@radix-ui/themes'
import './PokedexUnlockCondition.css'

export default function PokedexUnlockCondition(props: {
  conditions: FormUnlockConditions
  nationalDex: NationalDex
}) {
  const { conditions, nationalDex } = props

  return (
    <Card style={{ width: '100%' }}>
      <Badge.PokemonIcon
        mon={{ nationalDex: nationalDex, formIndex: conditions.form_index }}
        showLabel
        style={{ paddingLeft: '0.5rem' }}
      />
      <Separator style={{ marginTop: '0.5rem', marginBottom: '0.5rem' }} />
      <UnlockConditionDisplay conditions={conditions.condition} nationalDex={nationalDex} />
    </Card>
  )
}

type UnlockConditionDisplayProps = {
  conditions: UnlockCondition
  nationalDex: NationalDex
}

function UnlockConditionDisplay(props: UnlockConditionDisplayProps) {
  const { conditions } = props

  if (conditions === 'Automatic') {
    return <p>Unlocked automatically with this species</p>
  }

  if ('HeldItem' in conditions) {
    if (conditions.HeldItem.required_form !== undefined) {
      return (
        <span className="condition-card">
          <span>Unlocked when</span>
          <Badge.PokemonIcon
            mon={{ nationalDex: props.nationalDex, formIndex: conditions.HeldItem.required_form }}
            showLabel
            backgroundColor="white"
          />
          <span>holds item</span>
          <Badge.Item
            item={Item.fromIndex(conditions.HeldItem.item)}
            showLabel
            backgroundColor="white"
          />
        </span>
      )
    } else {
      return (
        <span className="condition-card">
          Unlocked when
          <Badge.PokemonIcon
            mon={{ nationalDex: props.nationalDex, formIndex: 0 }}
            showLabel
            backgroundColor="white"
          />
          <p>holds item</p>
          <Badge.Item
            item={Item.fromIndex(conditions.HeldItem.item)}
            showLabel
            backgroundColor="white"
          />
        </span>
      )
    }
  }

  if ('OtherForm' in conditions) {
    return (
      <span className="condition-card">
        Unlocked automatically with
        <Badge.PokemonIcon
          mon={{ nationalDex: props.nationalDex, formIndex: conditions.OtherForm }}
          showLabel
          backgroundColor="white"
        />
      </span>
    )
  }

  return <p></p>
}
