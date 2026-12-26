import type { Hardware } from './types'

export const outputs = [720,1080,1200,1440,1600,2160,2400] as const
export type Size = typeof outputs[number]
export const outputWidth: Record<Size,number> = {720:1280,1080:1920,1200:1920,1440:2560,1600:2560,2160:3840,2400:3840}

export function pixels(size: Size) {
  return outputWidth[size] + ' × ' + size
}

// Same float precision, rounding and upper bound as dlss::render_size for FSR.
// This is an estimate. Only a dispatch in system.csv confirms the actual size.
export function estimatedRender(size: Size, mode: string) {
  if (mode === 'taa') return pixels(size)
  const scales: Record<string,number> = {native:1,'ultra quality':0.77,quality:2/3,balanced:0.58,performance:0.5}
  const scale = Math.fround(scales[mode])
  if (!Number.isFinite(scale)) return '—'
  const side = (output: number) => 16 * Math.min(Math.floor(output / 16),Math.round(output * scale / 16))
  return side(outputWidth[size]) + ' × ' + side(size)
}

export type Limit = 45 | 50 | 60
export function tier(size: Size, limit: Limit): string {
  return size === 720 ? 'handheld-' + limit : 'native-' + size + 'p-' + limit
}
export function decodeTier(id: string) {
  const match = /^(handheld|native-(1080|1200|1440|1600|2160|2400)p)-(45|50|60)$/.exec(id)
  return match ? { size: Number(match[2] || 720) as Size, limit: Number(match[3]) as Limit } : null
}

// Distinguish the active adapter from an APU driving a discrete GPU. Use a
// CPU name only for a generic Radeon adapter (some drivers omit the model).
const GiB = 2 ** 30
export function machine(hw: Hardware) {
  const name = (hw.gpu || '').trim()
  const amd = hw.vendorId == null || hw.vendorId === 0x1002
  const generic = /^(?:AMD\s+)?Radeon(?:\(TM\))?(?:\s+Graphics)?$/i.test(name)
  const cpu = generic ? hw.cpu?.name || '' : ''
  const halo = amd && (/\b80[56]0s\b/i.test(name) || /\bRyzen\s+AI\s+Max\+?\s+(?:PRO\s+)?(?:385|390|395)\b/i.test(cpu))
  const portable = amd && (/\b(?:780m|880m|890m|8040s|z[12]\s+extreme)\b/i.test(name) ||
    /\b(?:Z[12]\s+Extreme|7840U|8840U|HX\s+(?:370|375))\b/i.test(cpu))
  const high = halo || (amd && hw.arch === 'rdna4')
  const ram = (hw.ramBytes ?? 0) / GiB
  const budget = (hw.localBudgetBytes && hw.localBudgetBytes > 0 ? hw.localBudgetBytes : hw.vramBytes || 0) / GiB
  // Leave room for streaming and the OS. Don't add shared memory to the
  // local budget. Small UMA reservations alone don't identify a slow GPU.
  const ample = high && ram >= 23 && budget >= 6 && (hw.logicalCores ?? 0) >= 12
  const hz = hw.displayHz || 0
  // Prefer a 45 FPS divisor on 90, 135 and 180 Hz panels. Windows rounds
  // fractional modes down, e.g. 179.8 Hz. Refresh rate doesn't imply VRR.
  const multipleOf45 = hz > 0 && (hz % 45 === 0 || (hz + 1) % 45 === 0)
  const fifty = ample && (!hz || hz >= 99 || hz === 50) && !multipleOf45
  return { high, halo, portable, ram, budget, ample, fifty }
}

