import { useEffect, useRef } from 'react'
import { ChevronDown, Sun, Volume2 } from 'lucide-react'
import type { Action, Region, Snapshot, ZonePreview, Zones } from './model'

const labels = { top: 'Top', bottom: 'Bottom', lower_left: 'Lower left', lower_right: 'Lower right' }
type Slot = keyof typeof labels
const actions = { volume: 'Volume', brightness: 'Brightness', off: 'Off' }

function name(region: Region) {
  const edge = region.strip
  if (region.segment === 'whole') return edge[0].toUpperCase() + edge.slice(1)
  return (region.segment === 'upper' ? 'Upper ' : 'Lower ') + edge
}

function bounds({ x, y, width, height }: Pick<Region, 'x' | 'y' | 'width' | 'height'>) {
  return { left: x + '%', top: y + '%', width: width + '%', height: height + '%' }
}

function Strip({ region, selected, locked }: { region: Region; selected: boolean; locked: boolean }) {
  const { strip, segment, axis, tuning: { action, reverse } } = region
  const horizontal = axis === 'horizontal'
  const Icon = action === 'volume' ? Volume2 : Sun
  const direction = horizontal ? (reverse ? 'left' : 'right') : (reverse ? 'down' : 'up')
  const arrow = { left: '←', right: '→', down: '↓', up: '↑' }[direction]
  const description = name(region) + ' · ' + actions[action] +
    (action === 'off' ? '' : '. Swipe ' + direction + ' to increase')
  const contents = <>
    {!horizontal && action !== 'off' && <Icon size={15} aria-hidden />}
    <span aria-hidden>{horizontal ? actions[action] : action === 'off' ? '–' : ''}
      {action !== 'off' && ' ' + arrow}</span>
  </>
  const className = 'zone ' + axis + (action === 'off' ? ' off' : '') + (selected ? ' active' : '')
  if (segment === 'upper') {
    return <div role="img" className={className} style={bounds(region)} aria-label={description}
      title={description + '. Change this edge in the main editor.'}>{contents}</div>
  }
  const key = strip === 'left' ? 'lower_left' : strip === 'right' ? 'lower_right' : strip
  const edit = segment === 'whole' && !horizontal ? 'Set lower half' : 'Edit ' + labels[key].toLowerCase()
  return <button disabled={locked} className={className} style={bounds(region)}
    aria-label={description + '. ' + edit} title={description + '. ' + edit}
    onClick={() => document.getElementById('zone-' + key)?.focus()}>{contents}</button>
}

function Meter({ action, view, active }: {
  action: 'volume' | 'brightness'; view: Snapshot; active?: Region
}) {
  const Icon = action === 'volume' ? Volume2 : Sun
  return <section className={'channel' + (active?.tuning.action === action ? ' engaged' : '')}>
    <h2>{actions[action]}</h2>
    <div className="display">
      <Icon aria-hidden size={30} />
      <output aria-live="off" aria-label={actions[action] + ' preview'}>
        {view[action] == null ? '—' : <>{view[action]}<small>%</small></>}
      </output>
    </div>
  </section>
}

