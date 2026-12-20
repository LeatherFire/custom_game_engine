import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { capabilities } from './capabilities.mjs'

test('AI02 · Oyun imzaları, kalıtım ve konumlar aynı kaynaktan gelir', () => {
  const api = capabilities()
  const bytes = readFileSync(new URL('../../ts/engine.ts', import.meta.url))
  assert.equal(api.file, 'ts/engine.ts')
  assert.equal(api.sha256, createHash('sha256').update(bytes).digest('hex'))
  const { Scene, Model, SoundOptions } = api.types
  const model = Scene.members.model
  assert.equal(model.kind, 'method')
  assert.match(bytes.toString().split('\n')[model.line - 1], /^\s*model\(/)
  assert.match(model.signature, /body\?: never; animation\?: ModelAnimation;/)
  assert.deepEqual(Model.extends, ['Entity'])
  assert.match(Model.members.play.signature, /fade\?: number/)
  assert.match(SoundOptions.signature, /follow: Model; clip: string; loop\?: never/)
  assert.equal(Scene.members.state.kind, 'property')
  assert.match(Scene.members.state.signature, /^readonly state:/)
  assert.ok(Scene.members.character.jsDoc)
  assert.equal(Scene.members.ui.signature, 'readonly ui: Ui')
  const { Ui, UiNode, UiKind } = api.types
  assert.deepEqual(UiNode.extends, ['UiPatch'])
  assert.equal(UiNode.members.children.signature, 'children?: readonly UiNode[]')
  assert.equal(Ui.members.mount.signature, 'mount(node: UiNode): void')
  assert.equal(Ui.members.set.signature, 'set(id: string, patch: UiPatch): void')
  assert.match(Ui.members.onAction.signature, /action: UiAction/)
  assert.match(UiKind.signature, /'progress'/)
  assert(!Object.hasOwn(api.types, 'createScene'))
})

test('AI02 · Yeni bildirim kod çalıştırmadan yakalanır, geçersiz imza reddedilir', () => {
  const text = "throw Error('çalışmamalı')\ninterface Gizli {}\nexport interface Scene {\n  dene(): void\n}"
  const api = capabilities(text)
  assert.deepEqual(api, capabilities(text))
  assert.deepEqual(Object.keys(api.types), ['Scene'])
  assert.equal(api.types.Scene.members.dene.line, 4)
  const next = capabilities(text.replace('void', 'number'))
  assert.notEqual(api.sha256, next.sha256)
  assert.equal(next.types.Scene.members.dene.signature, 'dene(): number')
  assert.throws(() => capabilities(text.slice(0, -1)), /error TS/)
  assert.throws(() => capabilities(text.replace('dene()', 'dene(n: number): void\n  dene()')), /Birden çok imza/)
})
