// Both platforms execute exactly this self-contained JS bundle.
import { mkdir, rename, writeFile, copyFile } from 'node:fs/promises'
import { fileURLToPath } from 'node:url'
import * as esbuild from 'esbuild'
import ts from 'typescript'

await mkdir('dist', { recursive: true })
await copyFile('ts/host.js', 'dist/host.js')
await copyFile('licenses/audio/THIRD-PARTY.txt', 'dist/Luma-Audio-Licenses.txt')
await copyFile('licenses/physics/THIRD-PARTY.txt', 'dist/Luma-Physics-Licenses.txt')
await copyFile('licenses/ui/THIRD-PARTY.txt', 'dist/Luma-UI-Licenses.txt')

let published
let program
function checkTypes() {
  const config = ts.readConfigFile('ts/tsconfig.json', ts.sys.readFile)
  if (config.error) return [config.error]
  const { fileNames, options, errors } = ts.parseJsonConfigFileContent(config.config, ts.sys, 'ts')
  program = ts.createProgram(fileNames, options, undefined, program)
  return [...errors, ...ts.getPreEmitDiagnostics(program)]
}

const options = {
  entryPoints: ['ts/entry.ts'],
  platform: 'neutral',
  format: 'iife',
  globalName: '__game',
  footer: { js: '__game.default;' },
  bundle: true,
  target: 'es2022',
  write: false,
  plugins: [{
    name: 'typecheck-and-publish',
    setup(build) {
      build.onEnd(async ({ errors, outputFiles }) => {
        if (errors.length) return
        const diagnostics = checkTypes()
        if (diagnostics.length) {
          const text = ts.formatDiagnostics(diagnostics, {
            getCanonicalFileName: file => file,
            getCurrentDirectory: ts.sys.getCurrentDirectory,
            getNewLine: () => '\n',
          })
          return { errors: [{ text }] }
        }
        if (published === outputFiles[0].hash) return
        // A file watcher can run concurrently with the initial app build.
        const next = `dist/game-${process.pid}.tmp`
        await writeFile(next, outputFiles[0].contents)
        await rename(next, 'dist/game.js')
        published = outputFiles[0].hash
        console.log('Built dist/game.js')
      })
    },
  }],
}

export async function watchGame() {
  const build = await esbuild.context(options)
  try {
    await build.rebuild()
    await build.watch()
    return build
  } catch (error) {
    await build.dispose()
    throw error
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    if (process.argv.includes('--watch')) await watchGame()
    else await esbuild.build(options)
  } catch (error) {
    console.error(error.message)
    process.exitCode = 1
  }
}