export function ZoneEditor({ view, zones, locked, change }: {
  view: Snapshot; zones: ZonePreview; locked: boolean; change: (options: Zones | null) => void
}) {
  const { options, regions, corner } = zones
  const done = useRef<HTMLButtonElement>(null)
  const closeAfterEdit = useRef(false)
  const edited = useRef<HTMLInputElement | HTMLSelectElement | null>(null)
  function edit(field: HTMLInputElement | HTMLSelectElement, next: Zones) {
    edited.current = document.activeElement === field ? field : null
    change(next)
  }
  useEffect(() => {
    if (locked) return
    const field = edited.current
    edited.current = null
    if (closeAfterEdit.current) {
      // Done now uses the updated Preview epoch. Unmounting discards the request.
      closeAfterEdit.current = false
      done.current?.click()
      return
    }
    if (document.hasFocus() && document.activeElement === document.body) field?.focus()
  }, [locked])

  useEffect(() => {
    function close(event: KeyboardEvent) {
      if (event.key !== 'Escape' || event.defaultPrevented || event.isComposing || event.repeat) return
      if (event.target instanceof HTMLSelectElement && CSS.supports('selector(:open)') &&
          event.target.matches(':open')) return
      if (done.current?.disabled) closeAfterEdit.current = true
      else done.current?.click()
    }
    window.addEventListener('keydown', close)
    return () => window.removeEventListener('keydown', close)
  }, [])

  const active = zones.active === null ? undefined : regions[zones.active]
  // Cross the enabled strips using the exact bounds sent by the recognizer.
  const enabled = regions.filter(r => r.tuning.action !== 'off')
  const overlaps = enabled.filter(r => r.axis === 'horizontal').flatMap(end =>
    enabled.filter(r => r.axis === 'vertical' && r.y < end.y + end.height && end.y < r.y + r.height)
      .map(side => ({ side, end })))
  const event = corner && (corner.kind === 'tap' ? 'Tap' : 'Hold')
  const title = active ? name(active) : corner ? labels[corner.end] + ' ' + corner.side : 'Touchpad zones'
  const hasHorizontal = options.top !== 'off' || options.bottom !== 'off'
  const hint = !hasHorizontal ? 'Choose a top or bottom action to try a horizontal swipe.' :
    options.corners && overlaps.length ? 'Tap a striped corner or hold it for half a second.' :
    overlaps.length ? 'In a striped corner, swipe straight along either edge.' :
    'Swipe along a strip. Arrows point toward higher levels.'
  const detail = view.feedback || event || (active ? actions[active.tuning.action] : hint)

  return <>
    <div className="instrument">
      <Meter action="volume" view={view} active={active} />
      <div className="bezel">
        <div className="pad zone-map" role="group" aria-label="Zone map">
          {regions.map((r, i) => <Strip key={r.strip + r.segment} region={r}
            locked={locked} selected={i === zones.active} />)}
          {overlaps.map(({ side, end }) => <i key={side.strip + end.strip} aria-hidden
            className={'zone-overlap' + (corner?.side === side.strip && corner.end === end.strip ? ' hit' : '')}
            style={bounds({ x: side.x, width: side.width, y: end.y, height: end.height })} />)}
          <div className="zone-readout" role="status">
            <b>{title}</b><span>{detail}</span>
          </div>
          {view.touches.map(p => <div key={p.id} className={'contact' + (active ? ' on-edge' : '')}
            style={{ left: p.x * 100 + '%', top: p.y * 100 + '%' }} />)}
        </div>
      </div>
      <Meter action="brightness" view={view} active={active} />
    </div>
    <section className="guide zones" aria-label="Extra zones">
      <div className="guide-row">
        <h2>Try zones</h2>
        <label className="direction">
          <input type="checkbox" role="switch" checked={options.corners}
            disabled={locked || (!overlaps.length && !options.corners)}
            onChange={e => edit(e.currentTarget, { ...options, corners: e.target.checked })} />
          Show corner taps and holds
        </label>
        <button className="key apply" ref={done} title="Close zone preview (Esc)"
          disabled={locked} onClick={() => change(null)}>Done</button>
      </div>
      <div className="zone-fields">
        {(Object.keys(labels) as Slot[]).map(key => <label key={key}>
          {labels[key]}
          <span className="assignment">
            <select id={'zone-' + key} value={options[key]} disabled={locked}
              onChange={e => edit(e.currentTarget, { ...options, [key]: e.target.value as Action })}>
              <option value="off">{key.startsWith('lower') ? 'Unsplit' : 'Off'}</option>
              <option value="volume">Volume</option>
              <option value="brightness">Brightness</option>
            </select>
            <ChevronDown size={14} aria-hidden />
          </span>
        </label>)}
      </div>
    </section>
  </>
}
