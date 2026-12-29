import { execFileSync } from 'node:child_process'
import { existsSync, lstatSync } from 'node:fs'
import { copyFile, cp, mkdir, mkdtemp, rename, rm, writeFile } from 'node:fs/promises'
import { basename, dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { writeNotices } from './projects/notices.mjs'
import { buildPaths, checkBuildPaths, distribution } from './projects/distribution.mjs'

const editor = process.argv[2] === '--editor'
const name = editor ? 'Luma Editor' : 'Luma'
if (process.platform !== 'darwin') throw new Error(`${name}.app oluşturmak için macOS gerekiyor.`)
process.chdir(fileURLToPath(new URL('../', import.meta.url)))

const run = (tool, ...args) => execFileSync(tool, args, { stdio: 'inherit' })
const read = (tool, ...args) => execFileSync(tool, args, { encoding: 'utf8' }).trim()
const identifier = editor ? 'local.luma.editor' : 'local.luma.engine'
const output = resolve('output', name + '.app')
if (existsSync(output)) {
  const plist = join(output, 'Contents/Info.plist')
  if (!lstatSync(output).isDirectory() ||
      read('plutil', '-extract', 'CFBundleIdentifier', 'raw', plist) !== identifier) {
    throw new Error(`Mevcut dosya ${name} paketi değil. ${output}`)
  }
}

run(process.execPath, 'scripts/bundle.mjs')
const paths = buildPaths(process.cwd())
execFileSync('cargo', ['build', '--release', '--locked', '--bin', 'luma-engine',
  ...(editor ? ['--features', 'editor'] : [])], { stdio: 'inherit', env: distribution(paths) })
const metadata = JSON.parse(read('cargo', 'metadata', '--format-version=1', '--locked', '--no-deps'))
const version = metadata.packages.find(p => p.name === 'luma-engine').version.split(/[-+]/)[0]

// Keep the last working app intact until the entire new bundle passes verification.
await mkdir('output', { recursive: true })
const staging = await mkdtemp('output/.luma-')
const bundle = join(staging, name + '.app')
const contents = join(bundle, 'Contents')
const resources = join(contents, 'Resources')
const icons = join(staging, 'Luma.iconset')
const previous = join(staging, 'Previous.app')
try {
  await mkdir(join(contents, 'MacOS'), { recursive: true })
  await mkdir(join(resources, 'dist'), { recursive: true })
  await copyFile(join(metadata.target_directory, 'release/luma-engine'), join(contents, 'MacOS', name))
  checkBuildPaths(join(contents, 'MacOS', name), paths)
  for (const file of ['LICENSE', 'NOTICE']) await copyFile(file, join(resources, file))
  await copyFile('dist/Luma-Physics-Licenses.txt', join(resources, 'Luma-Physics-Licenses.txt'))
  await copyFile('dist/Luma-UI-Licenses.txt', join(resources, 'Luma-UI-Licenses.txt'))
  if (editor) await copyFile('scripts/mac/Editor-Licenses.txt', join(resources, 'Editor-Licenses.txt'))
  await copyFile('dist/Luma-Audio-Licenses.txt', join(resources, 'Luma-Audio-Licenses.txt'))
  writeNotices(process.cwd(), 'metal', resources, {editor, bundle:true})
  await copyFile('dist/game.js', join(resources, 'dist/game.js'))
  await cp('assets', join(resources, 'assets'), {
    recursive: true,
    filter(file) {
      // The Circuit project is created from the engine kit by J01. No built-in
      // scene needs a second copy of its GLBs inside the editor or viewer.
      if (resolve(file)===resolve('assets','pier')) return false
      if (dirname(resolve(file)) === resolve('assets','vehicles') && (file.endsWith('.glb') || ['audio', 'regent'].includes(basename(file)))) return false
      // The HDR panorama is compiled into the executable.
      if (file === join('assets', 'sky', 'day.hdr') || basename(file).startsWith('.')) return false
      if (lstatSync(file).isSymbolicLink()) throw new Error(`Sembolik bağlantı paketlenemez. ${file}`)
      return true
    },
  })

  await mkdir(icons)
  run('swift', 'scripts/icon.swift', icons)
  run('iconutil', '-c', 'icns', icons, '-o', join(resources, 'Luma.icns'))
  const plist = join(contents, 'Info.plist')
  await writeFile(plist, JSON.stringify({
    CFBundleName: name,
    CFBundleIdentifier: identifier,
    CFBundleExecutable: name,
    CFBundlePackageType: 'APPL',
    CFBundleIconFile: 'Luma.icns',
    CFBundleShortVersionString: version,
    CFBundleVersion: version,
    CFBundleInfoDictionaryVersion: '6.0',
    NSHighResolutionCapable: true,
  }))
  run('plutil', '-convert', 'xml1', plist)
  run('codesign', '--force', '--sign', '-', '--timestamp=none', bundle)
  run('codesign', '--verify', '--strict', bundle)

  if (existsSync(output)) await rename(output, previous)
  try {
    await rename(bundle, output)
  } catch (error) {
    if (existsSync(previous)) await rename(previous, output)
    throw error
  }
  await rm(previous, { recursive: true, force: true })
  console.log(`${name} ${version} hazır. ${output}`)
} finally {
  // If restoring an existing app failed, keep the backup for recovery.
  if (!existsSync(previous)) await rm(staging, { recursive: true, force: true })
}
