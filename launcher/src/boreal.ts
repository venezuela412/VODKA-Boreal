import { invoke } from '@tauri-apps/api/core'
import { confirmAction } from './confirm'
import { state } from './state'
import { getLanguage } from './i18n'
import { decodeTier, move, padAction, recommended, tier, webPad } from './boreal-model'
import type { Direction, Limit, PadAction, Size } from './boreal-model'
import './boreal.css'

type Commands = {
  folder: () => Promise<boolean | undefined>
  apply: (preset: string) => Promise<boolean>
  play: () => Promise<void>
  action: (name: string) => Promise<void>
  changeLanguage: (lang: string) => Promise<void>
  advanced: (tab: string) => void
  check: () => Promise<void>
  install: () => Promise<void>
}

const paths = {
  folder: 'M2 7V5a1 1 0 0 1 1-1h6l3 3h9a1 1 0 0 1 1 1v11H2Zm0 3h20',
  update: 'M20 9a8 8 0 1 0-1 8M20 3v6h-6',
  settings: 'M3 6h5m4 0h9M3 18h10m4 0h4M10 4a2 2 0 1 0 .01 0M15 16a2 2 0 1 0 .01 0',
  pad: 'M5 6q7-2 14 0c2 2 5 13 1 13l-4-4H8l-4 4c-4 0-1-11 1-13M6 10h4M8 8v4m7-1h.1m2-2h.1',
  close: 'M6 6l12 12M6 18 18 6', min: 'M5 12h14', max: 'M5 5h14v14H5Z',
  play: 'M6 3l14 9-14 9Z', stop: 'M5 5h14v14H5Z', back: 'M19 12H5m7-7-7 7 7 7',
}
function icon(name: keyof typeof paths): string {
  return `<svg aria-hidden="true" viewBox="0 0 24 24" fill="${name === 'play' || name === 'stop' ? 'currentColor' : 'none'}" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="${paths[name]}"/></svg>`
}
function read(key: string) {
  try { return localStorage.getItem('boreal.' + key) } catch { return null }
}
function store(key: string, value: string) {
  try { localStorage.setItem('boreal.' + key, value) } catch { /* Session-only when storage is disabled. */ }
}

