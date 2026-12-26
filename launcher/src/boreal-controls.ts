import { getLanguage, t } from './i18n'
import { move } from './boreal-model'
import type { Direction, PadAction } from './boreal-model'
import { state } from './state'
import { commitCapturedKey } from './pages/keybinds'
import { showRow, stepRow } from './pages/settings/selector'
import { esc } from './ui'

const copy = (es: string, en: string) => getLanguage() === 'es' ? es : en
const one = (selector: string, scope: ParentNode = document) => scope.querySelector<HTMLElement>(selector)
const all = (selector: string, scope: ParentNode = document) => [...scope.querySelectorAll<HTMLElement>(selector)]
const visible = (el: HTMLElement) => el.getClientRects().length > 0 && !el.closest('[inert],[hidden]') &&
  !el.matches(':disabled,[aria-disabled=true]') && getComputedStyle(el).visibility !== 'hidden'

function reveal(el?: HTMLElement | null) {
  if (!el) return
  el.focus({preventScroll:true})
  el.scrollIntoView({block:'nearest',inline:'nearest'})
}

function sheet(title: string, content: string, className = '') {
  const panel = document.createElement('dialog')
  panel.className = 'bo-dialog ' + className
  panel.setAttribute('aria-label',title)
  panel.innerHTML = `<header><h2>${esc(title)}</h2>
    <button type="button" class="bo-cancel"><kbd>B</kbd> ${esc(t('Back'))}</button></header>${content}`
  one('.bo-cancel',panel)!.onclick = () => panel.close()
  panel.addEventListener('close', () => panel.remove(), {once:true})
  // showModal closes unrelated popovers. Keep a profile picker or keyboard
  // inside the open profile menu so Back returns to the same field.
  const owner = one('#settings-profile-bar:popover-open') ?? document.body
  owner.append(panel)
  panel.addEventListener('click', event => event.stopPropagation())
  panel.showModal()
  return panel
}

function titleOf(input: HTMLInputElement | HTMLSelectElement) {
  return input.getAttribute('aria-label') || input.labels?.[0]?.textContent?.trim() ||
    input.closest('.setting-row')?.querySelector('.setting-label')?.textContent?.trim() ||
    input.getAttribute('placeholder') || input.id || t('Settings')
}

function returnTo(input: HTMLElement, rowId?: string) {
  const fresh = input.isConnected ? input : document.getElementById(input.id)
  const target = fresh?.closest('.picker')?.querySelector<HTMLElement>('.bo-value') ?? fresh ??
    (rowId ? document.getElementById(rowId) : null)
  if (target && visible(target)) reveal(target)
}

function choose(list: HTMLSelectElement) {
  if (list.disabled || list.multiple || !list.isConnected) return
  const options = [...list.options]
  const row = list.closest('.setting-row')?.id
  const panel = sheet(titleOf(list), `<div class="bo-options">${options.map((opt,i) =>
    `<button type="button" data-index="${i}" aria-pressed="${opt.selected}" ${opt.matches(':disabled')?'disabled':''}>
      <span>${esc(opt.label)}</span>${opt.selected?'<b aria-hidden="true">✓</b>':''}</button>`).join('')}</div>`)
  panel.onclick = event => {
    const button = (event.target as Element).closest<HTMLButtonElement>('[data-index]')
    if (!button || button.disabled) return
    const index = Number(button.dataset.index)
    panel.close()
    // A runtime refresh may have replaced the row while the list was open.
    if (list.isConnected && !list.disabled && list.options[index] === options[index] && !options[index].matches(':disabled') && index !== list.selectedIndex) {
      list.selectedIndex = index
      list.dispatchEvent(new Event('change',{bubbles:true}))
    }
    if (list.id === 'settings-profile' && one('#new-profile:not([hidden])')) reveal(one('#profile-name'))
    else returnTo(list,row)
  }
  reveal(one('[aria-pressed=true]:enabled',panel) || one('[data-index]:enabled',panel))
}