// Use the OS-selected mode, independent of WebView size and desktop scaling.
export function recommended(hw: Hardware): string {
  const w = hw.displayWidth ?? 1920
  const h = hw.displayHeight ?? 1080
  const { high, portable, ram, budget, fifty } = machine(hw)
  if (w < 1920 || h < 1080 || (ram > 0 && ram < 10)) return tier(720, 45)
  if (portable) return tier(1080, 45)
  const suggested = decodeTier(hw.defaultPreset ?? '')
  if (!high && (suggested?.size === 720 || (!suggested && (budget < 6 || (ram > 0 && ram < 12))))) return tier(720, 45)
  return tier(h >= 1200 && w * 10 === h * 16 ? 1200 : 1080, fifty ? 50 : 45)
}

export type Direction = 'left' | 'right' | 'up' | 'down'
export type PadAction = Direction | 'accept' | 'back' | 'folder' | 'options' | 'prev' | 'next' | 'prevCategory' | 'nextCategory'
export function padAction(buttons: number, x: number, y: number): PadAction | undefined {
  if (buttons & 0x2000) return 'back'
  if (buttons & 0x1000) return 'accept'
  if (buttons & 0x4000) return 'folder'
  if (buttons & 0x8000) return 'options'
  if (buttons & 0x100) return 'prev'
  if (buttons & 0x200) return 'next'
  if (buttons & 0x400) return 'prevCategory'
  if (buttons & 0x800) return 'nextCategory'
  if (buttons & 1) return 'up'
  if (buttons & 2) return 'down'
  if (buttons & 4) return 'left'
  if (buttons & 8) return 'right'
  if (Math.max(Math.abs(x), Math.abs(y)) < 17000) return
  return Math.abs(x) > Math.abs(y) ? (x > 0 ? 'right' : 'left') : (y > 0 ? 'up' : 'down')
}

export function webPad(pad: Gamepad): PadAction | undefined {
  const bits = [0x1000, 0x2000, 0x4000, 0x8000]
  let mask = 0
  for (let i = 0; i < 4; i++) {
    if (pad.buttons[i]?.pressed) mask |= bits[i]
    const shoulder = pad.buttons[4 + i]
    if (shoulder?.pressed || (shoulder?.value ?? 0) > 0.6) mask |= 0x100 << i
    if (pad.buttons[12 + i]?.pressed) mask |= 1 << i
  }
  return padAction(mask, (pad.axes[0] || 0) * 32767, -(pad.axes[1] || 0) * 32767)
}

export function move<T extends { getBoundingClientRect(): DOMRect }>(items: T[], current: T, dir: Direction): T {
  const box = current.getBoundingClientRect()
  const horiz = dir === 'left' || dir === 'right'
  const sign = dir === 'up' || dir === 'left' ? -1 : 1
  let best = current, distance = Infinity
  for (const item of items) {
    const rect = item.getBoundingClientRect()
    const dx = rect.x + rect.width / 2 - box.x - box.width / 2
    const dy = rect.y + rect.height / 2 - box.y - box.height / 2
    const ahead = (horiz ? dx : dy) * sign
    const off = Math.abs(horiz ? dy : dx)
    if (ahead < 8) continue
    const score = ahead + off * 2.4
    if (score < distance) { best = item; distance = score }
  }
  return best
}

export type ImageOptions = {
  borealScaler: string
  borealTextures: string
  borealFsr: string
  borealWait: boolean
  borealDistance: string
  borealPopulation: string
}

// AMD FSR SDK 2.4.0 adds 4.1.2 for Strix/Gorgon (including Halo), Z2 A
// and Z2 Extreme. RDNA generation alone cannot distinguish Z1 from Z2.
// Keep the core's Auto policy for unknown devices and for a discrete eGPU.
export function handheldFsr4(hw: Hardware): boolean {
  if (hw.vendorId != null && hw.vendorId !== 0x1002) return false
  const gpu = hw.gpu || ''
  if (/\b(?:80[456]0s|8[89]0m)\b/i.test(gpu)) return true
  if (!/^(?:AMD\s+)?Radeon(?:\(TM\))?(?:\s+Graphics)?$/i.test(gpu.trim())) return false
  const cpu = hw.cpu?.name || ''
  return /\bZ2\s+(?:Extreme|A)\b/i.test(cpu) ||
    /\bRyzen\s+AI\s+(?:Max\+?|9)\s+(?:(?:HX|PRO)\s+)*[34]\d\d\b/i.test(cpu)
}

