import { open } from '@tauri-apps/plugin-dialog'
import { invoke } from '@tauri-apps/api/core'
import { confirmAction } from './confirm'
import { saveConfig } from './persistence'
import { state } from './state'
import { getLanguage } from './i18n'
import { autoEnabled, proposedProfile, profileChanged, outputs, outputWidth, pixels, estimatedRender, nativeDetail, controllerPresence, handheldFsr4, imageLabel, imageOptions, recommendedImage, decodeTier, move, padAction, recommended, tier, webPad } from './boreal-model'
import type { Hardware } from './types'
import type { ImageOptions, Direction, Limit, PadAction, Size } from './boreal-model'
import { deskHeader } from './boreal-desk'
import './boreal.css'
import './boreal-desk.css'

type Commands = {
  folder: () => Promise<boolean | undefined>
  apply: (preset: string, profile: { image: ImageOptions, automatic: boolean, preparing?: boolean }) => Promise<boolean>
  play: (recording?: { directory: string, spanish: boolean }) => Promise<void>
  action: (name: string) => Promise<void>
  changeLanguage: (lang: string) => Promise<void>
  advanced: (tab: string) => void
  check: () => Promise<void>
  install: () => Promise<void>
}

const paths = {
  record: 'M12 3a9 9 0 1 1 0 18 9 9 0 1 1 0-18M12 9a3 3 0 1 1 0 6 3 3 0 1 1 0-6',
  copy: 'M9 9h11v12H9zM5 15H3V3h11v2',
  mods: 'M3 7l9-5 9 5-9 5zM3 7v10l9 5 9-5V7m-9 5v10M8 5l9 5',
  screen: 'M2 4H22V17H2ZM8 21H16M12 17V21',
  image: 'M3 4h18v16H3zM3 17l6-6 4 4 3-3 5 5M16 8h.1',
  chart: 'M3 4v16h18M6 15l4-5 4 3 6-7',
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
  document.body.append(root)
  original.inert = true
  original.classList.add('bo-workspace')
  document.documentElement.classList.add('bo-windows')
  const button = (id: string, label = '', glyph?: keyof typeof paths) =>
    `<button type="button" data-b="${id}">${glyph ? icon(glyph) : ''}<span>${label}</span></button>`
  root.innerHTML = `
    <header data-tauri-drag-region>
      <div class="bo-word" data-tauri-drag-region><img src="/brand/boreal.svg" alt="">VODKA <b>Boreal</b></div>
      <div class="bo-space" data-tauri-drag-region></div>
      ${button('lang')}${button('mods','Mods','mods')}${button('advanced', '', 'settings')}${button('win-min','','min')}${button('win-max','','max')}${button('win-close','','close')}
    </header>
    <div class="bo-content">
      <section class="bo-hero">
        <div class="bo-eyebrow"><i></i><span id="bo-device"></span></div>
        <h1 id="bo-head"></h1>
        <p id="bo-info"></p>
        <div class="bo-actions">${button('main','','play')}${button('record','','record')}${button('folder','','folder')}</div>
        <div class="bo-hints">${button('hud','','chart')}<span id="bo-guide"></span></div>
        <div class="bo-receipt" hidden>
          <div role="status"><strong id="bo-saved"></strong><small id="bo-file"></small></div>
          ${button('reveal','','folder')}${button('copy-report','','copy')}
        </div>
        <div class="bo-bar" hidden><div></div></div>
        <div id="bo-alert" role="status"></div>
      </section>
      <section class="bo-options">
        <div class="bo-option"><h2 id="bo-res"></h2>${button('resolution','','screen')}</div>
        <div class="bo-option"><h2 id="bo-rate"></h2><div class="bo-segment">${[45,50,60].map(n => button('fps'+n,String(n))).join('')}</div></div>
        <div class="bo-option bo-quality"><h2 id="bo-image"></h2>${button('image','','image')}</div>
        <div class="bo-option"><h2 id="bo-profile"></h2>${button('auto')}</div>
      </section>
    </div>
    <footer>${button('updates','','update')}${button('destination','','folder')}<div class="bo-space"></div>${button('logs')}<div id="bo-pad">${icon('pad')}<span></span></div></footer>
    <section class="bo-sheet bo-update" hidden>
      <h2 id="bo-sheet-head"></h2>
      <p id="bo-sheet-text" role="status"></p>
      ${button('automatic')}${button('install')}${button('check')}${button('back','','back')}
    </section>
    <section class="bo-sheet bo-picture" role="dialog" aria-modal="true" aria-labelledby="bo-picture-title" hidden>
      <h2 id="bo-picture-title"></h2>
      <div id="bo-size-picker" hidden>
        <div class="bo-modes">
          <h3>16∶9</h3><h3>16∶10</h3>
          ${outputs.slice(1).map(n => button('size'+n,pixels(n))).join('')}
          ${button('size720',pixels(720))}
        </div>
      </div>
      <div id="bo-detail-picker">
      <div class="bo-pick"><h3 id="bo-mode"></h3><div>${['taa','native','ultra quality','quality','balanced','performance'].map(v => button('mode-'+v)).join('')}</div></div>
      <div class="bo-pick"><h3 id="bo-provider"></h3><div>${button('fsr-auto','Auto')}${button('fsr-3.1','FSR 3.1')}${button('fsr-4','FSR 4 · Experimental')}</div></div>
      <div class="bo-pick"><h3 id="bo-textures"></h3><div>${button('texture-2')}${button('texture-1')}${button('texture-0')}</div></div>
      <div class="bo-pick"><h3 id="bo-distance"></h3><div>${button('distance-auto','Auto')}${button('distance-100','100%')}${button('distance-150','150%')}</div></div>
      <div class="bo-pick"><h3 id="bo-population"></h3><div role="group" aria-labelledby="bo-population">${button('population-auto','Auto')}${button('population-50','40–50 %')}${button('population-75','60–75 %')}</div></div>
      <div class="bo-tools">${button('wait')}${button('detail')}</div>
      </div>
      <div id="bo-preview"></div>
      <p id="bo-picture-note" role="status"></p>
      <div class="bo-end">${button('dismiss')}${button('save')}</div>
    </section>`
  const get = <E extends HTMLElement = HTMLElement>(q: string) => root.querySelector<E>(q)!
  const btn = (id: string) => get<HTMLButtonElement>(`[data-b="${id}"]`)
  const text = (e: HTMLElement, value: string) => { if (e.textContent !== value) e.textContent = value }
  const label = (id: string, value: string) => text(btn(id).querySelector('span')!, value)
  const bilingual = (es: string, en: string) => getLanguage() === 'es' ? es : en
  let working = false, recommendedSet = false, pad = false, sheet = false
  let picture = false, sizing = false
  let draftSize: Size = 1080
  let draft: ImageOptions
  const presence = controllerPresence()
  let approved = read('game') || ''
  let automatic = read('install') === 'yes'
  let captureDir = read('captureDir') || ''
  let copiedUntil = 0
  async function pickDestination() {
    const folder = await open({
      title: bilingual('Guardar informes de rendimiento', 'Save performance reports'),
      directory: true, multiple: false,
    })
    if (!folder || typeof folder !== 'string') return false
    captureDir = folder
    store('captureDir',folder)
    return true
  }
  let triedAuto = false
  const autoPreset = () => autoEnabled(state.config.launch, read('manual') === 'yes')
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
  async function apply(id: string, automatic: boolean, image: ImageOptions, preparing = false) {
    const saved = await commands.apply(id,{ image, automatic, preparing })
    if (!saved) {
      issue = state.notice?.text || bilingual('No se pudo guardar el perfil.', 'Could not save this preset.')
      return false
    }
    if (!preparing) state.runtimeAuto?.changed()
    store('manual', automatic ? 'no' : 'yes')
    return true
  }
  let returnTo = 'main'
  state.mountDesk = () => {
    const frame = original.querySelector<HTMLElement>('#app-frame')!
    // Transfer the live controls once per shell mount, including language
    // changes. Only Boreal's own header, pages and footer are navigable.
    const desk = document.createElement('section')
    desk.id = 'bo-desk'
    desk.innerHTML = deskHeader()
    const header = desk.querySelector('header')!
    header.querySelector('.bo-return')!.append(back)
    header.append(frame.querySelector('.win-controls')!)
    for (const item of ['#section-tabs','#canvas','.actionbar','#update-progress']) {
      const live = frame.querySelector(item)
      if (live) desk.append(live)
    }
    // Preserve the host ID for window state changes and delegated actions.
    frame.className = 'bo-host'
    frame.replaceChildren(desk)
    back.innerHTML = '<img src="/brand/boreal.svg" alt=""><span>' + bilingual('Inicio','Home') + '</span>'
    for (const button of desk.querySelectorAll<HTMLButtonElement>('.bo-pages [data-tab]')) {
      if (button.dataset.tab === state.tab) button.setAttribute('aria-current','page')
    }
    desk.addEventListener('click', event => {
      const control = (event.target as Element).closest<HTMLButtonElement>('[data-desk]')
      if (!control || control.disabled || back.disabled || busy()) return
      const action = control.dataset.desk!
      if (action === 'auto') {
        void run('auto')
      } else {
        back.click()
        if (!root.hidden) void run(action)
      }
    })
  }
  state.mountDesk()
  function showAdvanced(tab: string) {
    // Keep the originating shortcut as the return point for pad navigation.
    returnTo = tab === 'Mods' ? 'mods' : tab === 'Logs' ? 'logs' : 'advanced'
    original.inert = false
    root.hidden = true
    back.hidden = false
    document.documentElement.classList.add('bo-advanced')
    commands.advanced(tab)
    back.focus()
  }
  back.onclick = () => {
    original.inert = true
    back.hidden = true
    document.documentElement.classList.remove('bo-advanced')
    root.hidden = false
    draw()
    focus(returnTo)
  }
  function showSheet(value: boolean, image = false, sizes = false) {
    const origin = sizing ? 'resolution' : 'image'
    sizing = value && sizes
    sheet = value
    picture = value && image
    get('.bo-update').hidden = !value || picture
    get('.bo-picture').hidden = !picture
    for (const selector of ['header','.bo-content','footer']) get(selector).inert = value
    draw()
    focus(value ? (sizing ? 'size'+draftSize : image ? 'save' : 'back') : (image ? origin : 'updates'))
    if (picture) get('.bo-picture').scrollTop = 0
  }
  function nextImage(size: Size, fps: Limit, automatic = false): ImageOptions {
    const hw = state.hardware!
    const cfg = state.config.launch
    const base = decodeTier(cfg.graphicsPreset) || decodeTier(recommended(hw))!
    const current = imageOptions(cfg,base.size,base.limit)
    const previous = recommendedImage(hw,base.size,base.limit)
    const follows = (Object.keys(previous) as (keyof ImageOptions)[]).every(k => previous[k] === current[k])
    return automatic || autoPreset() || follows || !cfg.borealScaler ? recommendedImage(hw,size,fps) : current
  }
  function drawPicture() {
    text(get('#bo-picture-title'),sizing ? bilingual('Resolución de salida','Output resolution') : bilingual('Calidad de imagen','Image quality'))
    get('#bo-size-picker').hidden = !sizing
    get('#bo-detail-picker').hidden = sizing
    const w = state.hardware?.displayWidth, h = state.hardware?.displayHeight
    const render = estimatedRender(draftSize,draft.borealScaler)
    const panel = w && h ? '   ·   ' + bilingual('Pantalla ','Display ') + w + ' × ' + h : ''
    text(get('#bo-preview'),bilingual('Interna estimada ','Estimated render ') + render + ' → ' + pixels(draftSize) + panel)
    text(get('#bo-distance'),bilingual('Distancia de dibujado','Draw distance'))
    text(get('#bo-population'),bilingual('Peatones y tráfico','Pedestrians and traffic'))
    text(get('#bo-mode'),bilingual('Renderizado','Rendering'))
    text(get('#bo-provider'),bilingual('Versión de FSR','FSR version'))
    text(get('#bo-textures'),bilingual('Texturas','Textures'))
    const pick = (id: string, selected: boolean, value?: string) => {
      btn(id).setAttribute('aria-pressed',String(selected))
      btn(id).disabled = busy()
      if (value) label(id,value)
    }
    for (const size of outputs) pick('size'+size, size === draftSize)
    for (const val of ['auto','100','150']) pick('distance-'+val, (draft.borealDistance || 'auto') === (val === 'auto' ? val : val+'%'))
    const cap = decodeTier(state.config.launch.graphicsPreset)?.limit
    const base = cap === 45 ? '20–40 %' : bilingual('12,5–25 %','12.5–25 %')
    pick('population-auto', !draft.borealPopulation, 'Auto · ' + base)
    for (const n of ['50','75']) pick('population-'+n, draft.borealPopulation === n+'%')
    pick('detail',draft.borealDistance === '100%' && draft.borealScaler === 'native' && draft.borealTextures === 'full' && draft.borealWait,
      bilingual('Detalle nativo','Native detail'))
    for (const mode of ['taa','native','ultra quality','quality','balanced','performance']) {
      pick('mode-'+mode, draft.borealScaler === mode, imageLabel({...draft,borealFsr:'',borealScaler:mode},getLanguage() === 'es').replace('FSR · ','FSR '))
    }
    const supports4 = !!state.hardware && (handheldFsr4(state.hardware) || state.hardware.arch === 'rdna4')
    label('fsr-4', supports4 ? 'FSR 4' : 'FSR 4 · Experimental')
    for (const v of ['auto','3.1','4']) {
      const key = 'fsr-'+v
      pick(key, (draft.borealFsr || 'auto') === v && draft.borealScaler !== 'taa')
      btn(key).disabled ||= draft.borealScaler === 'taa'
    }
    pick('texture-2',draft.borealTextures === '2 levels down', bilingual('Ligeras  −2','Low  −2'))
    pick('texture-1',draft.borealTextures === '1 level down', bilingual('Medias  −1','Medium  −1'))
    pick('texture-0',draft.borealTextures === 'full', bilingual('Completas','Full'))
    pick('wait',draft.borealWait,bilingual('Esperar a la geometría','Wait for geometry') + '  ·  ' +
      (draft.borealWait ? bilingual('Sí','On') : bilingual('No','Off')))
    const note = draft.borealWait
      ? bilingual('Puede reducir la aparición tardía de objetos. Puede causar una pausa.', 'Reduces late objects. First-time compilation can pause a frame.')
      : bilingual('Menos esperas. Algunos objetos pueden aparecer tarde.', 'Less waiting. Some objects may appear late.')
    const caution = draft.borealFsr === '4' && draft.borealScaler !== 'taa'
      ? supports4
        ? bilingual('Comprueba FSR 4 en F10. Prueba 3.1 si baja el rendimiento.', 'Check FSR 4 in F10. Try 3.1 if performance drops.')
        : bilingual('FSR 4 puede ser más lento o fallar. Comprueba la versión activa con F10.', 'FSR 4 can run slower or fail. Check the active version with F10.')
      : draft.borealTextures === 'full' ? bilingual('Vigila la VRAM con F9.', 'Monitor VRAM with F9.')
      : bilingual('Generación de fotogramas desactivada.', 'Frame generation is off.')
    const down = !!w && !!h && (outputWidth[draftSize] > w || draftSize > h)
    const mismatch = !!w && !!h && outputWidth[draftSize]*h !== w*draftSize
    const aspect = mismatch ? bilingual(' Pueden aparecer bandas negras.', ' Black bars may appear.') : ''
    const cost = draftSize >= 2160 || draft.borealTextures === 'full' || draft.borealDistance === '150%'
    const warning = cost ? bilingual(' Mayor consumo de memoria. Si hay pausas, baja la resolución o las texturas.', ' Higher memory use. Lower resolution or textures if you see stutter.') : ''
    const output = down
      ? bilingual('La imagen se reducirá al tamaño de la pantalla.', 'The picture will be reduced to fit this display.')
      : imageLabel(draft,getLanguage() === 'es')
    const populationNote = draft.borealPopulation
      ? bilingual('Más tráfico exige más CPU. La densidad se ajusta si el ritmo baja de 45 FPS.', 'More traffic needs more CPU. Density adjusts if frame rate falls below 45 FPS.')
      : ''
    text(get('#bo-picture-note'),issue || (sizing ? output+aspect+warning : [note, cost ? warning.trim() : caution, populationNote].filter(Boolean).join(' ')))
    label('save',bilingual('Aplicar','Apply'))
    label('dismiss',bilingual('Cancelar','Cancel'))
    btn('save').disabled = busy()
    btn('dismiss').disabled = working
  }
  function draw() {
    if (root.hidden) return
    const hw = state.hardware
    const job = state.process
    const cfg = state.config
    const running = !!job?.active
    if (running) triedAuto = true
    const preparing = running && job.kind === 'shaders'
    const capturing = running && !!job.capture
    const saving = capturing && job?.message === 'Saving performance report'
    const receipt = !running ? job?.capture : undefined
    const missing = !valid()
    const pending = state.hardwarePending || state.pathStates.gameDir.detail === 'Checking…'
    const confirm = !missing && !confirmed()
    const blocked = busy()
    const selected = decodeTier(cfg.launch.graphicsPreset)
    const image = imageOptions(cfg.launch,selected?.size || 1080,selected?.limit || 45)
    const portable = selected && !cfg.launch.graphicsOverride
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
      : saving ? bilingual('Guardando informe','Saving report')
      : capturing ? bilingual('Grabando rendimiento','Recording performance')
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
      : saving ? bilingual('Creando el ZIP y el resumen…','Creating the ZIP and summary…')
      : capturing ? bilingual('El informe se guarda al cerrar el juego.', 'The report is saved when the game closes.')
      : running ? job.message
      : missing ? bilingual('Selecciona la carpeta que contiene MicrosoftGame.config.', 'Select the folder containing MicrosoftGame.config.')
      : confirm ? path
      : driver ? 'AMD Adrenalin ' + hw?.minAmdDriver + '+'
      : blockedPath ? detail ?? bilingual('Comprueba las carpetas en Ajustes.', 'Check your folders in Settings.')
      : loading ? state.runtimeProgress?.message || bilingual('Comprobando componentes…','Checking components…')
      : selected && !cfg.launch.graphicsOverride ? 'Xbox Series X   ·   ' + selected.size + 'p   ·   ' + bilingual('Sin FG','FG off') + '   ·   ' + selected.limit + ' FPS'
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
    if (saving) main.disabled = true
    label('record',bilingual('Grabar y jugar','Record & play'))
    btn('record').hidden = missing || confirm || running
    btn('record').disabled = main.disabled || !ready() || driver
    btn('record').title = bilingual('Graba datos de rendimiento sin vídeo ni audio.', 'Record performance data without video or audio.')
    label('destination',bilingual('Carpeta de informes','Report folder'))
    btn('destination').disabled = blocked
    btn('destination').title = bilingual('Elegir dónde guardar los informes','Choose where to save reports') + (captureDir ? ' · ' + captureDir : '')
    get('.bo-receipt').hidden = !receipt
    if (receipt) {
      get('.bo-receipt').classList.toggle('bo-partial',receipt.partial)
      text(get('#bo-saved'), !receipt.archive ? bilingual('Sin ZIP · Revisa los archivos','No ZIP · Check files')
        : receipt.partial ? bilingual('Informe parcial','Partial report') : bilingual('Informe guardado','Report saved'))
      const file = receipt.archive || receipt.directory
      text(get('#bo-file'),file.split(/[\\/]/).pop() || file)
      get('#bo-file').title = file
      label('reveal',bilingual('Abrir carpeta','Open folder'))
      label('copy-report',copiedUntil > Date.now() ? bilingual('Copiado','Copied') : bilingual('Copiar resumen','Copy summary'))
      btn('copy-report').disabled = !receipt.summary
    }
    label('folder',bilingual('Cambiar juego','Change game'))
    btn('folder').title = path
    btn('folder').hidden = missing || running
    btn('folder').disabled = blocked
    text(get('#bo-res'), bilingual('Resolución','Resolution'))
    text(get('#bo-rate'),bilingual('Límite de FPS','FPS cap'))
    text(get('#bo-image'),bilingual('Imagen','Image'))
    label('image',portable ? imageLabel(image,getLanguage() === 'es') : bilingual('Personalizada','Custom'))
    btn('image').disabled = !hw || blocked || !state.settingsLoaded
    label('hud',bilingual('FPS al iniciar · ','FPS at launch · ') + (cfg.launch.perfOverlay ? bilingual('Sí','On') : bilingual('No','Off')))
    btn('hud').disabled = blocked
    btn('hud').setAttribute('aria-pressed',String(!!cfg.launch.perfOverlay))
    btn('hud').title = bilingual('Mostrar los FPS al iniciar','Show FPS on launch')
    text(get('#bo-guide'),bilingual('FPS   F9 o View + R3      /      Ajustes   F10 o View + Menu',
      'FPS   F9 or View + R3      /      Settings   F10 or View + Menu'))
    text(get('#bo-profile'), bilingual('Perfil','Preset'))
    label('resolution', portable ? pixels(selected.size) : bilingual('Personalizada','Custom'))
    btn('resolution').disabled = blocked || !hw || !state.settingsLoaded
    for (const n of [45,50,60]) {
      const b = btn('fps'+n)
      b.disabled = blocked || !hw || !state.settingsLoaded
      b.setAttribute('aria-pressed',String(!cfg.launch.graphicsOverride && n === selected?.limit))
    }
    btn('auto').disabled = blocked || !hw || !state.settingsLoaded
    btn('auto').setAttribute('aria-pressed',String(autoPreset() && !!hw && !cfg.launch.graphicsOverride && cfg.launch.graphicsPreset === recommended(hw)))
    label('auto',autoPreset() ? bilingual('Automático','Automatic') : bilingual('Usar automático','Use automatic'))
    label('lang',bilingual('EN','ES'))
    label('advanced',bilingual('Ajustes','Settings'))
    label('logs', bilingual('Registro','Logs'))
    label('updates',update ? bilingual('Actualizar a ','Update to ') + 'v' + update : v + '   ·   ' + bilingual('Actualizaciones','Updates'))
    btn('updates').classList.toggle('bo-highlight', !!update)
    text(get('#bo-pad span'),pad ? bilingual('Mando conectado','Controller connected') : bilingual('Sin mando','No controller'))
    get('#bo-pad').classList.toggle('bo-on', pad)
    for (const [id, title] of [['win-close',bilingual('Cerrar','Close')],['win-max',bilingual('Maximizar','Maximize')],['win-min',bilingual('Minimizar','Minimize')]]) btn(id).setAttribute('aria-label',title)
    for (const id of ['advanced','mods','lang','updates','logs','win-close']) btn(id).disabled = state.updateInstalling || working

    if (picture) return drawPicture()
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
    if (id === 'mods') return showAdvanced('Mods')
    if (id === 'dismiss') return showSheet(false,true)
    if (id === 'image' || id === 'resolution') {
      const profile = decodeTier(state.config.launch.graphicsPreset)
      if (!profile || state.config.launch.graphicsOverride) return showAdvanced('Settings')
      draftSize = profile.size
      draft = imageOptions(state.config.launch,profile.size,profile.limit)
      return showSheet(true,true,id === 'resolution')
    }
    if (picture && id !== 'save') {
      if (id.startsWith('size') && state.hardware) {
        const size = outputs.find(n => 'size'+n === id)
        if (!size) return
        draftSize = size
        draft = nextImage(size,decodeTier(state.config.launch.graphicsPreset)!.limit)
      }
      if (id === 'detail') draft = nativeDetail(draft)
      if (id.startsWith('distance-')) draft.borealDistance = id === 'distance-auto' ? '' : id.slice(9)+'%'
      if (id.startsWith('population-')) draft.borealPopulation = id === 'population-auto' ? '' : id.slice(11)+'%'
      if (id.startsWith('mode-')) draft.borealScaler = id.slice(5)
      if (id.startsWith('fsr-')) draft.borealFsr = id === 'fsr-auto' ? '' : id.slice(4)
      if (id.startsWith('texture-')) draft.borealTextures = ['full','1 level down','2 levels down'][Number(id.slice(8))]
      if (id === 'wait') draft.borealWait = !draft.borealWait
      return drawPicture()
    }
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
      if (id === 'destination') {
        await pickDestination()
      } else if (id === 'reveal' || id === 'copy-report') {
        const receipt = state.process?.capture
        if (!receipt || state.process?.active) return
        if (id === 'reveal') await invoke('open_folder', { path: receipt.directory })
        else {
          await navigator.clipboard.writeText(receipt.summary)
          copiedUntil = Date.now()+1800
        }
      } else if (id === 'save') {
        const profile = decodeTier(state.config.launch.graphicsPreset)
        if (profile && await apply(tier(draftSize,profile.limit), false, draft)) showSheet(false,true)
      } else if (id === 'hud') {
        const before = state.config.launch.perfOverlay
        state.config.launch.perfOverlay = !before
        try { await saveConfig() }
        catch (error) { state.config.launch.perfOverlay = before; throw error }
      } else if (id.startsWith('win-')) await commands.action(id)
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
      } else if (id === 'main' || id === 'record') {
        if (!confirmed()) approve()
        else if (!ready() || state.hardware?.amdDriverOk === false) showAdvanced('System')
        else {
          if (id === 'record' && !captureDir && !await pickDestination()) return
          copiedUntil = 0
          triedAuto = true
          await commands.play(id === 'record' ? { directory: captureDir, spanish: getLanguage() === 'es' } : undefined)
        }
      } else if (state.hardware) {
        if (id === 'auto' && root.hidden) {
          const fresh = await invoke<Hardware>('hardware_info')
          if (fresh) state.hardware = fresh
        }
        const profile = decodeTier(state.config.launch.graphicsPreset) || decodeTier(recommended(state.hardware))!
        const size = profile.size
        const fps = id.startsWith('fps') ? Number(id.slice(3)) as Limit : profile.limit
        recommendedSet = true
        const next = id === 'auto' ? recommended(state.hardware) : tier(size,fps)
        const target = decodeTier(next)!
        await apply(next,id === 'auto',nextImage(target.size,target.limit,id === 'auto'))
      }
    } catch (e) { issue = String(e) }
    finally { working = false; draw() }
  }
  root.addEventListener('click', event => {
    const target = (event.target as Element).closest<HTMLButtonElement>('button[data-b]')
    if (target && !target.disabled) void run(target.dataset.b!)
  })

  function needsRecommendation() {
    return autoPreset() && !!state.hardware && !state.boot.notice &&
      profileChanged(state.hardware,state.config.launch)
  }
  state.prepareBoreal = async () => {
    if (!autoPreset() || state.boot.notice) return true
    try {
      const current = await invoke<Hardware>('hardware_info')
      if (current) state.hardware = current
    } catch {
      // A transient read failure can use the current session's startup snapshot.
    }
    const hw = state.hardware
    if (!hw) return false
    if (hw.amdDriverOk === false) {
      issue = bilingual('Actualiza AMD Adrenalin.', 'Update AMD Adrenalin.')
      return false
    }
    if (!needsRecommendation()) return true
    const { id, image } = proposedProfile(hw)
    return apply(id,true,image,true)
  }
  function tick() {
    if (root.hidden || document.hidden) return
    if (!recommendedSet && !busy() && !sheet && state.settingsLoaded && state.hardware) {
      recommendedSet = true
      if (needsRecommendation()) void run('auto')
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
      if (action === 'back') {
        const pop = original.querySelector<HTMLElement>(':popover-open')
        if (pop) pop.hidePopover()
        else if (state.paletteOpen) original.querySelector<HTMLButtonElement>('[data-action="close-palette"]')?.click()
        else if (!state.editingProfile && !working && !state.updateInstalling) back.click()
        return
      }
      const controls = [...original.querySelectorAll<HTMLElement>('button:enabled,input:enabled,select:enabled,summary,[role="switch"]')]
        .filter(el => el.getClientRects().length && !el.closest('[inert]') && getComputedStyle(el).visibility !== 'hidden')
      const current = controls.find(el => el === document.activeElement)
      if (!current) back.focus()
      else if (action === 'accept') current.click()
      else if (action !== 'folder' && action !== 'options') {
        if (current instanceof HTMLSelectElement && (action === 'left' || action === 'right')) {
          const index = current.selectedIndex + (action === 'left' ? -1 : 1)
          if (current.options[index] && !current.options[index].disabled) {
            current.selectedIndex = index
            current.dispatchEvent(new Event('change', {bubbles:true}))
          }
        } else {
          const next = move(controls,current,action)
          next.focus({preventScroll:true})
          next.scrollIntoView({block:'nearest',inline:'nearest'})
        }
      }
      return
    }
    const scope = modal ?? (sheet ? get(picture ? '.bo-picture' : '.bo-update') : root)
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
    if (action === 'back') { if (sheet) btn(picture ? 'dismiss' : 'back').click(); else focus('main'); return }
    if (!sheet && (action === 'folder' || action === 'options')) {
      const b = btn(action === 'folder' ? (valid() ? 'folder' : 'main') : 'advanced')
      if (!b.hidden && !(action === 'folder' && state.process?.active)) b.click()
      return
    }
    if (!current) { focus(sheet ? (picture ? 'save' : 'back') : 'main'); return }
    if (action === 'accept') current.click()
    else if (action !== 'folder' && action !== 'options') move(buttons, current, action).focus()
  }
  window.addEventListener('keydown', e => {
    if (document.querySelector('dialog[open]')) return
    if (root.hidden) {
      const editing = (e.target as Element)?.closest?.('input,textarea,select,[contenteditable=true]')
      const overlay = state.paletteOpen || state.capturingBind || original.querySelector(':popover-open')
      if ((e.key === 'F10' || (e.key === 'Escape' && !editing && !overlay)) && !state.editingProfile && !working && !state.updateInstalling) {
        e.preventDefault()
        e.stopImmediatePropagation()
        if (!e.repeat) back.click()
      } else if (!editing && !overlay && e.key.startsWith('Arrow') && (e.target as Element)?.closest?.('.bo-headbar')) {
        e.stopImmediatePropagation()
        e.preventDefault()
        navigate(e.key.slice(5).toLowerCase() as Direction)
      }
      return
    }
    if (!sheet && (e.key === 'F9' || e.key === 'F10' || (e.ctrlKey && e.code === 'KeyM'))) {
      e.stopImmediatePropagation()
      e.preventDefault()
      if (!e.repeat) btn(e.key === 'F9' ? 'hud' : e.key === 'F10' ? 'advanced' : 'mods').click()
      return
    }
    if (e.key.startsWith('Arrow') || e.key === 'Escape' || e.key === 'Enter' || e.key === ' ') {
      e.stopImmediatePropagation()
      e.preventDefault()
      if (e.repeat && !e.key.startsWith('Arrow')) return
      navigate(e.key === 'Escape' ? 'back' : e.key.startsWith('Arrow') ? e.key.slice(5).toLowerCase() as Direction : 'accept')
    } else if (e.key !== 'Tab') e.stopPropagation()
  }, true)
  let last: PadAction | undefined, pollAt = 0, held = false
  async function poll() {
    if (!document.hasFocus() || document.hidden) {
      last = undefined
      held = true
      return
    }
    let gamepads: Gamepad[] = []
    try {
      gamepads = Array.from(navigator.getGamepads?.() || []).filter((p): p is Gamepad => !!p?.connected && p.mapping === 'standard')
    } catch { /* Restricted WebViews may deny the Gamepad API. Use XInput. */ }
    let input = gamepads.map(webPad).find(Boolean)
    const connected = pad
    let detected = !!gamepads.length
    if (!detected) {
      const native = await invoke<[number,number,number] | null>('boreal_pad').catch(() => null)
      detected = !!native
      if (native) input = padAction(...native)
    }
    pad = presence(detected,performance.now())
    if (pad !== connected) {
      root.classList.toggle('bo-controller',pad)
      if (pad && !root.hidden && !document.querySelector('dialog[open]') &&
          !root.contains(document.activeElement) && !state.process?.active) focus(sheet ? (picture ? 'save' : 'back') : 'main')
    }
    if (!document.hasFocus() || document.hidden) { last = undefined; held = true; return }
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
