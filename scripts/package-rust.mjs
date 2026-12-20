// J05 komutları ve eski Game.json biçimi de ortak paketleyiciyi kullanır.
import {prepare} from './projects/build.mjs'
import {readProject} from './projects/project.mjs'

const [source,mode] = process.argv.slice(2)
if (!source || source.startsWith('-') || process.argv.length > 4 ||
    ![undefined,'--app','--web'].includes(mode)) {
  throw Error('node scripts/package-rust.mjs PROJE [--app|--web]')
}
const project = readProject(source)
if (project.game.language !== 'rust') throw Error('Rust projesi seçin.')
const platforms = mode ? [mode === '--app' ? 'metal' : 'web'] : ['metal','web']
for (const path of await prepare(project,platforms)) console.log('Hazır · ' + path)
