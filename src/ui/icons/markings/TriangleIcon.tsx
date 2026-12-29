/* Triangle fill by phosphor
Source: https://www.svgrepo.com/svg/364951/triangle-fill/
License: MIT — https://www.svgrepo.com/page/licensing/#MIT
Author/source link: https://github.com/phosphor-icons/phosphor-icons
 Uploaded to: SVG Repo, www.svgrepo.com, Generator: SVG Repo Mixer Tools  */
import { useId } from 'react'
import { IconBaseProps } from 'react-icons'

export default function TriangleIcon(props: IconBaseProps) {
  const id = useId()
  return (
    <svg
      fill={props.color ?? 'var(--marking-icon-color)'}
      width={props.size}
      height={props.size}
      viewBox={'0 0 244 244'}
      id={id + '-1'}
      xmlns={'http://www.w3.org/2000/svg'}
      aria-label={'Triangle Marking'}
      focusable={'false'}
      {...props}
    >
      <path
        d={
          'M236.77344,211.97656a23.75471,23.75471,0,0,1-20.79688,12.01563H40.02344a23.9925,23.9925,0,0,1-20.76563-36.02344L107.23437,35.97656h-.00781a24.00413,24.00413,0,0,1,41.54688,0l87.96875,151.99219A23.744,23.744,0,0,1,236.77344,211.97656Z'
        }
        fill={props.color ?? 'var(--marking-icon-color)'}
      />
    </svg>
  )
}
