import { ArrowLeftRight, ChevronDown, CircleSlash, Sun, Volume2, VolumeX } from 'lucide-react'
import { swap, type Settings, type Edge, type Action, type Snapshot } from './model'

const actions = {
  volume: { label: 'Volume', icon: Volume2 },
  brightness: { label: 'Brightness', icon: Sun },
  off: { label: 'Disabled', icon: CircleSlash },
}
const speeds = ['Slowest', 'Slow', 'Normal', 'Fast', 'Fastest']

type Props = {
  settings: Settings
  update: (settings: Settings) => void
  locked: boolean
}

export function Channel({ edge, view, settings, update, locked }: Props & {
  edge: Edge; view: Snapshot
}) {
  const action = settings[edge]
  const muted = action === 'volume' && view.muted
  const Icon = muted ? VolumeX : actions[action].icon
  const value = action === 'off' ? null : view[action]
  const side = edge === 'left' ? 'Left edge' : 'Right edge'
  const checking = view.live && view.reading && action !== 'off' && value === null
  // Announce state transitions without speaking every percentage during a swipe.
  const announcement = !view.live || action === 'off' ? '' : checking
    ? `Checking ${action}.`
    : `${actions[action].label} reading ${value === null ? 'unavailable' : 'ready'}.`
  return <section aria-label={side + ' control'}
    className={'channel ' + edge + (view.edge === edge ? ' engaged' : '')}>
    <h2>{side}{muted && <span>Muted</span>}</h2>
    <div className="display">
      <Icon aria-hidden size={31} strokeWidth={1.85} />
      <output aria-label={side + ' level'} aria-live="off">
        {value === null ? (checking ? '…' : '—')
          : <>{value}<small>%</small></>}
      </output>
      <span className="level-status" role="status" aria-live="polite">{announcement}</span>
    </div>
    <label className="assignment">
      <select disabled={locked} value={action} aria-label={side}
        onChange={e => update({ ...settings, [edge]: e.target.value as Action })}>
        {Object.entries(actions).map(([key, action]) =>
          <option key={key} value={key}>{action.label}</option>)}
      </select>
      <ChevronDown size={14} strokeWidth={2.25} />
    </label>
  </section>
}

function Fader({ settings, update, name, label, min, max }: Props & {
  name: 'width' | 'sensitivity'; label: string; min: number; max: number
}) {
  const value = settings[name]
  const display = name === 'width' ? value + '%' : speeds[value - 1]
  return <label className="fader">
    <span className="caption">{label}<b>{display}</b></span>
    <span className="scale">
      <input type="range" min={min} max={max} value={value} aria-label={label}
        aria-valuetext={display} onChange={e => update({ ...settings, [name]: e.target.valueAsNumber })} />
      <span className={'ticks ' + name} aria-hidden>
        {Array.from({ length: 17 }, (_, n) => <i key={n} />)}
      </span>
    </span>
  </label>
}

export function Controls(props: Props) {
  const { settings, update, locked } = props
  return <fieldset className="tuning" disabled={locked} aria-label="Gesture settings">
    <Fader name="width" label="Edge width" min={6} max={22} {...props} />
    <Fader name="sensitivity" label="Sensitivity" min={1} max={5} {...props} />
    <label className="direction">
      Reverse direction
      <input type="checkbox" role="switch" checked={settings.reverse}
        onChange={e => update({ ...settings, reverse: e.target.checked })} />
    </label>
    <button className="key swap" onClick={() => update(swap(settings))}>
      <ArrowLeftRight size={17} />Swap edges
    </button>
  </fieldset>
}
