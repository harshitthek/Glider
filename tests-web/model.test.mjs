import test from 'node:test'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import { defaults, demoEdge, demoSwipe, swap, sameSettings } from '../frontend/model.ts'

const swipes = JSON.parse(readFileSync(new URL('./swipes.json', import.meta.url), 'utf8'))
for (const { name, level, path, expected } of swipes) {
  test(name, () => {
    for (const count of [1, 2, 3, 10, 50]) {
      const move = demoSwipe(level, defaults)
      let actual = level
      for (let j = 1; j < path.length; j++) {
        for (let i = 1; i <= count; i++) {
          const y = path[j - 1] + (path[j] - path[j - 1]) * i / count
          actual = move(path[0] - y)
        }
      }
      assert.equal(actual, expected, `${count} reports per segment`)
    }
  })
}

test('zones include the boundary and exclude the center', () => {
  for (const [pos, side] of [[0,'left'], [.12,'left'], [.13,null], [.87,null], [.88,'right'], [1,'right']]) {
    assert.equal(demoEdge(pos, defaults), side)
  }
  assert.equal(demoEdge(0, { ...defaults, left: 'off' }), null)
  assert.equal(demoEdge(.16, { ...defaults, width: 18 }), 'left')
})

test('swapping twice restores the mapping without changing tuning', () => {
  assert.equal(swap(defaults).left, 'brightness')
  assert.deepEqual(swap(swap(defaults)), defaults)
})

test('reverting any edited control clears unsaved changes', () => {
  assert.equal(sameSettings(defaults, swap(swap(defaults))), true)
  for (const field of [{ left: 'off' }, { right: 'off' }, { width: 6 }, { width: 22 },
    { sensitivity: 1 }, { sensitivity: 5 }, { reverse: true }, { indicator: false },
    { hold: true }, { typing_ms: 350 }, { startup: true }, { remember_live: true }]) {
    assert.equal(sameSettings(defaults, { ...defaults, ...field }), false)
  }
})

test('a fresh install starts with Windows integrations off except level feedback', () => {
  assert.equal(defaults.startup, false)
  assert.equal(defaults.remember_live, false)
  assert.equal(defaults.indicator, true)
  assert.equal(defaults.hold, false)
  assert.equal(defaults.typing_ms, 0)
})

test('preview travel respects direction, speed, dead zone and limits', () => {
  const demoLevel = (level, travel, settings) => demoSwipe(level, settings)(travel)
  assert.equal(demoLevel(50, 0, defaults), 50)
  assert.equal(demoLevel(50, .03, defaults), 50)
  assert.equal(demoLevel(50, .1, defaults), 56)
  assert.equal(demoLevel(50, .1, { ...defaults, reverse: true }), 44)
  assert.equal(demoLevel(50, .1, { ...defaults, sensitivity: 5 }), 60)
  assert.equal(demoLevel(5, -1, defaults), 0)
  assert.equal(demoLevel(98, 1, defaults), 100)
})
