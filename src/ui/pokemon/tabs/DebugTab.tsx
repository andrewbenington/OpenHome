import { PKMInterface } from '@openhome-core/pkm/interfaces'
import { OhpkmIdentifier } from '@openhome-core/pkm/Lookup'
import { OHPKM } from '@openhome-core/pkm/OHPKM'
import { Commands } from '@openhome-core/tauri/commands'
import { Option, R } from '@openhome-core/util/functional'
import AttributeRow from '@openhome-ui/components/AttributeRow'
import { DebugDataDisplay } from '@openhome-ui/components/DebugDataDisplay'

import { useOhpkmStore } from '@openhome-ui/state/ohpkm'
import { toPokedexUpdatable } from '@openhome-ui/util/pokedex'
import { Flex, Spinner } from '@radix-ui/themes'
import { useQuery } from '@tanstack/react-query'
import { Suspense, use } from 'react'

const DebugTab = (props: { mon: PKMInterface }) => {
  const { mon } = props

  const ohpkmStore = useOhpkmStore()
  const monIdIfTracked = ohpkmStore.getIdIfTracked(mon)

  return (
    <Suspense fallback={<Spinner />}>
      <DebugTabInner mon={mon} idIfTrackedPromise={monIdIfTracked} />
    </Suspense>
  )
}

type DebugTabInnerProps = {
  mon: PKMInterface
  idIfTrackedPromise: Promise<Option<OhpkmIdentifier>>
}

const DebugTabInner = (props: DebugTabInnerProps) => {
  const { mon, idIfTrackedPromise } = props
  const ohpkmStore = useOhpkmStore()

  const monIdIfTracked = use(idIfTrackedPromise)
  const potentialId = ohpkmStore.getPotentialOhpkmId(mon)

  return (
    <div style={{ overflow: 'hidden', height: '100%' }}>
      <Flex
        direction="column"
        gap="2px"
        style={{
          height: '100%',
          padding: 8,
          overflowY: 'auto',
        }}
      >
        <AttributeRow label="OHPKM ID (if tracked)">
          <code>{monIdIfTracked}</code>
        </AttributeRow>
        <AttributeRow label="Hypothetical OHPKM ID">
          <code>{potentialId}</code>
        </AttributeRow>
        <DebugDataDisplay data={toPokedexUpdatable(mon)} />
        <DexUpdates {...props} />
      </Flex>
    </div>
  )
}

async function fetchDexUpdates(mon: PKMInterface) {
  console.dir(toPokedexUpdatable(mon))
  const res = await Commands.getPotentialDexUpdates([toPokedexUpdatable(mon)])
  return R.assert(res)
}

function DexUpdates(props: DebugTabInnerProps) {
  const mon = props.mon
  const {
    data: dexUpdates,
    isPending,
    isError,
    error,
  } = useQuery({
    queryKey: [
      mon instanceof OHPKM
        ? mon.openhomeId
        : (mon.personalityValue ?? `${JSON.stringify(mon.dvs)}-${mon.nickname}`),
    ],
    queryFn: () => fetchDexUpdates(props.mon),
  })

  if (isPending) return <Spinner />
  if (isError) return <p>Something went wrong: {error.message}</p>

  return <DebugDataDisplay data={dexUpdates} />
}

export default DebugTab
