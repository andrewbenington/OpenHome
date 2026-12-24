import { Markings, MarkingShape, markingsHaveColor, MarkingValue } from '@openhome-core/util/types'
import CircleIcon from '@openhome-ui/icons/markings/CircleIcon'
import DiamondIcon from '@openhome-ui/icons/markings/DiamondIcon'
import HeartIcon from '@openhome-ui/icons/markings/HeartIcon'
import SquareIcon from '@openhome-ui/icons/markings/SquareIcon'
import StarIcon from '@openhome-ui/icons/markings/StarIcon'
import TriangleIcon from '@openhome-ui/icons/markings/TriangleIcon'
import OhoButton from '../OhoButton'

type MarkingsProps<M extends Markings> = {
  readonly markings: M
  onUpdate?: (newMarkings: M) => void
}

const getMarkingColorByNumber = (value: MarkingValue) => {
  if (value === 'blue' || value === true) return 'blue'
  if (value === 'red') return 'red'
  return 'var(--marking-icon-color)'
}

const MarkingsDisplay = <M extends Markings>(props: MarkingsProps<M>) => {
  const { markings, onUpdate } = props

  const modifiedMarkings = { ...markings }

  const cycleMarkingValue =
    onUpdate && markingsHaveColor(modifiedMarkings)
      ? (shape: MarkingShape) => {
          if (modifiedMarkings[shape] === 'blue') {
            modifiedMarkings[shape] = 'red'
          } else if (modifiedMarkings[shape] === 'red') {
            modifiedMarkings[shape] = 'unset'
          } else {
            modifiedMarkings[shape] = 'blue'
          }

          onUpdate(modifiedMarkings)
        }
      : undefined

  const markingShapes: MarkingShape[] =
    'star' in modifiedMarkings && 'diamond' in modifiedMarkings
      ? ['circle', 'triangle', 'square', 'heart', 'star', 'diamond']
      : ['circle', 'square', 'triangle', 'heart']

  return (
    <div className="markings-container">
      {markingShapes.map((shape) => (
        <Marking
          key={shape}
          shape={shape}
          markings={modifiedMarkings as AnyMarkings}
          onClick={cycleMarkingValue}
        />
      ))}
    </div>
  )
}

type AnyMarkings = {
  [K in MarkingShape]: MarkingValue
}

type MarkingProps = {
  shape: MarkingShape
  markings: AnyMarkings
  onClick?: (shape: MarkingShape) => void
}

function Marking(props: MarkingProps) {
  const { shape, markings, onClick: toggleMarking } = props
  return (
    <OhoButton
      className="marking-button"
      iconOnly
      onClick={() => toggleMarking?.(shape)}
      style={{
        cursor: toggleMarking ? 'pointer' : 'default',
        color: getMarkingColorByNumber(markings[shape]),
      }}
      variant="solid"
    >
      <div className="marking-shape">{<MarkingIcon {...props} />}</div>
    </OhoButton>
  )
}

export default MarkingsDisplay

function shapeRenderer(shape: MarkingShape) {
  switch (shape) {
    case 'circle':
      return CircleIcon
    case 'heart':
      return HeartIcon
    case 'square':
      return SquareIcon
    case 'diamond':
      return DiamondIcon
    case 'star':
      return StarIcon
    case 'triangle':
      return TriangleIcon
  }
}

function MarkingIcon({ shape, markings, onClick: toggleMarking }: MarkingProps) {
  const renderIcon = shapeRenderer(shape)
  return renderIcon({
    style: {
      cursor: toggleMarking ? 'pointer' : 'default',
      color: getMarkingColorByNumber(markings[shape]),
      width: 'var(--icon-size)',
      height: 'var(--icon-size)',
    },
    color: getMarkingColorByNumber(markings[shape]),
  })
}
