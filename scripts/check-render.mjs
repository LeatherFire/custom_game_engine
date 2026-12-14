// Always render new fixtures. No existing gallery screenshots are required.
import { execFileSync, spawnSync } from 'node:child_process'

const checks = [['texture', '--forest']]
if (process.platform === 'darwin') {
  // The canopy check replays the actual TypeScript nature scene.
  execFileSync(process.execPath, ['scripts/bundle.mjs'], {
    cwd: new URL('../', import.meta.url), stdio: 'inherit',
  })
  checks.push(['depth'], ['motion'], ['motion', '--near'], ['motion', '--far'],
    ['leaf'], ['wind'], ['lod'], ['impostor'], ['occlusion'], ['foliage'], ['foliage', '--fast'], ['ground'], ['horizon'], ['contact'],
    ['wall'], ['gi'], ['reflection'], ['exposure'])
} else {
  console.warn('Metal testleri macOS gerektiriyor. Yalnızca CPU doku testi çalışacak.')
}

for (const [name, ...args] of checks) {
  const result = spawnSync('cargo', [
    'run', '--locked', '--release', '--example', name + '_check', '--', ...args,
  ], { cwd: new URL('../', import.meta.url), stdio: 'inherit' })
  if (result.error) throw result.error
  if (result.status !== 0) process.exit(result.status ?? 1)
}
console.log(checks.length + ' görüntü testi geçti.')
