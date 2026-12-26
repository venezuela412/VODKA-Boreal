import { getLanguage } from './i18n'
import { state } from './state'
import { esc } from './ui'
import { decodeTier, estimatedRender, imageLabel, imageOptions, pixels, proposedProfile } from './boreal-model'

const copy = (es: string, en: string) => getLanguage() === 'es' ? es : en
const symbols = {
  Settings: 'M3 6h5m5 0h8M3 18h10m5 0h3M10.5 3.5a2.5 2.5 0 1 0 .01 0M15.5 15.5a2.5 2.5 0 1 0 .01 0',
  Mods: 'm12 2 9 5v10l-9 5-9-5V7zM3 7l9 5 9-5M12 12v10m-5-17 9 5',
  Saves: 'M3 6a2 2 0 0 1 2-2h10l6 6v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zM7 4v6h8V4M7 21v-7h10v7',
  System: 'M5 5h14v14H5zM9 9h6v6H9zM9 2v3m6-3v3M9 19v3m6-3v3M2 9h3m-3 6h3M19 9h3m-3 6h3',
  Logs: 'M4 3h16v18H4zM8 8h8M8 12h8M8 16h4',
} as const

// The desktop owns navigation. Page renderers still use the same event
// delegation on #app, including save recovery and runtime verification.
export function deskHeader() {
  const section = { Settings:copy('Ajustes','Settings'), Mods:'Mods', Saves:copy('Partidas','Saves'),
    System:copy('Sistema','System'), Logs:copy('Registro','Logs') }
  return `<header class="bo-headbar" data-tauri-drag-region>
    <div class="bo-return"></div>
    <nav class="bo-pages" aria-label="${copy('Menús de Boreal','Boreal menus')}">
      ${(Object.keys(symbols) as (keyof typeof symbols)[]).map(id => `<button type="button" data-tab="${id}" id="tab-${id}" aria-controls="pane">
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="${symbols[id]}"/></svg>${section[id]}
        ${id === 'System' ? '<span id="nav-badge-system" aria-hidden="true" hidden></span>' : ''}
      </button>`).join('')}
    </nav>
    <div class="bo-pad-guide"><kbd>LB</kbd><kbd>RB</kbd> ${copy('Menús','Pages')} <kbd>LT</kbd><kbd>RT</kbd> ${copy('Categorías','Categories')}</div>
    <div class="bo-drag" data-tauri-drag-region></div>
  </header>`
}

const memory = (bytes?: number | null) => bytes ? (bytes / (2 ** 30)).toLocaleString(getLanguage() === 'es' ? 'es-ES':'en-US',
  {maximumFractionDigits:1}) + ' GiB' : '—'

export function hardwarePanel() {
  const hw = state.hardware
  if (!hw) return ''
  const launch = state.config.launch
  const proposed = proposedProfile(hw)
  const selected = !launch.graphicsOverride && decodeTier(launch.graphicsPreset)
  const auto = launch.borealAuto === true && !launch.graphicsOverride
  const display = selected || proposed
  const options = selected ? imageOptions(launch,display.size,display.limit) : proposed.image
  const disabled = state.starting || state.stopping || state.process?.active || state.updateInstalling ||
    state.editingProfile || state.runtimeBusy || !state.settingsLoaded
  const value = (label:string, text:string) => `<div><dt>${label}</dt><dd>${esc(text)}</dd></div>`
  const texture = options.borealTextures === 'full' ? copy('Completas','Full') :
    options.borealTextures === '1 level down' ? copy('Medias','Medium') : copy('Ligeras','Light')
  const population = options.borealPopulation === '50%' ? '40–50 %' : options.borealPopulation === '75%' ? '60–75 %' :
    display.limit === 45 ? '20–40 %' : copy('12,5–25 %','12.5–25%')
  const panel = hw.displayWidth && hw.displayHeight ? hw.displayWidth+' × '+hw.displayHeight : ''
  const mode = auto ? copy('Automático','Automatic') : copy('Manual','Manual')
  return `<section class="bo-spec" aria-labelledby="bo-spec-title">
    <div class="bo-chip"><div><small>${copy('Perfil de juego','Game profile')} · ${mode}</small>
      <h2 id="bo-spec-title">${esc(hw.gpu || 'GPU')}</h2>
      <p>${esc(hw.cpu?.name || hw.os || '')}</p></div>
      <button class="btn" type="button" data-desk="auto" ${disabled?'disabled':''}>${auto ? copy('Volver a detectar','Detect again'):copy('Usar automático','Use automatic')}</button>
    </div>
    <div class="bo-measures">
      <span>${esc(panel)}${hw.displayHz ? ' · '+Number(hw.displayHz)+' Hz' : ''}</span>
      <span>RAM · ${memory(hw.ramBytes)}</span>
      <span>${hw.localBudgetBytes ? copy('Presupuesto DXGI','DXGI budget') : 'VRAM'} · ${memory(hw.localBudgetBytes || hw.vramBytes)}</span>
    </div>
    <h3>${selected ? copy('Ajustes de inicio','Launch settings') : copy('Sugerencia para este equipo','Suggested for this device')}</h3>
    <dl>
      ${value(copy('Salida','Output'),pixels(display.size))}
      ${value(copy('Límite','Cap'),display.limit+' FPS')}
      ${value(copy('Imagen','Image'),imageLabel(options,getLanguage()==='es'))}
      ${value(copy('Interna estimada','Est. render size'),estimatedRender(display.size,options.borealScaler))}
      ${value(copy('Texturas','Textures'),texture)}
      ${value(copy('Distancia','Draw distance'),options.borealDistance || (display.limit===45?'50%':'40%'))}
      ${value(copy('Peatones y tráfico','Pedestrians and traffic'),population)}
      ${value('Frame Generation',copy('Desactivado','Off'))}
    </dl>
    ${selected ? `<div class="bo-edits">
        <button class="btn" data-desk="image" ${disabled?'disabled':''}>${copy('Cambiar imagen','Change image')}</button>
        <button class="btn ghost" data-desk="resolution" ${disabled?'disabled':''}>${copy('Resolución','Resolution')}</button></div>` : ''}
  </section>`
}
