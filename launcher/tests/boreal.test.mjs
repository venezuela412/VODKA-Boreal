import { test } from 'node:test'
import assert from 'node:assert/strict'
import { autoEnabled, profileChanged, proposedProfile, machine, outputs, outputWidth, estimatedRender, nativeDetail, controllerPresence, handheldFsr4, recommendedImage, imageLabel, imageOptions, tier, decodeTier, recommended, padAction, webPad, move } from '../src/boreal-model.ts'

test('Boreal preserves all portable size and cap combinations', () => {
  for (const size of outputs) for (const limit of [45,50,60]) {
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

test('Boreal shoulders and triggers match on WebView and XInput', () => {
  for (const [i,action] of ['prev','next','prevCategory','nextCategory'].entries()) {
    const buttons = []
    buttons[4+i] = {pressed:true,value:1}
    assert.equal(webPad({buttons,axes:[]}), action)
    assert.equal(padAction(0x100 << i,0,0), action)
    assert.equal(padAction((0x100 << i) | 0x2000,0,0), 'back')
  }
  assert.equal(webPad({buttons:[,,,,,,{value:0.1}],axes:[]}),undefined)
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

test('AMD quality recommendations distinguish Z1 and supported high-end UMA', () => {
  const small = {gpu:'AMD Radeon Graphics',cpu:{name:'AMD Ryzen Z1 Extreme'},ramBytes:16*2**30}
  const large = {gpu:'AMD Radeon 8060S Graphics',ramBytes:48*2**30}
  assert.equal(recommended(small), 'native-1080p-45')
  assert.equal(recommendedImage(small,1080,45).borealScaler, 'quality')
  assert.equal(recommendedImage(small,1080,45).borealTextures, '2 levels down')
  assert.equal(recommendedImage(large,1200,45).borealTextures, '1 level down')
  assert.equal(recommendedImage(large,1200,45).borealScaler, 'ultra quality')
  assert.equal(recommendedImage(large,1200,60).borealScaler, 'quality')
  assert.equal(recommendedImage(large,1200,60).borealFsr, '4')
  assert.equal(recommendedImage(small,1080,45).borealFsr, '')
  assert.equal(imageLabel(imageOptions({},1080,45),true), 'TAA 1:1')
  assert.equal(imageLabel(imageOptions({borealScaler:'native',borealFsr:'4'},1080,45),false), 'FSR 4 · Native AA')
})

test('FSR 4.1.2 handheld recommendations handle generic adapters without guessing from RDNA alone', () => {
  const handheld = name => ({gpu:'AMD Radeon(TM) Graphics',cpu:{name},vendorId:0x1002})
  for (const name of ['AMD Ryzen AI Max+ 395', 'AMD Ryzen AI Max+ PRO 395', 'AMD Ryzen AI 9 HX 370',
      'AMD Ryzen Z2 Extreme', 'AMD Ryzen AI Z2 Extreme', 'AMD Ryzen Z2 A']) {
    assert.equal(handheldFsr4(handheld(name)), true, name)
  }
  for (const name of ['AMD Ryzen Z1 Extreme', 'AMD Ryzen Z2', 'AMD Ryzen 7 7840U', 'AMD Ryzen AI 7 350']) {
    assert.equal(handheldFsr4(handheld(name)), false, name)
  }
  for (const gpu of ['Radeon 8050S', 'AMD Radeon 8060S Graphics', 'AMD Radeon(TM) 890M']) {
    assert.equal(handheldFsr4({gpu}), true, gpu)
  }
  const hw = handheld('AMD Ryzen AI Max+ 395')
  for (const gpu of ['NVIDIA RTX 4080','AMD Radeon 780M','AMD Radeon RX 580','']) {
    assert.equal(handheldFsr4({...hw,gpu}), false, gpu)
  }
  assert.equal(handheldFsr4({...hw, vendorId:0x10de}), false)
  assert.equal(imageOptions({borealFsr:'3.1',borealScaler:'quality'},1080,45).borealFsr, '3.1')
})

test('Boreal output choices match the Series X list and the FSR 16-pixel grid', () => {
  assert.deepEqual(outputs.map(h=>outputWidth[h]+'x'+h),
    ['1280x720','1920x1080','1920x1200','2560x1440','2560x1600','3840x2160','3840x2400'])
  assert.equal(estimatedRender(1600,'quality'),'1712 × 1072')
  assert.equal(estimatedRender(2160,'quality'),'2560 × 1440')
  assert.equal(estimatedRender(2400,'quality'),'2560 × 1600')
  assert.equal(estimatedRender(1440,'native'),'2560 × 1440')
  assert.equal(estimatedRender(1080,'native'),'1920 × 1072')
  assert.equal(estimatedRender(1080,'taa'),'1920 × 1080')
  assert.equal(estimatedRender(1600,'unknown'),'—')
  assert.equal(decodeTier('native-1800p-45'),null)
})

test('Native detail uses the original draw distance and preserves a manual provider', () => {
  const prior = imageOptions({borealScaler:'quality',borealFsr:'3.1'},1600,60)
  assert.deepEqual(nativeDetail(prior), {borealScaler:'native',borealFsr:'3.1',borealTextures:'full',borealWait:true,borealDistance:'100%',borealPopulation:''})
  assert.equal(prior.borealDistance,'')
  const hw = {gpu:'AMD Radeon 8060S Graphics',displayWidth:3840,displayHeight:2400}
  assert.equal(recommendedImage(hw,1600,45).borealScaler,'quality')
  assert.equal(recommendedImage(hw,2400,60).borealScaler,'balanced')
  assert.equal(recommendedImage(hw,1600,60).borealDistance,'')
  assert.equal(recommended({...hw,defaultPreset:'native-1080p-45'}),'native-1200p-45')
})

test('Population is independent of resolution, the cap and native detail', () => {
  for (const size of outputs) for (const cap of [45,50,60]) {
    const hw = {gpu:'AMD Radeon 8060S Graphics'}
    const base = recommendedImage(hw,size,cap)
    assert.equal(base.borealPopulation,'')
    for (const band of ['50%', '75%']) {
      const expected = {...base,borealPopulation:band}
      const selected = imageOptions(expected,size,cap)
      assert.deepEqual(selected,expected)
      assert.equal(nativeDetail(selected).borealPopulation,band)
    }
    assert.equal(imageOptions({},size,cap).borealPopulation,'')
    assert.equal(imageOptions({borealPopulation:'125%'},size,cap).borealPopulation,'')
  }
})

const GiB = 2 ** 30
const halo = {gpu:'AMD Radeon 8060S Graphics',vendorId:0x1002,ramBytes:48*GiB,
  localBudgetBytes:13*GiB,vramBytes:16*GiB,displayWidth:1920,displayHeight:1200,
  displayHz:120,logicalCores:32}

test('Balanced Series X uses DXGI local budget rather than adding shared RAM', () => {
  const best = proposedProfile(halo)
  assert.equal(best.id, 'native-1200p-50')
  assert.deepEqual(best.image, {borealScaler:'quality',borealTextures:'full',borealWait:true,
    borealDistance:'100%',borealPopulation:'50%',borealFsr:'4'})
  const lower = proposedProfile({...halo,localBudgetBytes:6.5*GiB})
  assert.equal(lower.limit,50)
  assert.equal(lower.image.borealDistance,'')
  assert.equal(lower.image.borealTextures,'1 level down')
  assert.equal(lower.image.borealPopulation,'50%')
  const tight = proposedProfile({...halo,localBudgetBytes:3*GiB})
  assert.equal(tight.limit,45)
  assert.equal(tight.image.borealTextures,'2 levels down')
  assert.equal(tight.image.borealPopulation,'')
  assert.equal(tight.image.borealFsr,'')
  assert.equal(proposedProfile({...halo,logicalCores:8}).limit,45)
  assert.equal(proposedProfile({...halo,ramBytes:12*GiB}).limit,45)
  assert.equal(proposedProfile({...halo,ramBytes:8*GiB}).size,720)
  assert.equal(proposedProfile({...halo,localBudgetBytes:undefined,vramBytes:8*GiB}).limit,50)
})

test('Automatic mode considers the physical panel, never the WebView size', () => {
  for (const displayHz of [45,60,89,90,134,135,179,180]) assert.equal(proposedProfile({...halo,displayHz}).limit,45)
  for (const displayHz of [50,100,119,120,144,165]) assert.equal(proposedProfile({...halo,displayHz}).limit,50)
  assert.equal(recommended({...halo,displayWidth:3840,displayHeight:2160}),'native-1080p-50')
  assert.equal(recommended({...halo,displayWidth:1280,displayHeight:800}),'handheld-45')
})

test('A generic Radeon can use the CPU hint without applying it to an external card', () => {
  const cpu = {name:'AMD Ryzen AI Max+ PRO 395'}
  assert.equal(machine({...halo,cpu,gpu:'AMD Radeon(TM) Graphics'}).halo,true)
  assert.equal(machine({...halo,cpu,gpu:'AMD Radeon RX 6800'}).halo,false)
  assert.equal(machine({...halo,cpu,gpu:'AMD Radeon Graphics',vendorId:0x10de}).halo,false)
  for (const gpu of ['AMD Radeon 780M','AMD Radeon 890M','AMD Radeon 880M']) {
    assert.equal(recommended({...halo,gpu}), 'native-1080p-45')
  }
})

test('Automatic migration checks every image field, retains manual choices and avoids duplicate writes', () => {
  const {id,image} = proposedProfile(halo)
  const cfg = {...image,graphicsPreset:id,borealAuto:true}
  assert.equal(profileChanged(halo,cfg),false)
  for (const k of Object.keys(image)) assert.equal(profileChanged(halo,{...cfg,[k]:undefined}),true)
  assert.equal(profileChanged({...halo,localBudgetBytes:8*GiB},cfg),true)
  assert.equal(profileChanged(halo,{...cfg,borealAuto:undefined}),true)
  assert.equal(autoEnabled({},false),true)
  assert.equal(autoEnabled({},true),false)
  assert.equal(autoEnabled(cfg,true),true)
  assert.equal(autoEnabled({...cfg,borealAuto:false},false),false)
  assert.equal(autoEnabled({...cfg,graphicsOverride:true},false),false)
})