export function recommendedImage(hw: Hardware, size: Size, cap: Limit): ImageOptions {
  const { high, ram, budget, ample } = machine(hw)
  const compact = size <= 1200
  const full = ample && compact && ram >= 30 && budget >= 11
  const medium = (ram >= 23 && (budget === 0 || budget >= 4)) || (ram >= 16 && budget >= 7)
  const tight = (budget > 0 && budget < 4) || (ram > 0 && ram < 12)
  return {
    borealScaler: size >= 2160 ? (high && cap === 45 ? 'quality' : 'balanced')
      : size === 720 || (high && !tight && cap === 45 && compact) ? 'ultra quality' : 'quality',
    borealTextures: full ? 'full' : medium ? '1 level down' : '2 levels down',
    borealFsr: handheldFsr4(hw) && !tight ? '4' : '',
    borealWait: true,
    borealDistance: ample && compact && budget >= 7 && cap <= 50 ? '100%' : '',
    borealPopulation: ample && compact ? '50%' : '',
  }
}

export function autoEnabled(launch: {borealAuto?: boolean, graphicsOverride?: boolean}, manual: boolean) {
  return !launch.graphicsOverride && (launch.borealAuto ?? !manual)
}

export function proposedProfile(hw: Hardware) {
  const id = recommended(hw)
  const { size, limit } = decodeTier(id)!
  return { id, size, limit, image: recommendedImage(hw,size,limit) }
}

export function profileChanged(hw: Hardware, launch: Partial<ImageOptions> & {graphicsPreset: string, borealAuto?: boolean}) {
  const { id, image } = proposedProfile(hw)
  return launch.borealAuto !== true || launch.graphicsPreset !== id ||
    (Object.keys(image) as (keyof ImageOptions)[]).some(k => launch[k] !== image[k])
}

export function imageOptions(cfg: Partial<ImageOptions>, size: Size, cap: Limit): ImageOptions {
  return {
    borealScaler: cfg.borealScaler || (size === 720 ? (cap === 45 ? 'balanced' : 'performance') : 'taa'),
    borealTextures: cfg.borealTextures || '2 levels down',
    borealFsr: cfg.borealFsr || (!cfg.borealScaler && size === 720 ? '3.1' : ''),
    borealWait: !!cfg.borealWait,
    borealDistance: cfg.borealDistance || '',
    borealPopulation: cfg.borealPopulation === '50%' || cfg.borealPopulation === '75%' ? cfg.borealPopulation : '',
  }
}

// Preserve a manually chosen provider, including a deliberate FSR 3.1 override.
export function nativeDetail(image: ImageOptions): ImageOptions {
  return { ...image, borealScaler:'native', borealTextures:'full', borealDistance:'100%', borealWait:true }
}

export function imageLabel(image: ImageOptions, es: boolean) {
  const mode = image.borealScaler
  if (mode === 'taa') return 'TAA 1:1'
  const labels: Record<string, string> = {
    native: 'Native AA', 'ultra quality': es ? 'Ultra calidad' : 'Ultra Quality',
    quality: es ? 'Calidad' : 'Quality', balanced: es ? 'Equilibrado' : 'Balanced',
    performance: es ? 'Rendimiento' : 'Performance',
  }
  return 'FSR' + (image.borealFsr ? ' ' + image.borealFsr : '') + ' · ' + labels[mode]
}

// Publish a single decision after both APIs have completed. A missing sample
// can be a WebView focus change or XInput re-enumerating the handheld.
export function controllerPresence() {
  let seen = -Infinity
  return (connected: boolean, now: number) => {
    if (connected) seen = now
    return now - seen < 1800
  }
}
