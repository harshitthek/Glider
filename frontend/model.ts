export type Action = 'volume' | 'brightness' | 'off'
export type Edge = 'left' | 'right'
export type Point = { id: number; x: number; y: number }
export type Settings = Record<Edge, Action> & {
  width: number
  sensitivity: number
  reverse: boolean
  startup: boolean
  remember_live: boolean
  indicator: boolean
  hold: boolean
  typing_ms: number
}
export type Snapshot = {
  settings: Settings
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
  left: 'volume', right: 'brightness', width: 12, sensitivity: 3, reverse: false,
  startup: false, remember_live: false, indicator: true, hold: false, typing_ms: 0,
}
export const initial: Snapshot = {
  settings: defaults, live: false, status: 'Waiting for touch',
  volume: 50, brightness: 50, edge: null, touches: [], error: null,
  muted: false, hold_available: false, recovery: false, reading: false,
}

export function swap(settings: Settings): Settings {
  return { ...settings, left: settings.right, right: settings.left }
}

export function sameSettings(a: Settings, b: Settings): boolean {
  return a.left === b.left && a.right === b.right && a.reverse === b.reverse &&
    a.width === b.width && a.sensitivity === b.sensitivity && a.startup === b.startup &&
    a.remember_live === b.remember_live && a.indicator === b.indicator &&
    a.hold === b.hold && a.typing_ms === b.typing_ms
}

// The standalone browser demo has no IPC access. Desktop gestures run entirely in Rust.
export function demoEdge(x: number, settings: Settings): Edge | null {
  const width = settings.width / 100
  const edge = x <= width ? 'left' : x >= 1 - width ? 'right' : null
  return edge && settings[edge] !== 'off' ? edge : null
}

export function demoSwipe(level: number, settings: Settings) {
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
