import type { Hardware } from './types'

export type Size = 720 | 1080 | 1200
export type Limit = 45 | 60
export function tier(size: Size, limit: Limit): string {
  return size === 720 ? 'handheld-' + limit : 'native-' + size + 'p-' + limit
}
export function decodeTier(id: string) {
  const match = /^(handheld|native-(1080|1200)p)-(45|60)$/.exec(id)
  return match ? { size: Number(match[2] || 720) as Size, limit: Number(match[3]) as Limit } : null
}

// Use the OS-selected display, not CSS dimensions after DPI scaling.
export function recommended(hw: Hardware): string {
  const w = hw.displayWidth ?? 1920
  const h = hw.displayHeight ?? 1080
  const suggested = decodeTier(hw.defaultPreset ?? '')
  if (suggested?.size === 720 || w < 1920 || h < 1080) return tier(720, 45)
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
