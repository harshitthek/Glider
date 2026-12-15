import { useEffect, useRef, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { invoke, isTauri } from '@tauri-apps/api/core'
import { CircleAlert, Info, Power, X } from 'lucide-react'
import { initial, type Settings, type Snapshot } from './model'
import { Surface } from './surface'
import { Controls } from './controls'
import mark from './mark.svg'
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
  const version = useRef(0)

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
        if (!closed) setOffline(true)
      } finally {
        if (!closed) timer = window.setTimeout(poll, document.hidden ? 500 : 40)
      }
    }
    void poll()
    return () => { closed = true; clearTimeout(timer) }
  }, [])

  async function commit(save: boolean) {
    if (!desktop || !ready || busy) return
    setBusy(true)
    setError('')
    version.current++
    try {
      const next = save && pending
        ? await invoke<Snapshot>('save_settings', { settings: pending })
        : await invoke<Snapshot>('set_live', { live: !view.live })
      version.current++
      setView(next)
      if (save) setPending(null)
    } catch (err) {
      setError(String(err))
    } finally {
      setBusy(false)
    }
  }

  function update(settings: Settings) {
    if (!desktop) setView({ ...view, settings })
    else setPending(settings)
    setError('')
  }
  const problem = offline ? 'Cannot reach the desktop app.' : error || view.error
  const status = !desktop ? 'Interactive demo' : offline ? 'Disconnected' : view.status
  const connected = desktop && !offline && view.status === 'Touchpad connected'
  const detail = !desktop ? 'The browser demo only changes the meters here.' :
    pending ? 'Apply your changes to update the gesture controls.' :
    view.live ? 'Controls stay on while minimized. Close Glider to stop.' :
    'Your system volume and brightness stay unchanged.'
  return <main>
    <header>
      <div className="brand"><img src={mark} alt="" /><h1>Glider</h1></div>
      <span className={'status ' + (connected ? 'connected' : '')}><i />{status}</span>
      {desktop && <button className={'primary ' + (view.live ? 'on' : '')}
        disabled={busy || !ready || offline || (!!pending && !view.live)} onClick={() => commit(false)}>
        <Power size={16} />{view.live ? 'Pause controls' : 'Enable controls'}
      </button>}
      <button className="about" aria-label="About Glider" onClick={() => dialog.current?.showModal()}>
        <Info size={19} />
      </button>
    </header>
    <div className="workspace">
      <Surface view={pending ? { ...view, settings: pending } : view} demo={!desktop} change={setView} />
      <fieldset disabled={!ready || busy || offline}>
        <Controls settings={pending ?? view.settings} update={update} />
      </fieldset>
    </div>
    <footer>
      <div className={'note ' + (problem ? 'error' : '')} role="status">
        {problem ? <CircleAlert size={16} /> : <i className={view.live ? 'live' : ''} />}
        <b>{problem ? 'Notice' : view.live ? 'Live' : 'Preview'}</b>
        <span>{problem || detail}</span>
      </div>
      {pending && <div className="buttons">
        <button className="link" disabled={busy} onClick={() => { setPending(null); setError('') }}>Discard</button>
        <button className="primary" disabled={busy || offline} onClick={() => commit(true)}>Apply changes</button>
      </div>}
    </footer>
    <dialog ref={dialog} aria-labelledby="about-title">
      <div className="section-head"><h2 id="about-title">Glider 0.1.0</h2>
        <button className="about" aria-label="Close" onClick={() => dialog.current?.close()}><X size={19} /></button>
      </div>
      <p>Start with one finger in a colored strip. A second finger or a click cancels the gesture until you lift. Glider leaves normal pointer movement enabled.</p>
      <p>On Windows, the tray menu can pause controls or reopen the window. Your edge settings are saved locally. Live mode resets on each launch.</p>
      <details><summary>Open source notices</summary><pre>{notices}</pre></details>
    </dialog>
  </main>
}
createRoot(document.getElementById('root')!).render(<App />)
