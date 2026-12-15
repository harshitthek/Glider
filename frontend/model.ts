export type Action = 'volume' | 'brightness' | 'off'
export type Edge = 'left' | 'right'
export type Point = { x: number; y: number }
export type Settings = Record<Edge, Action> & {
  width: number
  sensitivity: number
  reverse: boolean
}
export type Snapshot = {
  settings: Settings
  live: boolean
  status: string
  volume: number | null
  brightness: number | null
  edge: Edge | null
  touches: Point[]
  error: string | null
}

export const defaults: Settings = {
  left: 'volume', right: 'brightness', width: 12, sensitivity: 3, reverse: false,
}
export const initial: Snapshot = {
  settings: defaults, live: false, status: 'Waiting for touch',
  volume: 50, brightness: 50, edge: null, touches: [], error: null,
}

export function swap(settings: Settings): Settings {
  return { ...settings, left: settings.right, right: settings.left }
}

export function sameSettings(a: Settings, b: Settings): boolean {
  return a.left === b.left && a.right === b.right && a.reverse === b.reverse &&
    a.width === b.width && a.sensitivity === b.sensitivity
}

// The standalone browser demo has no IPC access. Desktop gestures run entirely in Rust.
export function demoEdge(x: number, settings: Settings): Edge | null {
  const width = settings.width / 100
  const edge = x <= width ? 'left' : x >= 1 - width ? 'right' : null
  return edge && settings[edge] !== 'off' ? edge : null
}

export function demoLevel(origin: number, travel: number, settings: Settings): number {
  if (Math.abs(travel) < 0.04) return origin
  const step = [0.06, 0.045, 0.032, 0.024, 0.018][settings.sensitivity - 1]
  const delta = Math.trunc(travel / step) * (settings.reverse ? -2 : 2)
  return Math.min(100, Math.max(0, origin + delta))
}
