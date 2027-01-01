// H01 · Ölçüm oyuncusunu derler. Normal oyuncuyu, Cargo kayıt defterini ve
// projenin bağımlılık kilidini değiştirmez. Ölçümü kendiliğinden başlatmaz.
import {compileLink,metalLink,surfaceLink} from './display-link.mjs'
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { copyFileSync, cpSync, existsSync, lstatSync, mkdirSync, readFileSync, readlinkSync, symlinkSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

assert.equal(process.platform, 'darwin', 'H01 Metal ölçümü macOS gerektirir')
const player = process.argv.includes('--player')
const editor = process.argv.includes('--editor')
assert.ok(!editor || !player)
const linkProbe = process.argv.includes('--display-link')
assert(!linkProbe || editor || player)
const bin = editor ? 'luma-drive' : player ? 'luma-pairs' : 'luma-live'
const root = fileURLToPath(new URL('../../', import.meta.url))
const out = join(root, linkProbe ? '.tools/h16-link' : '.tools/h01')
const work = join(out, 'metal-build')
const target = join(root, 'target')
const manifest = join(work, 'Cargo.toml')
const host = execFileSync('rustc', ['-vV'], { encoding: 'utf8' }).match(/^host: (.+)$/m)[1]
const metadata = JSON.parse(execFileSync('cargo', [
  'metadata', '--format-version', '1', '--offline', '--locked', '--filter-platform', host,
], { cwd: root, encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 }))
const packages = metadata.packages.filter(p => p.name === 'wgpu-hal')
assert.equal(packages.length, 1)
const [hal] = packages
assert.equal(hal.version, '26.0.6', 'Metal sunum yolunu yeni wgpu-hal sürümüyle yeniden doğrulayın')
assert.ok(hal.source.startsWith('registry+'))
const registry = dirname(hal.manifest_path)
const local = join(work, 'wgpu-hal')
const read = file => readFileSync(file, 'utf8')
function update(file, text) {
  const existing = lstatSync(file, { throwIfNoEntry: false })
  if (existing) {
    assert.ok(existing.isFile(), file)
    if (read(file) === text) return
  }
  writeFileSync(file, text)
}

mkdirSync(work, { recursive: true })
assert.ok(lstatSync(work).isDirectory())
for (const name of ['src', 'assets', 'docs', 'examples', 'tests', 'ts', 'scripts']) {
  const link = join(work, name)
  const source = join(root, name)
  if (!lstatSync(link, { throwIfNoEntry: false })) symlinkSync(source, link, 'dir')
  assert.equal(resolve(work, readlinkSync(link)), source)
}
if (!existsSync(local)) cpSync(registry, local, { recursive: true })
assert.ok(lstatSync(local).isDirectory())
assert.equal(read(join(local, 'Cargo.toml')), read(hal.manifest_path))

// wgpu-hal 26.0.6 (MIT / Apache-2.0) kendi metal ve block bağlarını kullanır.
// Kuyruk kilidi altındaki sıra numarası, geri çağrılar farklı sırayla gelse de
// ilgili oyuncu karesini belirler. Blok yalnız numarayı tutar, drawable'ı tutmaz.
const source = 'src/metal/mod.rs'
let metal = read(join(registry, source))
// The editor submits scene and UI work separately. Time every actual command
// buffer before present, never just the empty presentation or fence buffer.
// One ordered queue, one surface, no frame generation in this experiment.
if (editor) {
  const queue = 'impl crate::Queue for Queue {'
  const commit = '                cmd_buffer.raw.commit();'
  assert.equal(metal.split(queue).length, 2)
  assert.equal(metal.split(commit).length, 2)
  metal = metal.replace(queue, `static NEXT_PRESENT: atomic::AtomicUsize = atomic::AtomicUsize::new(0);

${queue}`).replace(commit, `                use objc::{msg_send, sel, sel_impl};
                unsafe extern "C" {
                    fn luma_gpu_pending(id: usize) -> bool;
                    fn luma_gpu_done(id: usize, start: f64, end: f64);
                }
                let id = NEXT_PRESENT.load(atomic::Ordering::Relaxed);
                if unsafe { luma_gpu_pending(id) } {
                    let handler = block::ConcreteBlock::new(move |cmd: &metal::CommandBufferRef| {
                        // SAFETY: macOS 10.15+, MTLCommandBuffer host time, seconds.
                        // Query only inside its completion callback.
                        let start: f64 = unsafe { msg_send![cmd, GPUStartTime] };
                        let end: f64 = unsafe { msg_send![cmd, GPUEndTime] };
                        unsafe { luma_gpu_done(id, start, end) };
                    }).copy();
                    cmd_buffer.raw.add_completed_handler(&handler);
                }
${commit}`)
}
if(linkProbe)metal = metalLink(metal)
const marker = '            command_buffer.set_label("(wgpu internal) Present");'
assert.equal(metal.split(marker).length, 2)
update(join(local, source), metal.replace(marker, marker + `

            unsafe extern "C" {
                fn luma_presented(id: usize, seconds: f64);
            }
            ${editor ? '' : 'static NEXT_PRESENT: atomic::AtomicUsize = atomic::AtomicUsize::new(0);'}
            let id = NEXT_PRESENT.fetch_add(1, atomic::Ordering::Relaxed);
            let handler = block::ConcreteBlock::new(move |drawable: &metal::DrawableRef| {
                // SAFETY: only test probes link this HAL copy. Its callback
                // accepts concurrent delivery and preserves Metal's zero timestamp.
                unsafe { luma_presented(id, drawable.presented_time()) };
            }).copy();
            texture.drawable.add_presented_handler(&handler);`))

// Only the instrumented editor can compare the two CAMetalLayer pool sizes.
// Keep the same engine, Fifo mode, device queue, assets and camera. Read back
// the layer value so a rejected setting cannot masquerade as a comparison.
const surfaceFile = 'src/metal/surface.rs'
let surface = read(join(registry, surfaceFile))
if(linkProbe)surface = surfaceLink(surface)
const count = 'render_layer.set_maximum_drawable_count(config.maximum_frame_latency as u64 + 1);'
assert.equal(surface.split(count).length, 2)
update(join(local, surfaceFile), editor ? surface.replace(count, `if let Some(value) = std::env::var_os("LUMA_PROBE_DRAWABLES") {
            let measured = match value.to_str() {
                Some("2") => 2,
                Some("3") => 3,
                _ => panic!("LUMA_PROBE_DRAWABLES must be 2 or 3"),
            };
            render_layer.set_maximum_drawable_count(measured);
            eprintln!("LUMA_PROBE_DRAWABLES={}", render_layer.maximum_drawable_count());
        } else {
            ${count}
        }`) : surface)

// Ölçüm callback'i yalnız yürütülebilir dosyadadır. Ayrı bir cdylib üretme.
// Cargo'ya kayıtlı sürümün yerel kopyasını kullanmasını söyle.
const project = read(join(root, 'Cargo.toml'))
assert.ok(project.includes('crate-type = ["cdylib", "rlib"]'))
update(manifest, project.replace('[package]', '[package]\nautobins = false')
  .replace('default-run = "luma-engine"', `default-run = "${editor ? "luma-drive" : "luma-live"}"`)
  .replace('crate-type = ["cdylib", "rlib"]', 'crate-type = ["rlib"]') + `
[[bin]]
name = "${editor ? 'luma-drive' : 'luma-live'}"
path = "src/main.rs"

[[bin]]
name = "luma-pairs"
path = "src/frame_pairs.rs"

[patch.crates-io]
wgpu-hal = { path = "wgpu-hal" }
`)
// Yerel yol bağımlılığının source ve checksum alanları yok. Diğer tüm
// satırları koru, farklı bir çözüm gerektiren derlemeyi --locked durdursun.
const lock = read(join(root, 'Cargo.lock'))
const id = `name = "wgpu-hal"\nversion = "${hal.version}"`
const checksum = 'a8d0e67224cc7305b3b4eb2cc57ca4c4c3afc665c1d1bee162ea806e19c47bdd'
const entry = `${id}\nsource = "${hal.source}"\nchecksum = "${checksum}"`
assert.ok(lock.includes(entry))
update(join(work, 'Cargo.lock'), lock.replace(entry, id))

execFileSync('cargo', [
  'rustc', '--release', '--offline', '--locked', '--manifest-path', manifest,
  '--target-dir', target, '--bin', bin, '--features', editor ? 'live-check,editor' : 'live-check',
  '--', '--cfg', editor ? 'luma_editor_check' : 'luma_presented',
  ...(linkProbe ? compileLink(root, work) : []),
], { cwd: root, stdio: 'inherit' })
copyFileSync(join(target, 'release', bin), join(out, bin))
console.log(`${editor ? 'H16' : player ? 'H14' : 'H01'} · Metal sunum ölçümü için .tools/${linkProbe ? 'h16-link' : 'h01'}/${bin} hazır.`)
