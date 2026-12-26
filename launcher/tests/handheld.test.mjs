import assert from 'node:assert/strict'
import { registerHooks } from 'node:module'
import test from 'node:test'

registerHooks({
  resolve(specifier, context, next) {
    return next(specifier.startsWith('.') && !specifier.endsWith('.ts') ? specifier + '.ts' : specifier, context)
  },
})
globalThis.document = { documentElement: {} }
const { state } = await import('../src/state.ts')
const { setLanguage } = await import('../src/i18n.ts')
const { renderHardwarePresets, displayToken, activeTierId } = await import('../src/rdna-view.ts')

test('a low-memory Radeon can select either portable cap without unlocking desktop tiers', async () => {
  const base = { console: 'series-x', resolution: '1280x720', frameGeneration: 'off',
    textureDetail: '2 levels down', minVramGb: 0, minRamGb: 0 }
  state.boot = { presets: [
    { ...base, id: 'handheld-45', label: 'Handheld 45', frameRate: '45', rank: 0, upscalerMode: 'balanced' },
    { ...base, id: 'handheld-60', label: 'Handheld 60', frameRate: '60', rank: 1, upscalerMode: 'performance' },
    { ...base, id: 'low', label: 'Low', rank: 2, upscalerMode: 'performance', resolution: '1920x1080' },
    { ...base, id: 'medium', label: 'Medium', rank: 3, minVramGb: 8, minRamGb: 16, upscalerMode: 'balanced' },
  ] }
  state.config = { launch: { graphicsPreset: 'handheld-45', graphicsOverride: false } }
  state.hardware = { gpu: 'AMD Radeon 780M', vendorId: 0x1002, maxPreset: 'low', vramBytes: 4 * 2 ** 30 }
  state.hardwarePending = false
  state.settingsLoaded = true
  await setLanguage('es', null)
  const html = renderHardwarePresets()
  assert.match(html, /Portátil 45/)
  assert.match(html, /Portátil 60/)
  assert.match(html, /Límite de FPS · 45/)
  assert.match(html, /Límite de FPS · 60/)
  assert.match(html, /Series X · 1280×720 · FSR 3.1/)
  assert.match(html, /Sin generación de fotogramas/)
  assert.equal(displayToken('handheld-60'), 'Handheld 60')
  assert.match(html, /data-tier="handheld-45" aria-pressed="true"/)
  assert.match(html, /data-tier="medium"[^>]+disabled/)
  assert.doesNotMatch(html, /data-tier="handheld-\d+"[^>]+disabled/)
  state.process = { active: true }
  assert.match(renderHardwarePresets(), /data-tier="handheld-60"[^>]+disabled/)
})

test('a large UMA reservation does not pick a desktop tier on an 8060S or override a saved cap', () => {
  state.hardware = { gpu: 'AMD Radeon 8060S', vendorId: 0x1002, maxPreset: 'high', defaultPreset: 'native-1080p-45' }
  state.config = { launch: { graphicsPreset: '' } }
  assert.equal(activeTierId(), 'native-1080p-45')
  state.config.launch.graphicsPreset = 'handheld-60'
  assert.equal(activeTierId(), 'handheld-60')
  state.config.launch.graphicsPreset = 'high'
  assert.equal(activeTierId(), 'high')
})

test('native cards describe the title ratio and stay available at every memory size', async () => {
  await setLanguage('es', null)
  state.process = null
  state.hardwarePending = false
  state.settingsLoaded = true
  state.hardware = { gpu: 'AMD Radeon 8060S', vendorId: 0x1002, maxPreset: 'low' }
  state.config = { launch: { graphicsPreset: 'native-1200p-45', graphicsOverride: false } }
  const presets = [1080, 1200, 1440, 1600, 2160, 2400].flatMap(h => [45, 50, 60].map(fps => ({
    id: `native-${h}p-${fps}`, label: `${h}p · ${fps} FPS`, native: true,
    console: 'series-x', resolution: `${h >= 2160 ? 3840 : h >= 1440 ? 2560 : 1920}x${h}`, frameRate: String(fps),
    frameGeneration: 'off', textureDetail: '2 levels down', rank: 0,
  })))
  state.boot = { presets }
  const html = renderHardwarePresets()
  for (const tier of presets) {
    assert.ok(html.includes(tier.label))
    assert.ok(html.includes(`data-tier="${tier.id}" aria-pressed="${tier.id === activeTierId()}"`))
    assert.ok(html.includes(`Series X · ${tier.resolution.replace('x', '×')} · TAA 1:1`))
  }
  assert.doesNotMatch(html, /disabled|FSR/)
  assert.match(html, /Sin generación de fotogramas/)
})
