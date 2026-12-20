// AI02 · Oyunun kullandığı türleri çıkar. Betiği çalıştırma veya oyuncuya bağlama.
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import ts from 'typescript'

const file = 'ts/engine.ts'
const entry = new URL('../../' + file, import.meta.url)
const output = new URL('../../output/diagnostics/capabilities.json', import.meta.url)

// Bir deneme derleme anında okuduğu içeriği doğrudan verebilir.
export function capabilities(text = readFileSync(entry, 'utf8')) {
  const options = { target: ts.ScriptTarget.ES2022, noLib: true, noResolve: true, types: [] }
  const host = ts.createCompilerHost(options, true)
  host.readFile = name => name === file ? text : undefined
  const program = ts.createProgram([file], options, host)
  const source = program.getSourceFile(file)
  assert(source, 'Oyun tipleri bulunamadı')
  const errors = program.getSyntacticDiagnostics(source)
  if (errors.length) throw Error(ts.formatDiagnostics(errors, host))

  const printer = ts.createPrinter({ newLine: ts.NewLineKind.LineFeed, removeComments: true })
  const print = node => printer.printNode(ts.EmitHint.Unspecified, node, source).replace(/\n */g, ' ').replace(/;$/, '')
  function location(node) {
    const line = source.getLineAndCharacterOfPosition(node.getStart(source)).line + 1
    const jsDoc = ts.getJSDocCommentsAndTags(node).map(c => ts.getTextOfJSDocComment(c.comment)).filter(Boolean).join('\n')
    return jsDoc ? { line, jsDoc } : { line }
  }

  const types = {}
  for (const node of source.statements) {
    if (!ts.isInterfaceDeclaration(node) && !ts.isTypeAliasDeclaration(node)) continue
    if (!node.modifiers?.some(m => m.kind === ts.SyntaxKind.ExportKeyword)) continue
    const name = node.name.text
    assert(!Object.hasOwn(types, name), 'Yinelenen tip bildirimi · ' + name)
    if (ts.isTypeAliasDeclaration(node)) {
      types[name] = { kind: 'type', ...location(node), signature: print(node.type) }
      continue
    }
    const bases = node.heritageClauses?.flatMap(c => c.types.map(print)) ?? []
    const members = {}
    for (const m of node.members) {
      assert(ts.isMethodSignature(m) || ts.isPropertySignature(m), 'Yeni üye biçimini kataloğa ekleyin · ' + name)
      const key = m.name.getText(source)
      assert(!Object.hasOwn(members, key), 'Birden çok imzayı kataloğa ekleyin · ' + name + '.' + key)
      members[key] = { kind: ts.isMethodSignature(m) ? 'method' : 'property', ...location(m), signature: print(m) }
    }
    types[name] = { kind: 'interface', ...location(node), extends: bases, members }
  }
  assert(types.Scene?.members, 'Dışa aktarılan Scene arayüzü bulunamadı')
  const sha256 = createHash('sha256').update(source.text).digest('hex')
  return { schema: 1, language: 'TypeScript', file, sha256, types }
}

if (import.meta.main) {
  const check = process.argv[2] === '--check'
  assert.equal(process.argv.length, check ? 3 : 2, 'node scripts/diagnostics/capabilities.mjs [--check]')
  const catalog = capabilities()
  const json = JSON.stringify(catalog, null, 2) + '\n'
  if (check) {
    assert(readFileSync(output, 'utf8') === json, 'Katalog güncel değil. node scripts/diagnostics/capabilities.mjs ile yenileyin.')
  } else {
    mkdirSync(new URL('.', output), { recursive: true })
    writeFileSync(output, json)
  }
  console.log('AI02 · ' + Object.keys(catalog.types).length + ' TypeScript tipi ' + (check ? 'doğrulandı.' : 'kaydedildi.'))
}