function help(row?: HTMLElement | null) {
  if (row) showRow(row)
  const info = one('#row-info')
  if (!info) return
  const panel = sheet(info.querySelector('h2')?.textContent || t('Settings'), '<div class="bo-description"></div>')
  const card = one('.bo-description',panel)!
  for (const node of info.children) {
    if (node.matches('h2,button')) continue
    const block = node.cloneNode(true) as HTMLElement
    block.querySelectorAll('button,[id]').forEach(n => n.remove())
    card.append(block)
  }
  if (!card.textContent?.trim()) card.textContent = row?.querySelector('.setting-desc')?.textContent || t('Default')
  const reset = info.querySelector<HTMLButtonElement>('[data-row-reset]:not([hidden])')
  if (reset && row) {
    const button = document.createElement('button')
    button.textContent = reset.textContent
    button.onclick = () => {
      panel.close()
      if (!row.isConnected) return
      showRow(row)
      one('#row-info [data-row-reset]')?.click()
    }
    card.append(button)
  }
}

function groups() {
  const headings = all('#settings-content :is(.adv-section-title, .settings-group > h2, .kb-group-title, .bo-spec h2)')
    .filter(el => visible(el) && el.textContent?.trim())
  if (!headings.length) { reveal(one('#setting-search')); return }
  const panel = sheet(copy('Ir a un grupo','Jump to group'), `<div class="bo-options">${headings.map((h,i) =>
    `<button type="button" data-group="${i}">${esc(h.textContent!.trim())}</button>`).join('')}</div>`)
  panel.onclick = event => {
    const button = (event.target as Element).closest<HTMLElement>('[data-group]')
    if (!button) return
    panel.close()
    const heading = headings[Number(button.dataset.group)]
    if (!heading?.isConnected) return
    const section = heading.closest('.adv-section,.settings-group,.kb-group,.bo-spec') ?? heading.parentElement!
    const first = one('.setting-row,button:enabled,summary',section)
    const target = first?.matches('.setting-row') ? selectable(first)[0] ?? first : first ?? heading
    if (target === heading) target.tabIndex = -1
    target.focus({preventScroll:true})
    heading.scrollIntoView({block:'start'})
  }
  reveal(one('[data-group]',panel))
}

