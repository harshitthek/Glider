import { useEffect, useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { invoke, isTauri } from '@tauri-apps/api/core'
import { CircleAlert, RotateCcw, Settings2, X } from 'lucide-react'
import { Preferences } from './preferences'
import { defaults, initial, sameSettings, type Settings, type Snapshot } from './model'
import { Surface } from './surface'
import { Channel, Controls } from './controls'
import emblem from './mark.svg'
import notices from '../THIRD-PARTY-NOTICES.txt?raw'
import './style.css'

const desktop = isTauri()

function App() {
  const [view, setView] = useState<Snapshot>(initial)
  const [pending, setPending] = useState<Settings | null>(null)
  const [ready, setReady] = useState(!desktop)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const [offline, setOffline] = useState(false)
  const dialog = useRef<HTMLDialogElement>(null)
  const preferences = useRef<HTMLDialogElement>(null)
  const [beforeDialog, setBeforeDialog] = useState<Settings | null>(null)
  const version = useRef(0)
  const [pollCycle, setPollCycle] = useState(0)

  useEffect(() => {
    if (!desktop) return
    let closed = false
    let timer = 0
    async function poll() {
      const ticket = version.current
      try {
        if (document.visibilityState !== 'hidden') {
          const data = await invoke<Snapshot>('snapshot')
          if (!closed && version.current === ticket) {
            setView(data)
            setReady(true)
            setOffline(false)
          }
        }
      } catch {
        if (!closed && version.current === ticket) setOffline(true)
      } finally {
        if (!closed) timer = window.setTimeout(poll, document.hidden ? 500 : 40)
      }
    }
    void poll()
    return () => { closed = true; clearTimeout(timer) }
  }, [pollCycle])

  async function commit(save: boolean, recover = false) {
    if (!desktop || !ready || busy) return
    setBusy(true)
    setError('')
    version.current++
    try {
      const next = save
        ? await invoke<Snapshot>('save_settings', { settings: pending ?? view.settings, recover })
        : await invoke<Snapshot>('set_live', { live: !view.live })
      setOffline(false)
      setView(next)
      if (save) setPending(null)
      preferences.current?.close()
    } catch (err) {
      setError(String(err))
      // A pause can take effect even when saving the startup mode fails.
      // Read the actual mode without waiting on a pre-pause snapshot.
      setPollCycle(cycle => cycle + 1)
    } finally {
      version.current++
      setBusy(false)
    }
  }

  function update(settings: Settings) {
    if (!desktop) setView({ ...view, settings })
    else setPending(sameSettings(view.settings, settings) ? null : settings)
    setError('')
  }
  const problem = offline ? 'Cannot reach the desktop app.' : error || (view.recovery
    ? 'Saved settings unavailable. Using Preview.' : view.error)
  const status = !desktop ? 'Mouse demo' : offline ? 'Disconnected' : view.status
  const connected = desktop && !offline && view.status === 'Touchpad connected'
  const locked = busy || !ready || offline
  const settings = pending ?? view.settings
  const controls = { settings, update, locked }
  const tip = !desktop ? 'Drag either strip to test it.' : view.live ?
    'Swipes adjust Windows, even when minimized.' : 'Slide a finger along either edge to try it.'
  const hint = pending ? (view.live ? 'Live controls still use your saved settings.' :
    'Apply changes to try the new settings.') : tip

  return <main>
    <header>
      <h1>
        <img src={emblem} width="44" height="44" alt="" />Gliscor
      </h1>
      <span className={'status' + (connected ? ' connected' : '')}><i />{status}</span>
      {desktop && <div className="mode" role="group" aria-label="System controls">
        <button aria-pressed={!view.live} title="Preview gestures without changing Windows"
          disabled={locked} onClick={() => view.live && commit(false)}>Preview</button>
        <button aria-pressed={view.live} title="Use gestures to control Windows"
          disabled={locked || view.recovery || (!!pending && !view.live)}
          onClick={() => !view.live && commit(false)}>Live</button>
      </div>}
      {desktop && <button className="help" aria-label="Windows settings" disabled={locked}
        onClick={() => {
          setBeforeDialog(pending)
          setError('')
          preferences.current?.showModal()
        }}><Settings2 aria-hidden size={17} /></button>}
      <button className="help" aria-label="About Gliscor" title="How to use Gliscor"
        onClick={() => dialog.current?.showModal()}>?</button>
    </header>
    <div className="instrument">
      <Channel edge="left" view={view} {...controls} />
      <Surface view={pending ? { ...view, settings } : view} demo={!desktop} change={setView} />
      <Channel edge="right" view={view} {...controls} />
    </div>
    <Controls {...controls} />
    <footer>
      <div className={'note' + (problem ? ' error' : '')} role="status">
        {problem && <CircleAlert size={16} />}
        <span>{problem || hint}</span>
      </div>
      {view.recovery ? <button className="key apply" disabled={locked}
        onClick={() => {
          setBeforeDialog(pending)
          preferences.current?.showModal()
        }}>Recover settings</button> :
      pending ? <div className="buttons">
        <button className="text" disabled={busy} onClick={() => { setPending(null); setError('') }}>Discard</button>
        <button className="key apply" disabled={locked} onClick={() => commit(true)}>Apply changes</button>
      </div> : <button className="text" disabled={locked} onClick={() => update(defaults)}>
        <RotateCcw size={14} />Restore defaults
      </button>}
    </footer>
    {desktop && <Preferences dialog={preferences} {...controls} view={view} saving={busy}
      error={offline ? 'Cannot reach the desktop app.' : error}
      changed={!!pending} save={() => commit(true, view.recovery)}
      cancel={() => {
        setPending(beforeDialog)
        setError('')
        preferences.current?.close()
      }} />}
    <dialog ref={dialog} aria-labelledby="about-title">
      <div className="dialog-heading">
        <img src={emblem} width="36" height="36" alt="" />
        <h2 id="about-title">Using Gliscor</h2>
        <button className="help" aria-label="Close" onClick={() => dialog.current?.close()}><X size={16} /></button>
      </div>
      <p>Start with one finger inside an edge and slide up or down. A click or a second finger cancels the swipe until you lift. The pointer can still move.</p>
      <p><b>Preview</b> lets you try gestures without changing Windows. Choose <b>Live</b> to read and adjust the default audio output and your laptop display. A dash means Windows hasn’t reported a level.</p>
      <p>Minimize Gliscor to keep it running. Switch back to Preview from the tray, or close the window to quit. Windows settings can restore the previous mode at startup.</p>
      <details><summary>Open source notices</summary><pre>{notices}</pre></details>
    </dialog>
  </main>
}
createRoot(document.getElementById('root')!).render(<App />)
