import { Markings, MarkingShape, markingsHaveColor, MarkingValue } from '@openhome-core/util/types'
import CircleIcon from '@openhome-ui/icons/markings/CircleIcon'
import DiamondIcon from '@openhome-ui/icons/markings/DiamondIcon'
import HeartIcon from '@openhome-ui/icons/markings/HeartIcon'
import SquareIcon from '@openhome-ui/icons/markings/SquareIcon'
import StarIcon from '@openhome-ui/icons/markings/StarIcon'
import TriangleIcon from '@openhome-ui/icons/markings/TriangleIcon'
import { MarkingsSixShapesColors } from '@pkm-rs/pkg'
import OhoButton from '../OhoButton'

type MarkingsProps<M extends Markings> = {
  readonly markings: M
  onUpdate?: (newMarkings: MarkingsSixShapesColors) => void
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
          key={`${shape}-${getMarkingIfExists(markings, shape)}`}
          shape={shape}
          markings={modifiedMarkings}
          onClick={cycleMarkingValue}
        />
      ))}
    </div>
  )
}

function getMarkingIfExists(markings: Markings, shape: MarkingShape) {
  if (shape === 'star' || shape === 'diamond') {
    return 'star' in markings ? markings[shape] : undefined
  } else {
    return markings[shape]
  }
}

type MarkingProps<M extends Markings> = {
  shape: MarkingShape
  markings: M
  onClick?: (shape: MarkingShape) => void
}

function Marking<M extends Markings>(props: MarkingProps<M>) {
  const { shape, markings, onClick: toggleMarking } = props
  const marking = getMarkingIfExists(markings, shape)

  return marking !== undefined ? (
    <OhoButton
      className="marking-button"
      iconOnly
      onClick={() => toggleMarking?.(shape)}
      style={{
        cursor: toggleMarking ? 'pointer' : 'default',
        color: getMarkingColorByNumber(marking),
      }}
      variant="solid"
    >
      <div className="marking-shape">{<MarkingIcon {...props} />}</div>
    </OhoButton>
  ) : null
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

function MarkingIcon<M extends Markings>({
  shape,
  markings,
  onClick: toggleMarking,
}: MarkingProps<M>) {
  const renderIcon = shapeRenderer(shape)
  const marking = getMarkingIfExists(markings, shape)
  return marking !== undefined
    ? renderIcon({
        style: {
          cursor: toggleMarking ? 'pointer' : 'default',
          color: getMarkingColorByNumber(marking),
          width: 'var(--icon-size)',
          height: 'var(--icon-size)',
        },
        color: getMarkingColorByNumber(marking),
      })
    : null
}