// Keep the real field unchanged until Apply, so cancelling never writes a
// half-typed value into the launcher profile or the settings file.
function edit(input: HTMLInputElement) {
  if (input.disabled || input.readOnly) return
  const number = input.type === 'number'
  const color = input.type === 'color'
  const rowId = input.closest('.setting-row')?.id
  const bounds = [input.min && 'Min ' + input.min,input.max && 'Max ' + input.max].filter(Boolean).join('   ·   ')
  const panel = sheet(titleOf(input), `<div class="bo-entry">
    <input type="text" inputmode="none" autocomplete="off" spellcheck="false" aria-label="${esc(titleOf(input))}">
    <button type="button" data-edit="erase" aria-label="${copy('Borrar','Backspace')}">⌫</button>
    <button type="button" data-edit="apply">${esc(t('Apply'))}</button></div>
    <p role="status">${esc(bounds)}</p><div class="bo-keys"></div>`,number?'bo-numeric':'bo-text')
  const text = panel.querySelector('input')!
  // Open the draft uncommitted. X erases, Y applies, B discards it.
  one('[data-edit=erase]',panel)!.title = 'X'
  one('[data-edit=apply]',panel)!.title = 'Y'
  text.value = input.value
  text.placeholder = input.placeholder
  if (input.maxLength > 0) text.maxLength = input.maxLength
  const keys = one('.bo-keys',panel)!
  let shift = false
  const fill = () => {
    const chars = number ? '789456123-0.' : color ? '0123456789ABCDEF#' :
      '1234567890' + (shift ? 'QWERTYUIOPASDFGHJKLÑZXCVBNM' : 'qwertyuiopasdfghjklñzxcvbnm') + '_-.:/\\+@#=,()[]'
    keys.innerHTML = [...chars].map(k => `<button type="button" data-char="${esc(k)}">${esc(k)}</button>`).join('') +
      (number || color ? '' : `<button data-edit="shift" aria-pressed="${shift}">⇧</button><button data-char=" " class="bo-space-key">${copy('Espacio','Space')}</button>`) +
      `<button data-edit="clear">${copy('Vaciar','Clear')}</button>`
  }
  fill()
  function apply() {
    const value = number ? text.value.replace(',','.') : text.value
    const check = input.cloneNode() as HTMLInputElement
    check.value = value
    const invalid = (number && value !== '' && !check.value) || (color && !/^#[a-fA-F0-9]{6}$/.test(value))
    if (invalid || !check.validity.valid) {
      one('[role=status]',panel)!.textContent = check.validationMessage || copy('Revisa el valor','Check the value')
      return
    }
    panel.close()
    if (!input.isConnected || input.disabled || input.readOnly) return
    if (check.value !== input.value) {
      input.value = check.value
      input.dispatchEvent(new Event('input',{bubbles:true}))
      if (input.isConnected) input.dispatchEvent(new Event('change',{bubbles:true}))
    }
    returnTo(input,rowId)
  }
  panel.onclick = event => {
    const btn = (event.target as Element).closest<HTMLButtonElement>('button')
    if (!btn) return
    const {edit, char} = btn.dataset
    if (edit === 'apply') { apply(); return }
    if (edit === 'shift') { shift = !shift; fill(); reveal(one('[data-edit=shift]',panel)); return }
    if (edit === 'clear') text.value = ''
    const a = text.selectionStart!, b = text.selectionEnd!
    if (edit === 'erase') {
      const previous = [...text.value.slice(0,a)].at(-1)?.length ?? 0
      text.setRangeText('',a === b ? a-previous : a,b,'end')
    }
    if (char != null && (text.maxLength < 0 || text.value.length - (b-a) < text.maxLength)) text.setRangeText(char,a,b,'end')
    text.scrollLeft = text.scrollWidth
  }
  text.onkeydown = event => { if (event.key === 'Enter' && !event.isComposing) { event.preventDefault(); apply() } }
  text.select()
  reveal(one('[data-char]',panel))
}

function bindKey() {
  if (!state.capturingBind) return
  const codes = ['Space','Shift','Ctrl','Alt','Enter','Esc','Tab','Backspace','Up','Down','Left','Right',
    ...'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789',...Array.from({length:12},(_,i)=>'F'+(i+1)),
    'Mouse1','Mouse2','Mouse3','Mouse4','Mouse5','Home','End','Insert','Delete','PageUp','PageDown']
  const panel = sheet(copy('Asignar tecla','Assign key'), `<div class="bo-bind">${codes.map(code =>
    `<button data-code="${code}">${code}</button>`).join('')}</div>`)
  panel.onclick = event => {
    const key = (event.target as HTMLElement).dataset.code
    if (key && state.capturingBind) { panel.close(); commitCapturedKey(key) }
  }
  panel.addEventListener('close',()=> { if (state.capturingBind) one('[data-kb-cancel]')?.click() })
  reveal(one('[data-code]',panel))
}

function selectable(scope: HTMLElement) {
  return all('button, input, select, textarea, summary, a[href], [role=switch], .setting-row[tabindex]',scope)
    .filter(el => visible(el) && !el.matches('.step, .picker select, .revert-btn') &&
      (!el.matches('.setting-row') || !all('input,button:not(.revert-btn),select',el).some(visible)))
}

function editRow(el: HTMLElement, dir: number) {
  const row = el.closest<HTMLElement>('.setting-row')
  if (row && (el.matches('.bo-value, input[type=range], input[type=checkbox]') || el === row)) {
    if (!row.querySelector('.picker,.switch,input[type=range]')) return false
    stepRow(row,dir)
    returnTo(el,row.id)
    return true
  }
  if (el instanceof HTMLInputElement && el.type === 'range') {
    el.stepUp(dir)
    el.dispatchEvent(new Event('input',{bubbles:true}))
    el.dispatchEvent(new Event('change',{bubbles:true}))
    return true
  }
  return false
}

function cycle(selector: string, step: number) {
  const tabs = all(selector).filter(visible)
  if (!tabs.length) return
  const index = tabs.findIndex(el=>el.matches('[aria-current=page],[aria-selected=true]'))
  const next = tabs[(index+step+tabs.length)%tabs.length]
  next.click()
  reveal(document.getElementById(next.id))
}

export function padDesk(host: HTMLElement, action: PadAction, back: HTMLButtonElement, modal: HTMLDialogElement|null, busy: boolean) {
  const pop = host.querySelector<HTMLElement>(':popover-open')
  const drawer = state.paletteOpen ? one('#palette-drawer') : null
  const scope = modal ?? pop ?? drawer ?? host
  const current = document.activeElement instanceof HTMLElement && scope.contains(document.activeElement) ? document.activeElement : null
  if (action === 'back') {
    if (modal) modal.close()
    else if (state.capturingBind) one('[data-kb-cancel]')?.click()
    else if (pop) pop.hidePopover()
    else if (drawer) one('[data-action="close-palette"]',drawer)?.click()
    else if (one('#breadcrumb .back')) one('#breadcrumb .back')?.click()
    else if (!state.editingProfile && !busy) back.click()
    return
  }
  if (scope === host) {
    if (state.capturingBind) { if (action === 'accept') bindKey(); return }
    if (action === 'prev' || action === 'next') { cycle('.bo-pages button',action==='prev'?-1:1); return }
    if (action === 'prevCategory' || action === 'nextCategory') { cycle('.tab-track [data-settings-tab]',action==='prevCategory'?-1:1); return }
    if (action === 'options' && state.tab === 'Settings') { groups(); return }
    const row = current?.closest<HTMLElement>('.setting-row') || one('#settings-content .setting-row.focused')
    if (action === 'folder' && state.tab === 'Settings') { help(row); return }
  }
  if (modal?.classList.contains('bo-dialog') && action === 'options') { one('[data-edit=apply]',modal)?.click(); return }
  if (modal?.classList.contains('bo-dialog') && action === 'folder') { one('[data-edit=erase]',modal)?.click(); return }
  const controls = selectable(scope)
  // Focus the list rather than the close button when a popover opens.
  if (pop && !modal && !current) { reveal(controls[0]); return }
  if (!current || !controls.includes(current) && !current.matches('.setting-row')) { reveal(controls[0]); return }
  if (action === 'accept') {
    if (current.matches('.bo-entry input')) { one('[data-edit=apply]',scope)?.click(); return }
    if (current instanceof HTMLSelectElement) choose(current)
    else if (current instanceof HTMLInputElement && ['text','number','color','search'].includes(current.type)) edit(current)
    else if (current.matches('.setting-row')) {
      const control = selectable(current)[0]
      if (control) reveal(control)
      else help(current)
    }
    else {
      const binding = current.hasAttribute('data-kb-capture')
      current.click()
      if (binding) bindKey()
    }
    return
  }
  if (!['left','right','up','down'].includes(action)) return
  if ((action === 'left' || action === 'right') && editRow(current,action === 'left'?-1:1)) return
  const next = move(controls,current,action as Direction)
  reveal(next)
}

export function wireBorealControls(host: HTMLElement) {
  let touch = false
  document.addEventListener('pointerdown', event => {
    document.documentElement.classList.remove('bo-pad')
    touch = event.pointerType === 'touch'
  },true)
  document.addEventListener('keydown',()=> { touch = false },true)
  host.addEventListener('click',event=>{
    const button = (event.target as Element).closest<HTMLElement>('[data-bo-tool],.bo-value')
    if (!button) return
    event.stopPropagation()
    const list = button.closest('.picker')?.querySelector('select')
    if (list) { button.focus({preventScroll:true}); choose(list) }
    if (button.dataset.boTool === 'groups') groups()
    if (button.dataset.boTool === 'help') {
      const row = button.closest<HTMLElement>('.setting-row') || one('#settings-content .setting-row.focused')
      help(row)
    }
    if (button.dataset.boTool === 'keys') bindKey()
  },true)
  host.addEventListener('mousedown',event=>{
    const el = event.target as HTMLElement
    if (el.closest('.bo-dialog')) return
    if (el.matches('select:not([multiple]),input[type=color],input[type=number]') ||
        (touch && el.matches('input:not([type]),input[type=text],input[type=search]'))) event.preventDefault()
  },true)
  host.addEventListener('click',event=>{
    const el = event.target
    if (el instanceof Element && el.closest('.bo-dialog')) return
    if (el instanceof HTMLSelectElement && !el.multiple) { event.preventDefault(); choose(el) }
    if (el instanceof HTMLInputElement && !el.readOnly && (el.type==='color' || el.type==='number' ||
        (touch && event.detail > 0 && ['text','search'].includes(el.type)))) {
      event.preventDefault()
      edit(el)
    }
  },true)
  host.addEventListener('keydown',event=>{
    if (event.target instanceof HTMLSelectElement && ['Enter',' ','F4'].includes(event.key)) {
      event.preventDefault()
      choose(event.target)
    }
  },true)
}
