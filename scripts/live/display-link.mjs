// Apply only to the locked, disposable wgpu-hal copy built by build-metal.
// Keep wgpu's texture ownership, device queue, FIFO present and timestamp
// callbacks intact. Only the source of the CAMetalDrawable changes.
import assert from 'node:assert/strict'
import {execFileSync} from 'node:child_process'
import {join} from 'node:path'
import {createHash} from 'node:crypto'
import {readFileSync} from 'node:fs'

function edit(source, from, to) {
  assert.equal(source.split(from).length,2,'Check Metal HAL hook: '+from)
  return source.replace(from,to)
}

export function metalLink(metal) {
  metal=edit(metal,'pub struct Surface {',`
use core::ffi::c_void;
unsafe extern "C" {
    fn luma_link_start(layer: *mut c_void) -> *mut c_void;
    fn luma_link_stop(handle: *mut c_void);
    fn luma_link_take(handle: *mut c_void, target: *mut f64) -> *mut c_void;
    fn luma_link_watch(handle: *mut c_void, command: *mut c_void, target: f64);
}

// The surface mutex serializes access. Dropping the handle stops its
// run loop. The worker and in-flight callbacks own independent ARC refs.
struct LumaLink(*mut c_void);
impl Drop for LumaLink {
    fn drop(&mut self) { unsafe { luma_link_stop(self.0) } }
}

pub struct Surface {
    display_link: Mutex<Option<LumaLink>>,`)
  metal=edit(metal,'pub struct SurfaceTexture {','pub struct SurfaceTexture {\n    target: f64,')
  return edit(metal,'command_buffer.present_drawable(&texture.drawable);',`
                let owner = _surface.display_link.lock();
                let handle = owner.as_ref().expect("unconfigured Metal display link");
                unsafe { luma_link_watch(handle.0, command_buffer.as_ptr().cast(), texture.target) };
                command_buffer.present_drawable(&texture.drawable);`)
}

export function surfaceLink(surface) {
  surface=edit(surface,'render_layer: Mutex::new(layer),','display_link: Mutex::new(None),\n            render_layer: Mutex::new(layer),')
  surface=edit(surface,'let render_layer = self.render_layer.lock();\n        let framebuffer_only',
    'let render_layer = self.render_layer.lock();\n        self.display_link.lock().take();\n        let framebuffer_only')
  surface=edit(surface,'setAllowsNextDrawableTimeout:false','setAllowsNextDrawableTimeout:true')
  surface=edit(surface,'        Ok(())\n    }\n\n    unsafe fn unconfigure',`
        let handle = unsafe { super::luma_link_start(render_layer.as_ptr().cast()) };
        assert!(!handle.is_null(), "CAMetalDisplayLink unavailable");
        *self.display_link.lock() = Some(super::LumaLink(handle));
        Ok(())
    }

    unsafe fn unconfigure`)
  surface=edit(surface,'*self.swapchain_format.write() = None;',`self.display_link.lock().take();
        *self.swapchain_format.write() = None;`)
  surface=edit(surface,`        let render_layer = self.render_layer.lock();
        let (drawable, texture) = match autoreleasepool(|| {
            render_layer
                .next_drawable()
                .map(|drawable| (drawable.to_owned(), drawable.texture().to_owned()))
        }) {
            Some(pair) => pair,
            None => return Ok(None),
        };`,`        let mut target = 0.;
        let drawable = autoreleasepool(|| {
            let owner = self.display_link.lock();
            let handle = owner.as_ref()?;
            // luma_link_take transfers one retain count or returns null
            // on a bounded timeout. Never fall through to nextDrawable.
            let raw = unsafe { super::luma_link_take(handle.0, &mut target) };
            NonNull::new(raw).map(|p| unsafe { metal::MetalDrawable::from_ptr(p.as_ptr().cast()) })
        });
        let Some(drawable) = drawable else { return Ok(None) };
        let texture = drawable.texture().to_owned();`)
  return edit(surface,'let suf_texture = super::SurfaceTexture {',`if texture.width() != extent.width as u64 || texture.height() != extent.height as u64 {
            return Ok(None);
        }
        let suf_texture = super::SurfaceTexture {
            target,`)
}

export function compileLink(root,work) {
  // Cargo only sees the linker argument. Change the object name when
  // the native probe changes to prevent silent reuse of an older binary.
  const source=join(root,'scripts/live/display-link.m')
  const id=createHash('sha256').update(readFileSync(source)).digest('hex')
  const object=join(work,'display-link-'+id+'.o')
  execFileSync('xcrun',['clang','-O2','-Wall','-Werror','-fobjc-arc','-mmacosx-version-min=14',
    '-c',source,'-o',object],{stdio:'inherit'})
  return ['-C','link-arg='+object,'-C','link-arg=-mmacosx-version-min=14.0']
}
