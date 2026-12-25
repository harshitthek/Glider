import test from 'node:test'
import assert from 'node:assert/strict'
import { defaults, demoSwipe, emptyZones, proposeCalibration, sameSettings } from '../frontend/model.ts'

// Fixed seed so the same case number reproduces on Windows and Linux.
function generator(seed) {
  return limit => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0
    return Math.floor(seed / 2 ** 32 * limit)
  }
}

test('extra reports, pauses and direction changes preserve each swipe endpoint', () => {
  const pick = generator(0x51de)
  for (let trial = 0; trial < 500; trial++) {
    const level = pick(101)
    const tuning = { ...defaults.left, sensitivity: 1 + pick(5), reverse: !!pick(2) }
    const sparse = demoSwipe(level, tuning)
    const dense = demoSwipe(level, tuning)
    const mirror = demoSwipe(100 - level, { ...tuning, reverse: !tuning.reverse })
    const start = pick(1001)
    let previous = 0
    for (let segment = 0; segment < 8; segment++) {
      const travel = (start - pick(1001)) / 1000
      const reports = 1 + pick(32)
      for (let i = 1; i < reports; i++) dense(previous + (travel - previous) * i / reports)
      const expected = sparse(travel)
      const label = `trial ${trial}, segment ${segment}`
      assert.ok(Number.isInteger(expected) && expected >= 0 && expected <= 100, label)
      assert.equal(dense(travel), expected, label)
      assert.equal(dense(travel), expected, label) // A stationary report must not repeat the step.
      assert.equal(mirror(travel), 100 - expected, label)
      previous = travel
    }
  }
})

test('sample order cannot change the proposed edge width or speed', () => {
  const pick = generator(0xc411b)
  for (const side of ['left', 'right']) {
    for (let trial = 0; trial < 100; trial++) {
      const samples = Array.from({ length: 3 }, () => {
        const inset = pick(221) / 1000
        return { x: side === 'left' ? inset : 1 - inset, y: 1,
          travel: (100 + pick(901)) / 1000, min_width: 6 + pick(17) }
      })
      const points = 1 + pick(50)
      const propose = samples => proposeCalibration(defaults, { side, samples }, points)
      const expected = propose(samples)
      assert.ok(expected, `${side} trial ${trial}`)
      const [a, b, c] = samples
      for (const order of [[a, c, b], [b, a, c], [b, c, a], [c, a, b], [c, b, a]]) {
        assert.deepEqual(propose(order), expected, `${side} trial ${trial}`)
      }
    }
  }
})

test('an unchanged shortcut survives a settings round trip and every modifier marks a draft', () => {
  assert.ok(sameSettings(defaults, { ...defaults, zones: emptyZones }))
  for (const strip of ['top', 'bottom']) {
    const shortcut = { ctrl: true, alt: false, shift: true, key: 65 }
    const settings = action => ({ ...defaults, zones: { ...emptyZones, [strip]: action } })
    const saved = settings({ shortcut })
    assert.ok(sameSettings(saved, JSON.parse(JSON.stringify(saved))))
    for (const change of [{ ctrl: false }, { alt: true }, { shift: false }, { key: 66 }]) {
      const edited = settings({ shortcut: { ...shortcut, ...change } })
      assert.equal(sameSettings(saved, edited), false)
      assert.equal(sameSettings(edited, saved), false)
    }
    assert.equal(sameSettings(saved, settings('mute')), false)
    assert.equal(sameSettings(defaults, saved), false)
  }
})
