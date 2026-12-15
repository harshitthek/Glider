import test from 'node:test'
import assert from 'node:assert/strict'
import { defaults, demoEdge, demoLevel, swap, sameSettings } from '../frontend/model.ts'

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
    { sensitivity: 1 }, { sensitivity: 5 }, { reverse: true }]) {
    assert.equal(sameSettings(defaults, { ...defaults, ...field }), false)
  }
})

test('preview travel respects direction, speed, dead zone and limits', () => {
  assert.equal(demoLevel(50, 0, defaults), 50)
  assert.equal(demoLevel(50, .03, defaults), 50)
  assert.equal(demoLevel(50, .1, defaults), 56)
  assert.equal(demoLevel(50, .1, { ...defaults, reverse: true }), 44)
  assert.equal(demoLevel(50, .1, { ...defaults, sensitivity: 5 }), 60)
  assert.equal(demoLevel(5, -1, defaults), 0)
  assert.equal(demoLevel(98, 1, defaults), 100)
})
