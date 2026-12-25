/* Circle fill by phosphor
Source: https://www.svgrepo.com/svg/364359/circle-fill/
License: MIT — https://www.svgrepo.com/page/licensing/#MIT
Author/source link: https://github.com/phosphor-icons/phosphor-icons
 Uploaded to: SVG Repo, www.svgrepo.com, Generator: SVG Repo Mixer Tools  */
import { IconBaseProps } from 'react-icons'

export default function CircleIcon(props: IconBaseProps) {
  return (
    <svg
      fill={props.color ?? 'var(--marking-icon-color)'}
      width={props.size}
      height={props.size}
      viewBox={'0 0 244 244'}
      xmlns={'http://www.w3.org/2000/svg'}
      role={'img'}
      aria-label={'Circle Marking'}
      focusable={'false'}
      {...props}
    >
      <path
        d={'M232,128A104,104,0,1,1,128,24,104.12041,104.12041,0,0,1,232,128Z'}
        fill={props.color ?? '#000000'}
      />
    </svg>
  )
}
