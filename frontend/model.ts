export type Action = 'volume' | 'brightness' | 'off'
export type Edge = 'left' | 'right'
export type Point = { id: number; x: number; y: number }
export type Tuning = {
  width: number
  sensitivity: number
  reverse: boolean
}
export type EdgeSettings = Tuning & { action: Action }
export type Settings = Record<Edge, EdgeSettings> & {
  linked: boolean
  startup: boolean
  remember_live: boolean
  indicator: boolean
  hold: boolean
  typing_ms: number
}
export type Snapshot = {
  settings: Settings
  preview: Settings | null
  live: boolean
  status: string
  volume: number | null
  brightness: number | null
  reading: boolean
  muted: boolean
  hold_available: boolean
  recovery: boolean
  edge: Edge | null
  touches: Point[]
  error: string | null
}

export const defaults: Settings = {
  left: { action: 'volume', width: 12, sensitivity: 3, reverse: false },
  right: { action: 'brightness', width: 12, sensitivity: 3, reverse: false },
  linked: false,
  startup: false, remember_live: false, indicator: true, hold: false, typing_ms: 0,
}
export const initial: Snapshot = {
  settings: defaults, preview: null, live: false, status: 'Waiting for touch',
  volume: 50, brightness: 50, edge: null, touches: [], error: null,
  muted: false, hold_available: false, recovery: false, reading: false,
}

export function swap(settings: Settings): Settings {
  return {
    ...settings,
    left: { ...settings.left, action: settings.right.action },
    right: { ...settings.right, action: settings.left.action },
  }
}

export function tune(settings: Settings, side: Edge, changes: Partial<Tuning>): Settings {
  const next = { ...settings[side], ...changes }
  const result = { ...settings, [side]: next }
  if (settings.linked) {
    const other = side === 'left' ? 'right' : 'left'
    result[other] = { ...next, action: settings[other].action }
  }
  return result
}

export function toggleLink(settings: Settings, source: Edge): Settings {
  return settings.linked ? { ...settings, linked: false } : tune({ ...settings, linked: true }, source, {})
}

function sameEdge(a: EdgeSettings, b: EdgeSettings) {
  return a.action === b.action && a.width === b.width &&
    a.sensitivity === b.sensitivity && a.reverse === b.reverse
}

export function sameSettings(a: Settings, b: Settings): boolean {
  return sameEdge(a.left, b.left) && sameEdge(a.right, b.right) &&
    a.linked === b.linked && a.startup === b.startup &&
    a.remember_live === b.remember_live && a.indicator === b.indicator &&
    a.hold === b.hold && a.typing_ms === b.typing_ms
}

// The standalone browser demo has no IPC access. Desktop gestures run entirely in Rust.
export function demoEdge(x: number, settings: Settings): Edge | null {
  if (!(x >= 0 && x <= 1)) return null
  const edge = x <= settings.left.width / 100 ? 'left' :
    x >= (100 - settings.right.width) / 100 ? 'right' : null
  return edge && settings[edge].action !== 'off' ? edge : null
}

export function demoSwipe(level: number, settings: Tuning) {
  const step = [60000, 45000, 32000, 24000, 18000][settings.sensitivity - 1]
  let active = false
  let previous = 0
  return (travel: number) => {
    const distance = Math.round(Math.abs(travel) * 1_000_000) * Math.sign(travel)
    if (!active && Math.abs(distance) < 40000) return level
    active = true
    const total = Math.trunc(distance / step)
    const delta = (total - previous) * (settings.reverse ? -2 : 2)
    previous = total
    level = Math.min(100, Math.max(0, level + delta))
    return level
  }
}
