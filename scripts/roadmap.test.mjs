import { strict as assert } from 'node:assert'
import { spawnSync } from 'node:child_process'
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { test } from 'node:test'

function fixture(t) {
  const dir = mkdtempSync(join(tmpdir(), 'luma-plan-'))
  t.after(() => rmSync(dir, {recursive:true, force:true}))
  mkdirSync(join(dir, 'roadmap'))
  mkdirSync(join(dir, 'scripts'))
  copyFileSync(new URL('roadmap.mjs', import.meta.url), join(dir,'scripts/roadmap.mjs'))
  return {
    plan(items) {
      const source = {
        updated: '2026-12-14', mission: 'Test', priority: ['A2'],
        goals: [{title: 'Deneme', needs: ['A2'], note: 'Örnek'}],
        groups: [{id:'TEST', scope:'mvp', title:'Grup', items:items.map(t=>({title:t.id, check:'Denetle.', ...t}))}],
      }
      writeFileSync(join(dir,'roadmap/plan.mjs'), 'export const {updated,mission,priority,goals,groups}='+JSON.stringify(source))
    },
    run(...args) {
      return spawnSync(process.execPath, ['scripts/roadmap.mjs', ...args], {cwd:dir, encoding:'utf8'})
    },
    markdown: () => readFileSync(join(dir,'ROADMAP.md'),'utf8'),
  }
}

test('roadmap defers blocked dependencies, resumes eligible work and detects stale snapshots', t => {
  const f = fixture(t)
  const second = {id:'A2', status:'next', needs:['A1']}
  f.plan([{id:'A1', status:'blocked', input:'Özgün PNG'}, second, {id:'A3', status:'proposal'}])
  assert.equal(f.run().status, 0)
  assert.match(f.markdown(), /Ön koşul bekliyor/)
  assert.match(f.run('--next').stdout, /Açık kabul ölçütlerini/)
  assert.match(f.run('--next').stdout, /A1/)
  assert.match(f.run('--next').stdout, /Özgün PNG/)
  assert.doesNotMatch(f.run('--next').stdout, /sıradaki iş A2|A3/)
  f.plan([{id:'A1', status:'done', files:['scripts/roadmap.mjs']}, second])
  assert.notEqual(f.run('--check').status, 0)
  assert.equal(f.run().status, 0)
  assert.match(f.run('--next').stdout, /sıradaki iş A2/)
  assert.doesNotMatch(f.run('--next').stdout, /Özgün PNG/)
  assert.equal(f.run('--check').status, 0)
})

test('roadmap rejects duplicate IDs, broken dependencies and unaudited completion', t => {
  const f = fixture(t)
  const first = {id:'A1', status:'next'}
  const second = {id:'A2', status:'next', needs:['A1']}
  for(const [items, problem] of [
    [[first, first, second], 'Tekrarlanan kimlik'],
    [[second], 'Bilinmeyen iş'],
    [[{...first, needs:['A2']}, second], 'Döngü'],
    [[first, {...second, status:'done'}], 'Eksik ön koşul'],
    [[{...first, status:'done'}, second], 'Kanıt ekle'],
    [[{...first, status:'done', files:['missing.txt']}, second], 'Geçersiz kanıt'],
  ]) {
    f.plan(items)
    const result = f.run()
    assert.notEqual(result.status, 0)
    assert.ok(result.stderr.includes(problem))
  }
})

test('voluntarily postponed evidence stays open without stopping the next design discussion', t => {
  const f = fixture(t)
  f.plan([{id:'A1', status:'deferred', input:'Özgün PNG'},
    {id:'A2', status:'next', needs:['A1']}, {id:'W01', status:'next'}, {id:'UI01', status:'proposal'}])
  assert.equal(f.run().status,0)
  assert.match(f.markdown(),/0\/1 başarı ölçütü doğrulandı. 0\/4 iş tamamlandı/)
  assert.match(f.markdown(),/Ön koşul bekliyor/)
  assert.match(f.markdown(),/Sonraya bırakılan doğrulamalar/)
  const text=f.run('--next').stdout
  assert.match(text,/sıradaki iş W01/)
  assert.match(text,/A1 .*erteledi/)
  assert.doesNotMatch(text,/sıradaki iş A2|UI01|Özgün PNG/)
})

test('decisions are separate from the execution queue and gate later work', t => {
  const f = fixture(t)
  const choice = {id:'A1', status:'decision', check:'Kullanıcı onayını bekle.'}
  const next = {id:'A2', status:'next', needs:['A1']}
  f.plan([choice,next])
  assert.match(f.run().stderr,/Karar belgesini ekle/)
  const item = {...choice, files:['scripts/roadmap.mjs']}
  f.plan([item,next])
  assert.equal(f.run().status,0)
  assert.match(f.run('--next').stdout,/Onay bekliyor · A1/)
  assert.doesNotMatch(f.markdown(),/Şimdi uygulanabilir işler/)
  f.plan([{...item,status:'done'},next])
  assert.equal(f.run().status,0)
  assert.match(f.run('--next').stdout,/sıradaki iş A2/)
})

test('eksik yerel kanıtla devam metnini gösterir, kabulü geçirmez ve planı yazmaz', t => {
  const f=fixture(t)
  f.plan([{id:'A1',status:'done',files:['a.png','b.png']},{id:'A2',status:'next',needs:['A1']}])
  const next=f.run('--next')
  assert.equal(next.status,1)
  assert.match(next.stderr,/Yerel kanıt eksik[\s\S]*a\.png\nb\.png/)
  assert.match(next.stdout,/sıradaki iş A2/)
  assert.match(f.run('--check').stderr,/Geçersiz kanıt a\.png/)
  assert.match(f.run().stderr,/Geçersiz kanıt a\.png/)
  assert.throws(f.markdown,/ENOENT/)
  f.plan([{id:'A2',status:'done',files:['../x']}])
  assert.match(f.run('--next').stderr,/Geçersiz kanıt/)
})
