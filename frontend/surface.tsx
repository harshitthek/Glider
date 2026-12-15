import { useRef, type PointerEvent, type CSSProperties } from 'react'
import { demoEdge, demoSwipe, type Edge, type Snapshot } from './model'

type Props = { view: Snapshot; demo: boolean; change: (view: Snapshot) => void }

// The two ends of the illustration respond independently to the adjacent levels.
// Reuse the linework across input frames instead of rebuilding paths on every poll.
const contours = Array.from({ length: 32 }, (_, n) => {
  const t = n / 31
  const y = 106 + 10 * t
  const d = [
    'M -3 ' + y,
    'C 62 ' + y + ' 87 ' + (89 - 79 * t) + ' 144 ' + (118 - 77 * t),
    'S 217 ' + (229 - 138 * t) + ' 267 ' + (134 - 36 * t),
    'S 339 ' + (108 + 21 * t) + ' 403 ' + (105 + 9 * t),
  ].join(' ')
  return <path d={d} key={n} opacity={0.58 + t * 0.42} />
})

function Rail({ view, side }: { view: Snapshot; side: Edge }) {
  const { settings } = view
  const action = settings[side]
  const level = action === 'off' ? null : view[action]
  return <div aria-hidden className={'rail ' + side + (view.edge === side ? ' engaged' : '') +
    (action === 'off' ? ' off' : '')}>
    <span>{settings.reverse ? '−' : '+'}</span>
    <div className="segments">
      {Array.from({ length: 29 }, (_, n) => <i key={n} className={
        level !== null && Math.round(level * 29 / 100) > n ? 'lit' : ''
      } />)}
    </div>
    <span>{settings.reverse ? '+' : '−'}</span>
  </div>
}

export function Surface({ view, demo, change }: Props) {
  const { touches, edge, settings } = view
  const drag = useRef<{ id: number; y: number; move: ReturnType<typeof demoSwipe>; edge: Edge | null } | null>(null)
  function pointer(e: PointerEvent<HTMLDivElement>) {
    if (!demo || !e.isPrimary) return
    const el = e.currentTarget
    const bounds = el.getBoundingClientRect()
    const x = Math.min(1, Math.max(0, (e.clientX - bounds.left) / bounds.width))
    const y = Math.min(1, Math.max(0, (e.clientY - bounds.top) / bounds.height))
    if (e.type === 'pointerdown') {
      if (e.button !== 0) return
      el.setPointerCapture(e.pointerId)
      const edge = demoEdge(x, settings)
      const action = edge && settings[edge]
      const origin = action && action !== 'off' ? view[action] ?? 50 : 50
      drag.current = { id: e.pointerId, y, move: demoSwipe(origin, settings), edge }
    }
    const d = drag.current
    if (!d || d.id !== e.pointerId) return
    if (e.type !== 'pointerdown' && e.type !== 'pointermove') {
      drag.current = null
      change({ ...view, touches: [], edge: null })
      return
    }
    if (d.edge && (d.edge === 'left' ? x : 1 - x) > settings.width / 100 + 0.025) d.edge = null
    const next = { ...view, touches: [{ id: e.pointerId, x, y }], edge: d.edge }
    const action = d.edge && settings[d.edge]
    if (action && action !== 'off') next[action] = d.move(d.y - y)
    change(next)
  }

  function offset(side: Edge) {
    const action = settings[side]
    return action === 'off' ? 0 : 50 - (view[action] ?? 50)
  }
  const l = offset('left')
  const r = offset('right')
  const shift = (l + r) * 0.35
  const tilt = (r - l) * 0.09
  const origin = touches.length === 1 ? touches[0] : null
  const percent = (v: number) => (v * 100).toFixed(1) + '%'
  return <div className="bezel">
    <div className={'pad' + (demo ? ' demo' : '') + (touches.length ? ' tracking' : '')}
      role="img" aria-label="Touchpad with two vertical edge controls"
      style={{ '--zone': settings.width + '%' } as CSSProperties}
      onPointerDown={pointer} onPointerMove={pointer} onPointerUp={pointer}
      onPointerCancel={pointer} onLostPointerCapture={pointer}>
      <div className="glass" aria-hidden>
        <div className="fiducials"><i /><i /><i /><i /></div>
        <svg className="wave" viewBox="0 0 400 220" preserveAspectRatio="none" fill="none"
          stroke="currentColor" strokeWidth=".95">
          <g style={{ transform: 'translateY(' + shift + 'px) rotate(' + tilt + 'deg)' }}>{contours}</g>
        </svg>
      </div>
      <Rail view={view} side="left" />
      <Rail view={view} side="right" />
      {origin && <div className="scan" style={{ left: percent(origin.x), top: percent(origin.y) }} />}
      {touches.length > 0 && <div className="coords">{origin
        ? 'X ' + percent(origin.x) + '    Y ' + percent(origin.y) : 'Lift all fingers'}</div>}
      {touches.map(p => <div key={p.id} className={'contact' + (edge ? ' on-edge' : '')}
        style={{ left: percent(p.x), top: percent(p.y) }} />)}
    </div>
  </div>
}