export function mountBoreal(commands: Commands) {
  if (state.boot.platform?.updateMode === 'manual') return
  const root = document.createElement('main')
  root.id = 'boreal'
  const original = document.querySelector<HTMLElement>('#app')!
  const back = document.createElement('button')
  back.id = 'boreal-back'
  back.type = 'button'
  back.hidden = true
  document.body.append(root, back)
  original.inert = true
  const button = (id: string, label = '', glyph?: keyof typeof paths) =>
    `<button type="button" data-b="${id}">${glyph ? icon(glyph) : ''}<span>${label}</span></button>`
  root.innerHTML = `
    <header data-tauri-drag-region>
      <div class="bo-word" data-tauri-drag-region><img src="/brand/boreal.svg" alt="">VODKA <b>Boreal</b></div>
      <div class="bo-space" data-tauri-drag-region></div>
      ${button('lang')}${button('advanced', '', 'settings')}${button('win-min','','min')}${button('win-max','','max')}${button('win-close','','close')}
    </header>
    <div class="bo-content">
      <section class="bo-hero">
        <div class="bo-eyebrow"><i></i><span id="bo-device"></span></div>
        <h1 id="bo-head"></h1>
        <p id="bo-info"></p>
        <div class="bo-actions">${button('main','','play')}${button('folder','','folder')}</div>
        <div class="bo-bar" hidden><div></div></div>
        <div id="bo-alert" role="status"></div>
      </section>
      <section class="bo-options">
        <div class="bo-option"><h2 id="bo-res"></h2><div class="bo-segment">${[720,1080,1200].map(n => button('size'+n,n+'p')).join('')}</div></div>
        <div class="bo-option"><h2 id="bo-rate"></h2><div class="bo-segment">${[45,60].map(n => button('fps'+n,String(n))).join('')}</div></div>
        <div class="bo-option"><h2 id="bo-profile"></h2>${button('auto')}</div>
      </section>
    </div>
    <footer>${button('updates','','update')}<div class="bo-space"></div>${button('logs')}<div id="bo-pad">${icon('pad')}<span></span></div></footer>
    <section class="bo-sheet" hidden>
      <h2 id="bo-sheet-head"></h2>
      <p id="bo-sheet-text" role="status"></p>
      ${button('automatic')}${button('install')}${button('check')}${button('back','','back')}
    </section>`
  const get = <E extends HTMLElement = HTMLElement>(q: string) => root.querySelector<E>(q)!
  const btn = (id: string) => get<HTMLButtonElement>(`[data-b="${id}"]`)
  const text = (e: HTMLElement, value: string) => { if (e.textContent !== value) e.textContent = value }
  const label = (id: string, value: string) => text(btn(id).querySelector('span')!, value)
  const bilingual = (es: string, en: string) => getLanguage() === 'es' ? es : en
  let working = false, recommendedSet = false, pad = false, sheet = false
  let approved = read('game') || ''
  let automatic = read('install') === 'yes'
  let triedAuto = false
  let autoPreset = read('manual') !== 'yes' && !state.config.launch.graphicsOverride
  let issue = '', checked = false, lastProgress = '', progressAt = Date.now()
  const focus = (id: string) => { btn(id).focus({preventScroll:true}) }
  const busy = () => working || state.starting || state.stopping || state.updateInstalling ||
    !!state.process?.active || !!state.setupBusy || state.runtimeBusy || !!state.modsBusy
  const valid = () => !!state.config.paths.gameDir && state.pathStates.gameDir.state === 'ok'
  const confirmed = () => valid() && approved === state.config.paths.gameDir
  const ready = () => state.ready && !state.coreMismatch && state.settingsLoaded && !!state.hardware
  function approve() {
    approved = state.config.paths.gameDir
    store('game', approved)
  }
  async function apply(id: string, automatic: boolean) {
    if (!await commands.apply(id)) {
      issue = state.notice?.text || bilingual('No se pudo guardar el perfil.', 'Could not save this preset.')
      return false
    }
    autoPreset = automatic
    store('manual', automatic ? 'no' : 'yes')
    return true
  }
  function showAdvanced(tab: string) {
    original.inert = false
    root.hidden = true
    back.hidden = false
    commands.advanced(tab)
    back.focus()
  }
  back.onclick = () => {
    original.inert = true
    back.hidden = true
    root.hidden = false
    if (state.hardware && (state.config.launch.graphicsOverride ||
        recommended(state.hardware) !== state.config.launch.graphicsPreset)) {
      autoPreset = false
      store('manual','yes')
    }
    draw()
    focus('main')
  }
  function showSheet(value: boolean) {
    sheet = value
    get('.bo-sheet').hidden = !value
    for (const selector of ['header','.bo-content','footer']) get(selector).inert = value
    draw()
    focus(value ? 'back' : 'updates')
  }
  function draw() {
    if (root.hidden) return
    const hw = state.hardware
    const job = state.process
    const cfg = state.config
    const running = !!job?.active
    if (running) triedAuto = true
    const preparing = running && job.kind === 'shaders'
    const missing = !valid()
    const pending = state.hardwarePending || state.pathStates.gameDir.detail === 'Checking…'
    const confirm = !missing && !confirmed()
    const blocked = busy()
    const selected = decodeTier(cfg.launch.graphicsPreset)
    const driver = hw?.amdDriverOk === false
    const update = state.updateInfo?.updateAvailable ? state.updateInfo.latestVersion : ''
    const v = 'v' + state.boot.appVersion
    const loading = state.starting || state.runtimeBusy || (state.runtimeAuto?.active && !running && !missing)
    const progress = state.updateInstalling ? state.updateProgress : loading ? state.runtimeProgress : null
    const done = progress?.bytes ?? job?.done, total = progress?.total ?? job?.total
    const measure = total && done != null && (preparing || progress) ? Math.min(1, done/total) : null
    if (lastProgress !== [running, job?.kind, done, total].join('/')) {
      lastProgress = [running, job?.kind, done, total].join('/')
      progressAt = Date.now()
    }
    const blockedPath = !missing && !pending && (!state.ready || (!hw && !state.hardwarePending))
    const detail = Object.values(state.pathStates).find(x => x.state === 'error')?.detail
    const status = state.updateInstalling ? bilingual('Actualizando','Updating')
      : preparing ? bilingual('Preparando shaders','Preparing shaders')
      : running ? bilingual('Juego en marcha','Game running')
      : pending ? bilingual('Detectando equipo','Detecting hardware')
      : missing ? bilingual('Elige tu juego','Choose your game')
      : confirm ? bilingual('Confirma la carpeta','Confirm game folder')
      : driver ? bilingual('Revisa el controlador','Check your driver')
      : blockedPath || state.coreMismatch ? bilingual('Revisa las rutas','Check your folders')
      : loading ? bilingual('Preparando el inicio','Getting ready')
      : bilingual('Listo para jugar','Ready to play')
    text(get('#bo-device'), hw?.gpu || 'AMD Radeon')
    text(get('#bo-head'),status)
    const path = cfg.paths.gameDir
    const desc = state.updateInstalling ? state.updateProgress?.message || v
      : preparing ? (measure != null ? done + ' / ' + total : job.message)
      : running ? job.message
      : missing ? bilingual('Selecciona la carpeta que contiene MicrosoftGame.config.', 'Select the folder containing MicrosoftGame.config.')
      : confirm ? path
      : driver ? 'AMD Adrenalin ' + hw?.minAmdDriver + '+'
      : blockedPath ? detail ?? bilingual('Comprueba las carpetas en Ajustes.', 'Check your folders in Settings.')
      : loading ? state.runtimeProgress?.message || bilingual('Comprobando componentes…','Checking components…')
      : selected && !cfg.launch.graphicsOverride ? 'Xbox Series X   ·   ' + (selected.size === 720 ? 'FSR 3.1' : 'TAA 1:1') + '   ·   ' + selected.limit + ' FPS'
      : bilingual('Ajustes personalizados','Custom settings')
    text(get('#bo-info'), desc)
    get('#bo-info').title = desc
    get('.bo-bar').hidden = measure == null
    if (measure != null) get('.bo-bar > div').style.width = measure*100+'%'
    const delayed = preparing && Date.now() - progressAt > 45000
    text(get('#bo-alert'), issue || (state.notice?.error ? state.notice.text : '') ||
      (delayed ? bilingual('Sin progreso desde hace 45 s. Puedes detener y revisar el registro.', 'No progress for 45 s. Stop and review the log.') :
      job?.failed && !running ? job.message : missing && path ? state.pathStates.gameDir.detail : ''))
    const main = btn('main')
    const symbol = running ? 'stop' : missing ? 'folder' : 'play'
    if (main.dataset.symbol !== symbol) {
      main.dataset.symbol = symbol
      main.querySelector('svg')!.outerHTML = icon(symbol)
    }
    label('main', running ? (preparing ? bilingual('Cancelar','Cancel') : bilingual('Detener','Stop'))
      : missing ? bilingual('Elegir carpeta','Choose folder') : confirm ? bilingual('Usar esta carpeta','Use this folder')
      : blockedPath || driver || state.coreMismatch ? bilingual('Revisar','Review') : bilingual('Jugar','Play'))
    main.disabled = running ? state.stopping || working : blocked || pending || (!missing && !confirm && !blockedPath && !driver && !state.coreMismatch && !ready())
    label('folder',bilingual('Cambiar carpeta','Change folder'))
    btn('folder').title = path
    btn('folder').hidden = missing || running
    btn('folder').disabled = blocked
    text(get('#bo-res'), bilingual('Resolución','Resolution'))
    text(get('#bo-rate'),bilingual('Límite de FPS','FPS cap'))
    text(get('#bo-profile'), bilingual('Perfil','Preset'))
    for (const n of [720,1080,1200,45,60]) {
      const b = btn((n > 60 ? 'size':'fps') + n)
      b.disabled = blocked || !hw || !state.settingsLoaded
      b.setAttribute('aria-pressed',String(!cfg.launch.graphicsOverride && n === (n > 60 ? selected?.size : selected?.limit)))
    }
    btn('auto').disabled = blocked || !hw || !state.settingsLoaded
    btn('auto').setAttribute('aria-pressed',String(autoPreset && !!hw && !cfg.launch.graphicsOverride && cfg.launch.graphicsPreset === recommended(hw)))
    label('auto',bilingual('Recomendado','Recommended'))
    label('lang',bilingual('EN','ES'))
    label('advanced',bilingual('Ajustes','Settings'))
    label('logs', bilingual('Registro','Logs'))
    label('updates',update ? bilingual('Actualizar a ','Update to ') + 'v' + update : v + '   ·   ' + bilingual('Actualizaciones','Updates'))
    btn('updates').classList.toggle('bo-highlight', !!update)
    text(get('#bo-pad span'),pad ? bilingual('Mando conectado','Controller connected') : bilingual('Sin mando','No controller'))
    get('#bo-pad').classList.toggle('bo-on', pad)
    for (const [id, title] of [['win-close',bilingual('Cerrar','Close')],['win-max',bilingual('Maximizar','Maximize')],['win-min',bilingual('Minimizar','Minimize')]]) btn(id).setAttribute('aria-label',title)
    for (const id of ['advanced','lang','updates','logs','win-close']) btn(id).disabled = state.updateInstalling || working
    text(back, bilingual('‹  Volver a Boreal','‹  Back to Boreal'))
    if (sheet) {
      text(get('#bo-sheet-head'),bilingual('Actualizaciones','Updates'))
      text(get('#bo-sheet-text'),issue || (state.updateInstalling ? state.updateProgress?.message || '…'
        : state.updateChecking ? bilingual('Buscando…','Checking…') : update ? v + '  →  v' + update
        : checked && state.updateInfo ? bilingual('Estás al día. ','Up to date. ')+v : 'VODKA Boreal  '+v))
      label('automatic',bilingual('Instalar al abrir','Install on startup')+'   ·   '+(automatic ? bilingual('Sí','On') : bilingual('No','Off')))
      btn('automatic').setAttribute('aria-pressed',String(automatic))
      label('check',bilingual('Buscar actualizaciones','Check for updates'))
      label('install',bilingual('Actualizar y reiniciar','Update and restart'))
      label('back', bilingual('Volver','Back'))
      btn('install').hidden = !update
      for (const id of ['check','automatic','install']) btn(id).disabled = blocked || state.updateChecking || !!state.runtimeAuto?.active
      btn('back').disabled = state.updateInstalling
    }
  }

  async function run(id: string) {
    if (working || state.updateInstalling) return
    issue = ''
    if (id === 'advanced' || id === 'logs') return showAdvanced(id === 'logs' ? 'Logs' : 'Settings')
    if (id === 'updates' || id === 'back') return showSheet(id === 'updates')
    if (id === 'automatic') {
      automatic = !automatic
      store('install',automatic ? 'yes' : 'no')
      triedAuto = true
      return draw()
    }
    working = true
    try {
      if (id.startsWith('win-')) await commands.action(id)
      else if (id === 'lang') await commands.changeLanguage(bilingual('en','es'))
      else if (id === 'check') {
        checked = true
        await commands.check()
        if (state.notice?.error) issue = state.notice.text
      } else if (id === 'install') {
        await commands.install()
        if (state.notice?.error) issue = state.notice.text
      } else if (id === 'main' && state.process?.active) {
        if (state.process.kind === 'shaders' || await confirmAction(bilingual('¿Detener el juego?', 'Stop the game?'),
          bilingual('Se perderá el progreso sin guardar.', 'Unsaved progress will be lost.'), bilingual('Detener', 'Stop'))) {
          await commands.action('stop-process')
        }
      }
      else if (id === 'folder' || (id === 'main' && !valid())) {
        if (await commands.folder() && valid()) approve()
      } else if (id === 'main') {
        if (!confirmed()) approve()
        else if (!ready() || state.hardware?.amdDriverOk === false) showAdvanced('System')
        else {
          triedAuto = true
          if (autoPreset && state.hardware && !state.boot.notice && !state.config.launch.graphicsOverride &&
              state.config.launch.graphicsPreset !== recommended(state.hardware) &&
              !await apply(recommended(state.hardware), true)) return
          await commands.play()
        }
      } else if (state.hardware) {
        const profile = decodeTier(state.config.launch.graphicsPreset) || decodeTier(recommended(state.hardware))!
        const size = id.startsWith('size') ? Number(id.slice(4)) as Size : profile.size
        const fps = id.startsWith('fps') ? Number(id.slice(3)) as Limit : profile.limit
        recommendedSet = true
        await apply(id === 'auto' ? recommended(state.hardware) : tier(size,fps),id === 'auto')
      }
    } catch (e) { issue = String(e) }
    finally { working = false; draw() }
  }
  root.addEventListener('click', event => {
    const target = (event.target as Element).closest<HTMLButtonElement>('button[data-b]')
    if (target && !target.disabled) void run(target.dataset.b!)
  })

  function tick() {
    if (root.hidden || document.hidden) return
    if (!recommendedSet && !busy() && state.settingsLoaded && state.hardware) {
      recommendedSet = true
      if (autoPreset && !state.boot.notice && !state.config.launch.graphicsOverride &&
          state.config.launch.graphicsPreset !== recommended(state.hardware)) void run('auto')
    }
    if (automatic && !triedAuto && !sheet && !busy() && !state.runtimeAuto?.active &&
      !state.updateChecking && state.updateInfo?.updateAvailable && !state.editingProfile &&
      !document.querySelector('dialog[open]') && recommendedSet && document.hasFocus()) {
      triedAuto = true
      void run('install')
    }
    draw()
  }
  draw()
  window.setInterval(tick, 300)

  function navigate(action: PadAction) {
    const modal = document.querySelector<HTMLDialogElement>('dialog[open]')
    if (root.hidden && !modal) {
      if (action === 'back' && !state.editingProfile && !busy()) back.click()
      return
    }
    const scope = modal ?? (sheet ? get('.bo-sheet') : root)
    const buttons = Array.from(scope.querySelectorAll<HTMLButtonElement>('button:not(:disabled)'))
      .filter(el => !el.hidden && el.getClientRects().length && !el.closest('[inert]'))
    if (modal) {
      // Modal dialogs are shown above an inert launcher.
      const current = buttons.find(el => el === document.activeElement)
      if (action === 'back') modal.close()
      else if (!current) buttons[0]?.focus()
      else if (action === 'accept') current.click()
      else if (action !== 'folder' && action !== 'options') move(buttons, current, action).focus()
      return
    }
    const current = buttons.find(el => el === document.activeElement)
    if (action === 'back') { if (sheet) btn('back').click(); else focus('main'); return }
    if (!sheet && (action === 'folder' || action === 'options')) {
      const b = btn(action === 'folder' ? (valid() ? 'folder' : 'main') : 'advanced')
      if (!b.hidden && !(action === 'folder' && state.process?.active)) b.click()
      return
    }
    if (!current) { focus(sheet ? 'back' : 'main'); return }
    if (action === 'accept') current.click()
    else if (action !== 'folder' && action !== 'options') move(buttons, current, action).focus()
  }
  window.addEventListener('keydown', e => {
    if (root.hidden || document.querySelector('dialog[open]')) return
    if (e.key.startsWith('Arrow') || e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') {
      e.stopImmediatePropagation()
      e.preventDefault()
      if (e.repeat && !e.key.startsWith('Arrow')) return
      navigate(e.key === 'Escape' ? 'back' : e.key.startsWith('Arrow') ? e.key.slice(5).toLowerCase() as Direction : 'accept')
    } else if (e.key !== 'Tab') e.stopPropagation()
  }, true)
  let last: PadAction | undefined, pollAt = 0, held = false
  async function poll() {
    if (!document.hasFocus() || document.hidden || (root.hidden && !pad)) {
      last = undefined
      held = true
      return
    }
    const gamepads = Array.from(navigator.getGamepads?.() || []).filter((p): p is Gamepad => !!p?.connected && p.mapping === 'standard')
    let input = gamepads.map(webPad).find(Boolean)
    const connected = pad
    pad = !!gamepads.length
    if (!pad) {
      const native = await invoke<[number,number,number] | null>('boreal_pad').catch(() => null)
      pad = !!native
      if (native) input = padAction(...native)
    }
    if (pad !== connected) {
      root.classList.toggle('bo-controller',pad)
      if (pad && !root.hidden && !document.querySelector('dialog[open]') &&
          !root.contains(document.activeElement) && !state.process?.active) focus(sheet ? 'back' : 'main')
    }
    if (!input) { last = undefined; held = false; return }
    if (held || (working && !document.querySelector('dialog[open]')) || !document.hasFocus()) return
    const now = performance.now()
    if (last !== input || (['left','right','up','down'].includes(input) && now >= pollAt)) {
      pollAt = now + (last === input ? 170 : 380)
      last = input
      navigate(input)
    }
  }
  async function nextPad() {
    try { await poll() } finally { window.setTimeout(nextPad, pad && document.hasFocus() ? 45 : 550) }
  }
  void nextPad()
}
