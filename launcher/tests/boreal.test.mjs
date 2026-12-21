import { test } from 'node:test'
import assert from 'node:assert/strict'
import { controllerPresence, recommendedImage, imageLabel, imageOptions, tier, decodeTier, recommended, padAction, webPad, move } from '../src/boreal-model.ts'

test('Boreal preserves all portable size and cap combinations', () => {
  for (const size of [720,1080,1200]) for (const limit of [45,60]) {
    assert.deepEqual(decodeTier(tier(size,limit)), { size, limit })
  }
  for (const id of ['ultra','native-1200p-30','handheld-60x','']) assert.equal(decodeTier(id), null)
})

test('AMD recommendation uses the active mode and hardware profile even with small UMA reservations', () => {
  const portable = { gpu:'AMD Radeon 8060S Graphics', defaultPreset:'native-1080p-45', displayWidth:1920, vramBytes:2**30 }
  assert.equal(recommended({ ...portable, displayHeight:1200 }), 'native-1200p-45')
  assert.equal(recommended({ ...portable, displayHeight:1080 }), 'native-1080p-45')
  assert.equal(recommended({ ...portable, displayWidth:2560, displayHeight:1600 }), 'native-1200p-45')
  assert.equal(recommended({ ...portable, displayWidth:2560, displayHeight:1440 }), 'native-1080p-45')
  assert.equal(recommended({ ...portable, displayHeight:900 }), 'handheld-45')
  assert.equal(recommended({ ...portable, gpu:'AMD Radeon 780M', displayHeight:1200, defaultPreset:'handheld-45' }), 'native-1080p-45')
  assert.equal(recommended({}), 'handheld-45')
})

test('Gamepad API and XInput agree on face buttons, D-pad and stick orientation', () => {
  const inputs = ['accept','back','folder','options','up','down','left','right']
  for (const [i, name] of inputs.entries()) {
    const buttons = []
    const index = i < 4 ? i : i + 8
    buttons[index] = { pressed:true }
    assert.equal(webPad({ buttons, axes:[] }), name)
    assert.equal(padAction(1 << (i < 4 ? i+12 : i-4),0,0), name)
  }
  assert.equal(webPad({ buttons:[], axes:[0.15,-0.97] }), 'up')
  assert.equal(padAction(0,0,32000),'up')
  assert.equal(padAction(0,1000,0), undefined)
  assert.equal(padAction(0,-32000,-17000),'left')
  assert.equal(padAction(0,32000,-17000),'right')
})

test('Focus moves to the nearest aligned item and stays within the screen', () => {
  const button = (x,y) => ({ getBoundingClientRect: () => ({ x,y,width:120,height:60 }) })
  const a = button(0,0), b = button(140,0), c = button(0,105), d = button(140,105)
  const buttons = [a,b,c,d]
  assert.equal(move(buttons,a,'down'),c)
  assert.equal(move(buttons,b,'left'),a)
  assert.equal(move(buttons,d,'up'),b)
  assert.equal(move(buttons,b,'right'),b)
})

test('A missed XInput response is not a disconnect, real disconnects expire', () => {
  const sample = controllerPresence()
  assert.equal(sample(false, 0), false)
  assert.equal(sample(true, 35), true)
  assert.equal(sample(false, 1300), true)
  assert.equal(sample(true, 1600), true)
  assert.equal(sample(false, 3399), true)
  assert.equal(sample(false, 3400), false)
  assert.equal(sample(true, 3445), true)
})

test('AMD quality recommendations cover generic Z1 and high-end UMA without forcing FSR 4', () => {
  const small = {gpu:'AMD Radeon Graphics',cpu:{name:'AMD Ryzen Z1 Extreme'},ramBytes:16*2**30}
  const large = {gpu:'AMD Radeon 8060S Graphics',ramBytes:48*2**30}
  assert.equal(recommended(small), 'native-1080p-45')
  assert.equal(recommendedImage(small,1080,45).borealScaler, 'quality')
  assert.equal(recommendedImage(small,1080,45).borealTextures, '2 levels down')
  assert.equal(recommendedImage(large,1200,45).borealTextures, '1 level down')
  assert.equal(recommendedImage(large,1200,45).borealScaler, 'ultra quality')
  assert.equal(recommendedImage(large,1200,60).borealScaler, 'quality')
  assert.equal(recommendedImage(large,1200,60).borealFsr, '')
  assert.equal(imageLabel(imageOptions({},1080,45),true), 'TAA 1:1')
  assert.equal(imageLabel(imageOptions({borealScaler:'native',borealFsr:'4'},1080,45),false), 'FSR 4 · Native AA')
})
