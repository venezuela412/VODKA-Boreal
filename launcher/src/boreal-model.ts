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

// Use the OS-selected display, not CSS dimensions after DPI scaling.
export function recommended(hw: Hardware): string {
  const w = hw.displayWidth ?? 1920
  const h = hw.displayHeight ?? 1080
  const suggested = decodeTier(hw.defaultPreset ?? '')
  if (w < 1920 || h < 1080) return tier(720, 45)
  const apu = (hw.gpu || '') + ' ' + (hw.cpu?.name || '')
  if (/\b(?:780m|880m|890m|z[12]\s+extreme)\b/i.test(apu)) return tier(1080, 45)
  if (suggested?.size === 720) return tier(720, 45)
  const capacity = (hw.vramBytes || 0) / 2 ** 30
  if (!suggested && (capacity < 6 || (hw.ramBytes != null && hw.ramBytes < 12 * 2 ** 30))) return tier(720, 45)
  return tier(h >= 1200 && w * 10 === h * 16 ? 1200 : 1080, 45)
}

export type Direction = 'left' | 'right' | 'up' | 'down'
export type PadAction = Direction | 'accept' | 'back' | 'folder' | 'options'
export function padAction(buttons: number, x: number, y: number): PadAction | undefined {
  if (buttons & 0x2000) return 'back'
  if (buttons & 0x1000) return 'accept'
  if (buttons & 0x4000) return 'folder'
  if (buttons & 0x8000) return 'options'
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
  const high = /\b80[56]0s\b/i.test(hw.gpu || '') || hw.arch === 'rdna4'
  // The UMA reservation is a poor speed indicator. Only raise texture residency
  // with enough reported physical RAM, and leave the full set a manual choice.
  const room = (hw.ramBytes ?? 0) >= 24 * 2 ** 30
  return {
    borealScaler: size >= 2160 ? (high && cap === 45 ? 'quality' : 'balanced')
      : size === 720 || (high && cap === 45 && size <= 1200) ? 'ultra quality' : 'quality',
    borealTextures: room ? '1 level down' : '2 levels down',
    borealFsr: handheldFsr4(hw) ? '4' : '',
    borealWait: true,
    borealDistance: '',
    borealPopulation: '',
  }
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
