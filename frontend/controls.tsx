import { ArrowLeftRight, ChevronDown, CircleSlash, RotateCcw, Sun, Volume2 } from 'lucide-react'
import type { CSSProperties } from 'react'
import { defaults, swap, type Settings, type Action, type Edge } from './model'

export const actions = {
  volume: { label: 'Volume', icon: Volume2 },
  brightness: { label: 'Brightness', icon: Sun },
  off: { label: 'Disabled', icon: CircleSlash },
}
const speed = ['Slowest', 'Slow', 'Normal', 'Fast', 'Fastest']

type Props = { settings: Settings; update: (next: Settings) => void }

function Assignment({ edge, settings, update }: Props & { edge: Edge }) {
  const Icon = actions[settings[edge]].icon
  return <label className={'assignment ' + edge}>
    <span><i />{edge === 'left' ? 'Left edge' : 'Right edge'}</span>
    <span className="select">
      <Icon size={17} />
      <select value={settings[edge]} aria-label={edge === 'left' ? 'Left edge' : 'Right edge'}
        onChange={e => update({ ...settings, [edge]: e.target.value as Action })}>
        {Object.entries(actions).map(([key, action]) =>
          <option key={key} value={key}>{action.label}</option>)}
      </select>
      <ChevronDown className="chevron" size={15} />
    </span>
  </label>
}

function Slider({ settings, update, name, label, min, max }: Props & {
  name: 'width' | 'sensitivity'; label: string; min: number; max: number
}) {
  const value = settings[name]
  const display = name === 'width' ? value + '%' : speed[value - 1]
  return <label className="slider">
    <span>{label}<strong>{display}</strong></span>
    <input type="range" min={min} max={max} value={value} aria-label={label}
      aria-valuetext={display} onChange={e => update({ ...settings, [name]: e.target.valueAsNumber })}
      style={{ '--fill': (value - min) * 100 / (max - min) + '%' } as CSSProperties} />
    {name === 'sensitivity' && <span className="ticks" aria-hidden><i /><i /><i /><i /><i /></span>}
  </label>
}

export function Controls(props: Props) {
  const { settings, update } = props
  return <section className="controls" aria-label="Gesture settings">
    <div className="section-head">
      <h2>Edge actions</h2>
      <button className="link" onClick={() => update(swap(settings))}>
        <ArrowLeftRight size={15} />Swap
      </button>
    </div>
    <Assignment edge="left" {...props} />
    <Assignment edge="right" {...props} />
    <div className="divider" />
    <Slider name="width" label="Edge width" min={6} max={22} {...props} />
    <Slider name="sensitivity" label="Sensitivity" min={1} max={5} {...props} />
    <label className="reverse">
      Reverse direction
      <input type="checkbox" role="switch" checked={settings.reverse}
        onChange={e => update({ ...settings, reverse: e.target.checked })} />
    </label>
    <div className="divider" />
    <button className="link reset" onClick={() => update(defaults)}>
      <RotateCcw size={15} />Restore defaults
    </button>
  </section>
}
