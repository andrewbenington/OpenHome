/* Square by Noah Jacobus
Source: https://www.svgrepo.com/svg/535653/square/
License: PD — https://www.svgrepo.com/page/licensing/#PD
Author/source link: https://noahjacob.us/
 Uploaded to: SVG Repo, www.svgrepo.com, Generator: SVG Repo Mixer Tools  */
import { IconBaseProps } from 'react-icons'

export default function SquareIcon(props: IconBaseProps) {
  return (
    <svg
      width={'1em'}
      height={'1em'}
      viewBox={'0 0 16 16'}
      fill={'none'}
      xmlns={'http://www.w3.org/2000/svg'}
      role={'img'}
      aria-label={'Square marking'}
      focusable={'false'}
      {...props}
    >
      <rect
        x={'1'}
        y={'1'}
        width={'14'}
        height={'14'}
        fill={props.color ?? 'var(--marking-icon-color)'}
      />
    </svg>
  )
}
