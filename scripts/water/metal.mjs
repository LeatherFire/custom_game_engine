import { execFileSync } from 'node:child_process'
import { mkdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

export const scenes = ['lake', 'river', 'sea', 'ocean']
export const blocks = ['a1','b1','b2','a2','dry-profile','wet-profile']
export const enabled = block => block.startsWith('b') || block === 'wet-profile'

// --bench-frames is the player's original 180-frame, fenced orbit.
// Timestamp queries are confined to two additional runs.
export function metal(dir, player) {
  mkdirSync(dir, {recursive:true})
  for (const scene of scenes) {
    for (const block of blocks) {
      const args = ['--scene', scene, ...(!enabled(block) ? ['--no-water'] : []),
        ...(block.endsWith('profile') ? ['--bench', '--profile'] : ['--bench-frames'])]
      const result = execFileSync(player, args, {encoding:'utf8'})
      writeFileSync(join(dir, scene+'-'+block+'.txt'), result)
      console.log(scene, block, result.match(/^mean .+$/m)?.[0])
    }
  }
}

export function detail(dir, player) {
  mkdirSync(dir, {recursive:true})
  for (const scene of scenes) {
    const result = execFileSync(player, ['--scene', scene, '--bench', '--profile-detail'])
    writeFileSync(join(dir, scene+'.txt'), result)
  }
}
