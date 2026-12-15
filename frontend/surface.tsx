import { useRef, type PointerEvent, type CSSProperties } from 'react'
import { ArrowDown, ArrowUp, Fingerprint, MousePointer2 } from 'lucide-react'
import { demoEdge, demoLevel, type Edge, type Snapshot } from './model'
import { actions } from './controls'

type Props = {
  view: Snapshot
  demo: boolean
  change: (view: Snapshot) => void
}

function Meter({ edge, view }: { edge: Edge; view: Snapshot }) {
  const action = view.settings[edge]
  const { icon: Icon, label } = actions[action]
  const value = action === 'off' ? null : view[action]
  return <div className={'meter ' + edge}>
    <span><Icon size={17} />{label}
      <strong>{value === null ? '—' : value + '%'}</strong>
    </span>
    <div className="track"><i style={{ width: (value ?? 0) + '%' }} /></div>
  </div>
}

export function Surface({ view, demo, change }: Props) {
  const { touches, edge, settings } = view
  const drag = useRef<{ id: number; y: number; origin: number; edge: Edge | null } | null>(null)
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
      drag.current = { id: e.pointerId, y, origin, edge }
    }
    const d = drag.current
    if (!d || d.id !== e.pointerId) return
    if (e.type !== 'pointerdown' && e.type !== 'pointermove') {
      drag.current = null
      change({ ...view, touches: [], edge: null })
      return
    }
    if (d.edge && (d.edge === 'left' ? x : 1 - x) > settings.width / 100 + 0.025) d.edge = null
    const next = { ...view, touches: [{ x, y }], edge: d.edge }
    const action = d.edge && settings[d.edge]
    if (action && action !== 'off') next[action] = demoLevel(d.origin, d.y - y, settings)
    change(next)
  }

  const point = touches[0]
  const position = (v: number) => Math.round(v * 100) + '%'
  return <section className="visual" aria-label="Touchpad preview">
    <div className="section-head">
      <h2>Touchpad</h2>
      <span className="readout">{point ? 'X ' + position(point.x) + '   Y ' + position(point.y) :
        settings.width + '% on each side'}</span>
    </div>
    <div className={'pad ' + (demo ? 'demo' : '')}
      style={{ '--zone': settings.width + '%' } as CSSProperties}
      onPointerDown={pointer} onPointerMove={pointer} onPointerUp={pointer}
      onPointerCancel={pointer} onLostPointerCapture={pointer}>
      {(['left', 'right'] as const).map(side => {
        const Icon = actions[settings[side]].icon
        return <div key={side} className={'zone ' + side + (edge === side ? ' active' : '') +
          (settings[side] === 'off' ? ' off' : '')}>
          <ArrowUp /><Icon className="action" /><ArrowDown />
        </div>
      })}
      {!point && <div className="hint">
        {demo ? <MousePointer2 /> : <Fingerprint />}
        <b>{demo ? 'Drag along an edge' : 'Glide along an edge'}</b>
        <span>{demo ? 'Try the colored strips with your mouse' : 'Slide one finger up or down'}</span>
      </div>}
      {touches.length > 1 && <b className="paused">Multi-finger gesture paused</b>}
      {touches.map((p, i) =>
        <div key={i} className={'contact ' + (edge || '')} style={{ left: p.x * 100 + '%', top: p.y * 100 + '%' }} />)}
    </div>
    <div className="meters">
      <Meter edge="left" view={view} />
      <Meter edge="right" view={view} />
    </div>
  </section>
}
