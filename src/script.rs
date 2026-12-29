//! Apple JavaScriptCore host. A bundle evaluates to a factory taking a JSON
//! snapshot and scene slot. Its callback takes a frame, or no arguments to save.
use std::{
    ffi::{CString, c_char, c_void},
    fs,
    path::Path,
    ptr::null_mut,
    time::{Duration, Instant, SystemTime},
};

const BUNDLE: &str = "dist/game.js";

pub struct Script {
    current: Vm,
    slot: u8,
    modified: SystemTime,
    last_check: Instant,
    watch: bool,
    #[cfg(feature = "editor")]
    pub editor_revision: String,
    /// Rejected candidate digest and error, distinct from the VM still on screen.
    #[cfg(feature = "editor")]
    pub editor_rejected: Option<(String, String)>,
}

impl Script {
    pub fn new() -> Result<Self, String> {
        Self::with_scene(0)
    }

    pub(crate) fn project(
        packaged: bool,
        slot: Option<&crate::checkpoint::Slot>,
    ) -> Result<Self, String> {
        let mut script = Self::load(0, slot.and_then(|s| s.read()))?;
        script.watch = !packaged;
        Ok(script)
    }

    pub(crate) fn bind_input(&mut self, bindings: String) {
        self.current.bindings = Some(bindings);
        self.current.send_bindings.set(true);
    }

    pub(crate) fn acknowledge(&mut self, record: String, ok: bool) {
        if ok {
            self.current.checkpoint = Some(record);
        }
        self.current.ack = Some(if ok { "ok" } else { "error" });
    }

    pub fn slot(&self) -> u8 {
        self.slot
    }

    pub fn with_scene(slot: u8) -> Result<Self, String> {
        Self::load(slot, None)
    }

    fn load(slot: u8, checkpoint: Option<String>) -> Result<Self, String> {
        let path = Path::new(BUNDLE);
        let modified = modified(path)?;
        let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
        Ok(Self {
            current: Vm::with_save(&source, "{}", slot, checkpoint)?,
            slot,
            modified,
            last_check: Instant::now(),
            watch: true,
            #[cfg(feature = "editor")]
            editor_rejected: None,
            #[cfg(feature = "editor")]
            editor_revision: crate::editor_scene::revision(source.as_bytes()),
        })
    }

    pub fn frame(&mut self, dt: f32, time: f32, input: [f32; 4]) -> Result<Vec<f32>, String> {
        self.frame_with_input(dt, time, input, [0., -1., -1., 0.])
    }

    /// The four extra values carry WASD, normalized pointer X/Y and primary button flags.
    pub fn frame_with_input(
        &mut self,
        dt: f32,
        time: f32,
        input: [f32; 4],
        extra: [f32; 4],
    ) -> Result<Vec<f32>, String> {
        self.frame_with_hit(dt, time, input, extra, None)
    }

    /// A click on a model adds one optional "id:node:name" argument to the tick.
    pub fn frame_with_hit(
        &mut self,
        dt: f32,
        time: f32,
        input: [f32; 4],
        extra: [f32; 4],
        hit: Option<&str>,
    ) -> Result<Vec<f32>, String> {
        self.frame_with_ui(dt, time, input, extra, hit, None)
    }

    /// Aynı kare çağrısının son argümanı, o anki arayüzün toplu eylemleridir.
    pub fn frame_with_ui(
        &mut self,
        dt: f32,
        time: f32,
        input: [f32; 4],
        extra: [f32; 4],
        hit: Option<&str>,
        events: Option<&str>,
    ) -> Result<Vec<f32>, String> {
        self.frame_with_feedback(dt, time, input, extra, [hit, events, None])
    }

    /// Optional hit, UI actions and completed character pose. A save acknowledgement
    /// follows only on the next accepted tick. Reload candidates start from disk state.
    pub fn frame_with_feedback(
        &mut self,
        dt: f32,
        time: f32,
        input: [f32; 4],
        extra: [f32; 4],
        feedback: [Option<&str>; 3],
    ) -> Result<Vec<f32>, String> {
        self.frame_with_actions(dt, time, input, extra, feedback, None)
    }
    pub fn frame_with_actions(
        &mut self,
        dt: f32,
        time: f32,
        input: [f32; 4],
        extra: [f32; 4],
        [hit, events, pose]: [Option<&str>; 3],
        actions: Option<&str>,
    ) -> Result<Vec<f32>, String> {
        let [x, y, z, w] = input;
        let [keys, px, py, buttons] = extra;
        let args = [dt, time, x, y, z, w, keys, px, py, buttons];
        if self.watch && self.last_check.elapsed() >= Duration::from_millis(150) {
            self.last_check = Instant::now();
            let path = Path::new(BUNDLE);
            if let Ok(stamp) = modified(path)
                && stamp != self.modified
            {
                self.modified = stamp;
                // Seçim ve arayüz eylemleri eski VM'ye ait. Aday bunları alamaz.
                match fs::read_to_string(path)
                    .map_err(|e| e.to_string())
                    .and_then(|source| self.reload_with_actions(&source, args, actions))
                {
                    Ok(commands) => {
                        eprintln!("Reloaded {BUNDLE}");
                        return Ok(commands);
                    }
                    Err(error) => eprintln!("Kept previous game: {error}"),
                }
            }
        }
        let ack = self.current.ack.take();
        self.current.frame_with_feedback(
            args,
            [
                hit.filter(|_| buttons as u8 & 1 != 0),
                events.filter(|s| !s.is_empty()),
                pose,
                ack,
                actions,
            ],
        )
    }

    #[cfg(feature = "editor")]
    pub fn editor_first_packet(&self) -> Result<Vec<f32>, String> {
        self.current
            .first_packet([0., 0., 0., 0., 0., 0., 0., -1., -1., 0.], None)
    }

    #[cfg(feature = "editor")]
    pub fn editor_changed(&self) -> bool {
        modified(Path::new(BUNDLE)).is_ok_and(|stamp| stamp != self.modified)
    }

    // While editing, keep the VM frozen. Only evaluate a replacement bundle
    // when the disk version changes and the document can be safely rebound.
    #[cfg(feature = "editor")]
    pub fn editor_refresh(&mut self) -> Result<Vec<f32>, String> {
        if self.last_check.elapsed() >= Duration::from_millis(200) {
            self.last_check = Instant::now();
            let path = Path::new(BUNDLE);
            let stamp = modified(path)?;
            if stamp != self.modified {
                self.modified = stamp;
                let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
                if crate::editor_scene::revision(source.as_bytes()) != self.editor_revision {
                    return self.reload(&source, [0., 0., 0., 0., 0., 0., 0., -1., -1., 0.]);
                }
                self.editor_rejected = None;
            }
        }
        Ok(Vec::new())
    }

    #[cfg(any(feature = "editor", test))]
    fn reload<const N: usize>(&mut self, source: &str, args: [f32; N]) -> Result<Vec<f32>, String> {
        self.reload_with_actions(source, args, None)
    }

    fn reload_with_actions<const N: usize>(
        &mut self,
        source: &str,
        args: [f32; N],
        actions: Option<&str>,
    ) -> Result<Vec<f32>, String> {
        let result = self.try_reload(source, args, actions);
        #[cfg(feature = "editor")]
        {
            self.editor_rejected = result.as_ref().err().map(|error| {
                (
                    crate::editor_scene::revision(source.as_bytes()),
                    error.clone(),
                )
            });
        }
        result
    }

    fn try_reload<const N: usize>(
        &mut self,
        source: &str,
        args: [f32; N],
        actions: Option<&str>,
    ) -> Result<Vec<f32>, String> {
        // Give the candidate its own VM, including its own mutable state.
        let mut candidate = Vm::with_save(
            source,
            &self.current.save()?,
            self.slot,
            self.current.checkpoint.clone(),
        )?;
        // A new VM receives the project mappings before its first update. Do not
        // take them away from the previous VM if the candidate is rejected.
        candidate.bindings.clone_from(&self.current.bindings);
        candidate.send_bindings.set(candidate.bindings.is_some());
        let commands = candidate.first_packet(args, actions)?;
        #[cfg(feature = "editor")]
        {
            self.editor_revision = crate::editor_scene::revision(source.as_bytes());
        }
        self.current = candidate;
        Ok(commands)
    }
}

fn modified(path: &Path) -> Result<SystemTime, String> {
    fs::metadata(path)
        .and_then(|meta| meta.modified())
        .map_err(|error| format!("{}: {error}. Run `npm run build` first.", path.display()))
}

// Opaque references from JavaScriptCore's C API. A Vm is thread-local. No
// value escapes its context, including during replacement of the game.
type Context = *mut c_void;
type Value = *mut c_void;
type JsString = *mut c_void;
const FLOAT32_ARRAY: u32 = 7; // kJSTypedArrayTypeFloat32Array in JSValueRef.h

#[link(name = "JavaScriptCore", kind = "framework")]
unsafe extern "C" {
    fn JSGlobalContextCreate(class: Value) -> Context;
    fn JSGlobalContextRelease(ctx: Context);
    fn JSStringCreateWithUTF8CString(text: *const c_char) -> JsString;
    fn JSStringCreateWithCharacters(chars: *const u16, len: usize) -> JsString;
    fn JSStringGetMaximumUTF8CStringSize(text: JsString) -> usize;
    fn JSStringGetUTF8CString(text: JsString, bytes: *mut u8, size: usize) -> usize;
    fn JSStringRelease(text: JsString);
    fn JSEvaluateScript(
        ctx: Context,
        code: JsString,
        this: Value,
        url: JsString,
        line: i32,
        exception: *mut Value,
    ) -> Value;
    fn JSValueToStringCopy(ctx: Context, value: Value, exception: *mut Value) -> JsString;
    fn JSValueMakeString(ctx: Context, text: JsString) -> Value;
    fn JSValueMakeUndefined(ctx: Context) -> Value;
    fn JSValueMakeNumber(ctx: Context, number: f64) -> Value;
    fn JSValueIsObject(ctx: Context, value: Value) -> bool;
    fn JSObjectIsFunction(ctx: Context, value: Value) -> bool;
    fn JSObjectCallAsFunction(
        ctx: Context,
        function: Value,
        this: Value,
        count: usize,
        args: *const Value,
        exception: *mut Value,
    ) -> Value;
    fn JSValueProtect(ctx: Context, value: Value);
    fn JSValueUnprotect(ctx: Context, value: Value);
    fn JSValueGetTypedArrayType(ctx: Context, value: Value, exception: *mut Value) -> u32;
    fn JSObjectGetTypedArrayLength(ctx: Context, value: Value, exception: *mut Value) -> usize;
    fn JSObjectGetTypedArrayBytesPtr(
        ctx: Context,
        value: Value,
        exception: *mut Value,
    ) -> *const f32;
}

struct Vm {
    ctx: Context,
    tick: Value,
    checkpoint: Option<String>,
    ack: Option<&'static str>,
    bindings: Option<String>,
    send_bindings: std::cell::Cell<bool>,
}

impl Drop for Vm {
    fn drop(&mut self) {
        // SAFETY: this VM uniquely owns its context and the single protection.
        unsafe {
            if !self.tick.is_null() {
                JSValueUnprotect(self.ctx, self.tick);
            }
            JSGlobalContextRelease(self.ctx);
        }
    }
}

impl Vm {
    #[cfg(any(test, feature = "diagnostics"))]
    fn start(source: &str, state: &str, slot: u8) -> Result<Self, String> {
        Self::with_save(source, state, slot, None)
    }

    fn with_save(
        source: &str,
        state: &str,
        slot: u8,
        checkpoint: Option<String>,
    ) -> Result<Self, String> {
        let source = CString::new(source).map_err(|e| e.to_string())?;
        let state = CString::new(state).map_err(|e| e.to_string())?;
        // SAFETY: all strings are NUL-terminated and copied into JavaScriptCore.
        // Only callable JS objects become entry points.
        unsafe {
            let ctx = JSGlobalContextCreate(null_mut());
            if ctx.is_null() {
                return Err("JavaScriptCore context creation failed".into());
            }
            let mut vm = Vm {
                ctx,
                tick: null_mut(),
                checkpoint,
                ack: None,
                bindings: None,
                send_bindings: Default::default(),
            };
            let code = JSStringCreateWithUTF8CString(source.as_ptr());
            let mut exception = null_mut();
            // JSC'nin yığın izinde kaynak satırını vermesi için tanı paketini adlandır.
            #[cfg(feature = "diagnostics")]
            let url = JSStringCreateWithUTF8CString(c"luma-game.js".as_ptr());
            #[cfg(not(feature = "diagnostics"))]
            let url = null_mut();
            let factory = JSEvaluateScript(ctx, code, null_mut(), url, 1, &mut exception);
            #[cfg(feature = "diagnostics")]
            JSStringRelease(url);
            JSStringRelease(code);
            let init = vm.check_function(factory, exception)?;
            // Stack-local references are rooted by JSC. Only the long-lived
            // callback leaves this stack frame and needs explicit protection.
            let text = JSStringCreateWithUTF8CString(state.as_ptr());
            let snapshot = JSValueMakeString(ctx, text);
            JSStringRelease(text);
            let index = JSValueMakeNumber(ctx, slot.into());
            let tick = if let Some(record) = &vm.checkpoint {
                let checkpoint = vm.string(record)?;
                vm.call(init, &[snapshot, index, checkpoint])?
            } else {
                vm.call(init, &[snapshot, index])?
            };
            vm.tick = vm.check_function(tick, null_mut())?;
            JSValueProtect(ctx, vm.tick);
            Ok(vm)
        }
    }

    fn check_function(&self, value: Value, exception: Value) -> Result<Value, String> {
        self.check(value, exception)?;
        // SAFETY: JSObjectIsFunction requires a JS object, checked first.
        if unsafe { JSValueIsObject(self.ctx, value) && JSObjectIsFunction(self.ctx, value) } {
            Ok(value)
        } else {
            Err("Game bundle must provide a callable entry point".into())
        }
    }

    fn check(&self, value: Value, exception: Value) -> Result<Value, String> {
        if !exception.is_null() {
            return Err(self.stringify(exception)?);
        }
        if value.is_null() {
            return Err("JavaScriptCore returned no value".into());
        }
        Ok(value)
    }

    fn stringify(&self, value: Value) -> Result<String, String> {
        // SAFETY: the temporary copy is released after serialization.
        unsafe {
            let text = JSValueToStringCopy(self.ctx, value, null_mut());
            if text.is_null() {
                return Err("JavaScript value could not be converted to text".into());
            }
            let mut bytes = vec![0; JSStringGetMaximumUTF8CStringSize(text)];
            let len = JSStringGetUTF8CString(text, bytes.as_mut_ptr(), bytes.len());
            JSStringRelease(text);
            bytes.truncate(len.saturating_sub(1));
            Ok(String::from_utf8_lossy(&bytes).into_owned())
        }
    }

    fn call(&self, function: Value, args: &[Value]) -> Result<Value, String> {
        // SAFETY: both call sites supply previously checked functions, plus
        // stack-local argument slots from the same context.
        let mut exception = null_mut();
        let result = unsafe {
            JSObjectCallAsFunction(
                self.ctx,
                function,
                null_mut(),
                args.len(),
                args.as_ptr(),
                &mut exception,
            )
        };
        self.check(result, exception)
    }

    fn save(&self) -> Result<String, String> {
        self.stringify(self.call(self.tick, &[])?)
    }

    // The complete first packet must be valid before replacing the live VM.
    fn first_packet<const N: usize>(
        &self,
        args: [f32; N],
        actions: Option<&str>,
    ) -> Result<Vec<f32>, String> {
        let commands = self.frame_with_feedback(args, [None, None, None, None, actions])?;
        crate::scene::Scene::validate_reload(&commands)?;
        Ok(commands)
    }

    #[cfg(test)]
    fn frame<const N: usize>(&self, values: [f32; N]) -> Result<Vec<f32>, String> {
        self.frame_with_feedback(values, [None; 5])
    }

    fn string(&self, value: &str) -> Result<Value, String> {
        // JSStringCreateWithCharacters copies UTF-16 by length, including NUL and surrogate pairs.
        let units: Vec<u16> = value.encode_utf16().collect();
        unsafe {
            let text = JSStringCreateWithCharacters(units.as_ptr(), units.len());
            if text.is_null() {
                return Err("JavaScriptCore argument string creation failed".into());
            }
            let arg = JSValueMakeString(self.ctx, text);
            JSStringRelease(text);
            Ok(arg)
        }
    }

    fn frame_with_feedback<const N: usize>(
        &self,
        values: [f32; N],
        feedback: [Option<&str>; 5],
    ) -> Result<Vec<f32>, String> {
        const { assert!(N <= 10) };
        // SAFETY: the engine ABI accepts only Float32Array. The backing store
        // pointer is borrowed until the next JSC call, so copy it immediately.
        unsafe {
            let mut args = [null_mut(); 16];
            for (dest, value) in args.iter_mut().zip(values) {
                *dest = JSValueMakeNumber(self.ctx, value.into());
            }
            let bindings = if self.send_bindings.get() {
                self.bindings.as_deref()
            } else {
                None
            };
            let extras = if bindings.is_some() {
                6
            } else {
                feedback
                    .iter()
                    .rposition(Option::is_some)
                    .map_or(0, |i| i + 1)
            };
            for (i, value) in feedback
                .into_iter()
                .chain([bindings])
                .take(extras)
                .enumerate()
            {
                args[N + i] = match value {
                    Some(text) => self.string(text)?,
                    None => JSValueMakeUndefined(self.ctx),
                };
            }
            let result = self.call(self.tick, &args[..N + extras])?;
            self.send_bindings.set(false);
            if JSValueGetTypedArrayType(self.ctx, result, null_mut()) != FLOAT32_ARRAY {
                return Err("Game must return a Float32Array".into());
            }
            let len = JSObjectGetTypedArrayLength(self.ctx, result, null_mut());
            if len == 0 {
                return Ok(Vec::new());
            }
            let data = JSObjectGetTypedArrayBytesPtr(self.ctx, result, null_mut());
            if data.is_null() {
                return Err("Command buffer is detached".into());
            }
            Ok(std::slice::from_raw_parts(data, len).to_vec())
        }
    }
}

/// Geliştirme oturumu yalnız istek geldiğinde ilerler. Aday VM ve ilk
/// paket normal sıcak yenilemeyle aynı denetimlerden geçer. Başarısız
/// adayın durumunu sonraki denemeye taşımak için bir neden yok.
#[cfg(feature = "diagnostics")]
#[derive(Default)]
pub struct DiagnosticSession(Option<Vm>);

#[cfg(feature = "diagnostics")]
impl DiagnosticSession {
    pub fn attempt(
        &mut self,
        source: &str,
        slot: u8,
        steps: u32,
        mut draw: impl FnMut(&[f32]) -> Result<Option<String>, String>,
    ) -> Result<(), String> {
        let state = self
            .0
            .as_ref()
            .map(Vm::save)
            .transpose()?
            .unwrap_or_else(|| "{}".to_string());
        let candidate = Vm::start(source, &state, slot)?;
        let dt = 1. / 60.;
        let mut pose: Option<String> = None;
        for i in 0..steps {
            let args = [dt, i as f32 * dt, 0., 0., 0., 0., 0., -1., -1., 0.];
            let packet = if i == 0 {
                candidate.first_packet(args, None)?
            } else {
                candidate.frame_with_feedback(args, [None, None, pose.as_deref(), None, None])?
            };
            pose = draw(&packet)?;
        }
        self.0 = Some(candidate);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standalone_feedback_keeps_confirmed_record_separate_from_hot_state() {
        let source = r#"(s, slot, record) => {
            const data = JSON.parse(record);
            if (data.title !== 'Güneş 🌊' || JSON.parse(s).n !== 7) throw Error('lost state');
            return (...args) => {
                if (args.length===0) return s;
                const out=new Float32Array(16);
                if(args.length>10) out.set([args.length,
                  Number(args[10]===undefined && args[11]===undefined),
                  Number(JSON.parse(args[12])[0]===100000.0000007),
                  Number(args[13]==='ok'),Number(args[13]==='error')]);
                return out;
            }
        }"#;
        let record = r#"{"title":"Güneş 🌊"}"#;
        let mut script = Script {
            current: Vm::with_save(source, r#"{"n":7}"#, 0, Some(record.into())).unwrap(),
            slot: 0,
            modified: SystemTime::now(),
            last_check: Instant::now(),
            watch: false,
            #[cfg(feature = "editor")]
            editor_rejected: None,
            #[cfg(feature = "editor")]
            editor_revision: crate::editor_scene::revision(source.as_bytes()),
        };
        let frame = |s: &mut Script| {
            s.frame_with_feedback(
                0.,
                0.,
                [0.; 4],
                [0.; 4],
                [None, None, Some("[100000.0000007,0,0,0,true]")],
            )
            .unwrap()
        };
        assert_eq!(&frame(&mut script)[..5], &[13., 1., 1., 0., 0.]);
        script.acknowledge(record.into(), true);
        assert_eq!(&frame(&mut script)[..5], &[14., 1., 1., 1., 0.]);
        assert_eq!(&frame(&mut script)[..5], &[13., 1., 1., 0., 0.]);
        script.acknowledge("{}".into(), false);
        assert!(
            script
                .reload("() => () => {throw Error('broken')}", [0.; 10])
                .is_err()
        );
        assert_eq!(&frame(&mut script)[..5], &[14., 1., 1., 0., 1.]);
        assert_eq!(script.reload(source, [0.; 10]).unwrap(), [0.; 16]);
        assert_eq!(script.current.save().unwrap(), r#"{"n":7}"#);
        assert_eq!(script.current.checkpoint.as_deref(), Some(record));
    }

    #[test]
    fn named_input_bindings_reach_each_new_vm_once() {
        let source = r#"() => (...args) => {
            if (!args.length) return '{}'
            const mapping = JSON.parse(args[15] ?? '{}')
            if (mapping.steer?.[0].source !== 'KeyJ') throw Error('Missing mappings')
            return new Float32Array(16)
        }"#;
        let mut script = Script {
            #[cfg(feature = "editor")]
            editor_rejected: None,
            #[cfg(feature = "editor")]
            editor_revision: String::new(),
            current: Vm::start(source, "{}", 0).unwrap(),
            slot: 0,
            modified: SystemTime::now(),
            last_check: Instant::now(),
            watch: false,
        };
        script.bind_input(r#"{"steer":[{"source":"KeyJ"}]}"#.into());
        assert!(script.current.frame([0.; 10]).is_ok());
        assert!(script.current.frame([0.; 10]).is_err());
        assert!(
            script
                .reload("() => () => {throw Error('broken')}", [0.; 10])
                .is_err()
        );
        let next = source.replace("return new Float32Array(16)",
            "if (JSON.parse(args[14]).steer[0] !== -1) throw Error('held input lost'); return new Float32Array(16)");
        assert_eq!(
            script
                .reload_with_actions(&next, [0.; 10], Some(r#"{"steer":[-1,0]}"#))
                .unwrap(),
            [0.; 16]
        );
        assert!(script.current.frame([0.; 10]).is_err());
    }

    #[test]
    fn ui_actions_follow_the_optional_hit_in_one_jsc_call() {
        let source = r#"() => (...args) => new Float32Array([
            args.length, Number(args[10] === undefined),
            Number(args[10] === '1:7:son'),
            Number(JSON.parse(args[11] || '[]')[0]?.id === 'ölçü🎮')
        ])"#;
        let mut script = Script {
            #[cfg(feature = "editor")]
            editor_rejected: None,
            #[cfg(feature = "editor")]
            editor_revision: String::new(),
            current: Vm::start(source, "{}", 0).unwrap(),
            slot: 0,
            modified: SystemTime::now(),
            last_check: Instant::now(),
            watch: false,
        };
        let mut tick = |flags, events| {
            script
                .frame_with_ui(
                    0.,
                    0.,
                    [0.; 4],
                    [0., 0., 0., flags],
                    Some("1:7:son"),
                    events,
                )
                .unwrap()
        };
        let events = Some(r#"[{"id":"ölçü🎮","value":1}]"#);
        assert_eq!(tick(0., events), [12., 1., 0., 1.]);
        assert_eq!(tick(1., events), [12., 0., 1., 1.]);
        assert_eq!(tick(0., Some("")), [10., 1., 0., 0.]);
    }

    #[test]
    fn only_a_clicked_hit_appends_an_intact_string_to_the_tick() {
        let source = r#"() => (...args) => new Float32Array([
            args.length, Number(args[10] === '2:44:İç:\u0000kapı🚙')
        ])"#;
        let mut script = Script {
            current: Vm::start(source, "{}", 1).unwrap(),
            slot: 1,
            modified: SystemTime::now(),
            last_check: Instant::now(),
            watch: true,
            #[cfg(feature = "editor")]
            editor_rejected: None,
            #[cfg(feature = "editor")]
            editor_revision: crate::editor_scene::revision(source.as_bytes()),
        };
        let mut tick = |flags, hit| {
            script.last_check = Instant::now();
            script
                .frame_with_hit(0., 0., [0.; 4], [0., 0.4, 0.5, flags], hit)
                .unwrap()
        };
        let hit = Some("2:44:İç:\0kapı🚙");
        assert_eq!(tick(2., hit), [10., 0.]); // Drag only.
        assert_eq!(tick(1., None), [10., 0.]); // Miss.
        assert_eq!(tick(1., hit), [11., 1.]);
        assert_eq!(tick(0., None), [10., 0.]);
        assert_eq!(tick(3., hit), [11., 1.]); // A new drag followed the click.
    }

    #[test]
    #[ignore = "requires the built game bundle"]
    fn walk_uses_the_same_movement_edges_after_hot_reload() {
        use crate::scene::Scene;
        let mut script = Script::with_scene(21).unwrap();
        let mut scene = Scene::default();
        let dt = 1. / 60.;
        let forward = [1., -1., -1., 0.];
        let initial = script.frame_with_input(dt, 0., [0.; 4], forward).unwrap();
        scene.apply(&initial).unwrap();
        assert!(scene.wants_movement);
        for i in 1..121 {
            let packet = script
                .frame_with_input(dt, i as f32 * dt, [0.; 4], forward)
                .unwrap();
            assert!(packet.is_empty());
            scene.update_view([0.; 4], dt);
        }
        let pose = scene.physics.as_ref().unwrap().character().unwrap();
        assert!(pose.feet.z < -80002.9 && pose.feet.y > 0.25, "{pose:?}");
        let stop = script.frame(dt, 3., [0.; 4]).unwrap();
        assert_eq!(stop[..4], [15., 0., 0., 0.]);
        script.modified = SystemTime::UNIX_EPOCH;
        script.last_check = Instant::now() - Duration::from_secs(1);
        let reloaded = script.frame_with_input(dt, 4., [0.; 4], forward).unwrap();
        assert_eq!(reloaded, initial);
        scene.apply(&reloaded).unwrap();
        assert!(scene.controlled_avatar().is_some());
    }

    #[test]
    #[ignore = "requires the built game bundle"]
    fn car_paints_the_clicked_node_once_and_drops_old_hits_on_reload() {
        let mut script = Script::with_scene(1).unwrap();
        let dt = 1. / 60.;
        let click = [0., 0.5, 0.5, 1.];
        let hood = Some("2:44:BodyHood");
        let start = script.frame(dt, 0., [0.; 4]).unwrap();
        let paint = script.frame_with_hit(dt, dt, [0.; 4], click, hood).unwrap();
        assert_eq!(paint.len(), 16);
        assert_eq!(paint[..4], [13., 2., 44., 1.]);
        assert!(
            script
                .frame_with_input(dt, 2. * dt, [0.; 4], click)
                .unwrap()
                .is_empty()
        );
        let clear = script
            .frame_with_hit(dt, 3. * dt, [0.; 4], click, hood)
            .unwrap();
        assert_eq!(clear[..4], [13., 2., 44., 0.]);

        script.modified = SystemTime::UNIX_EPOCH;
        script.last_check = Instant::now() - Duration::from_secs(1);
        let reloaded = script
            .frame_with_hit(dt, 4. * dt, [0.; 4], click, hood)
            .unwrap();
        assert_eq!(reloaded, start);
    }

    #[test]
    #[ignore = "requires the built game bundle"]
    fn flight_audio_survives_repeated_failed_and_successful_reloads() {
        use crate::scene::Scene;

        let source = fs::read_to_string(BUNDLE).unwrap();
        let mut script = Script::with_scene(19).unwrap();
        let mut scene = Scene::default();
        let mut args = [1. / 60., 0., 0., 0., 0., 0.];
        scene.apply(&script.current.frame(args).unwrap()).unwrap();
        let check = |scene: &Scene, generation| {
            assert_eq!(scene.audio_generation, generation);
            let [lead, second, water, wind] = scene.sounds.as_slice() else {
                panic!("Expected exactly four flight sound bindings");
            };
            assert_ne!(lead.follow, second.follow);
            for bird in [lead, second] {
                assert!(scene.world.contains(bird.follow.unwrap()));
                assert_eq!(bird.clip.as_deref(), Some("Flight"));
            }
            assert!(water.looping && wind.looping);
            assert_eq!(water.path, "assets/audio/water.wav");
            assert_eq!(wind.path, "assets/audio/wind.wav");
        };
        let broken = [
            "let =",
            "() => { throw Error('setup') }",
            "() => () => { throw Error('first frame') }",
            // A complete reset followed by a truncated WAV path.
            "() => () => { const p = new Float32Array(32); p[16] = 11; p[31] = 8; return p }",
        ];
        check(&scene, 1);
        for generation in 1..=24 {
            for bad in broken {
                args[1] += args[0];
                assert!(script.reload(bad, args).is_err());
                let continued = script.current.frame(args).unwrap();
                assert!(!continued.is_empty());
                scene.apply(&continued).unwrap();
                check(&scene, generation);
            }
            args[1] += args[0];
            scene.apply(&script.reload(&source, args).unwrap()).unwrap();
            check(&scene, generation + 1);
        }
        eprintln!(
            "S02 · JavaScriptCore · 24 başarılı, 96 hatalı yenileme · 25 sahne · her karede 4 ses bağlantısı"
        );
    }

    #[test]
    #[ignore = "requires the built game bundle"]
    fn flight_controls_survive_failed_reload_and_reset_on_success() {
        let mut script = Script::with_scene(19).unwrap();
        let dt = 1. / 60.;
        let idle = [dt, 0., 0., 0., 0., 0.];
        let start = script.current.frame(idle).unwrap();
        let tick = |time, key| [dt, time, 0., 0., 0., key];
        let check = |packet: Vec<f32>, clip: &str| {
            assert_eq!(packet[0], 10.);
            assert_eq!(packet[2], 0.35);
            assert_eq!(packet[15], clip.len() as f32);
            let bytes: Vec<u8> = packet[16..16 + clip.len()]
                .iter()
                .map(|n| *n as u8)
                .collect();
            assert_eq!(bytes, clip.as_bytes());
        };
        check(script.current.frame(tick(dt, -dt)).unwrap(), "Glide");
        assert!(
            script
                .reload("() => () => { throw Error('bad') }", idle)
                .is_err()
        );
        let held = script.current.frame(tick(2. * dt, -dt)).unwrap();
        // Two wide transforms plus the tracking camera, no repeated play().
        assert_eq!(held.len(), 19 + 19 + 22);
        check(script.current.frame(tick(3. * dt, dt)).unwrap(), "Flight");
        let source = fs::read_to_string(BUNDLE).unwrap();
        assert_eq!(script.reload(&source, idle).unwrap(), start);
        check(script.current.frame(tick(dt, -dt)).unwrap(), "Glide");
    }

    #[test]
    #[ignore = "requires the built game bundle"]
    fn physics_reload_restarts_the_same_scene_and_keeps_failed_candidates_out() {
        use crate::scene::{Object, Scene};
        let mut script = Script::with_scene(18).unwrap();
        let args = [1. / 60., 0., 0., 0., 0., 0.];
        let mut scene = Scene::default();
        let start = script.current.frame(args).unwrap();
        scene.apply(&start).unwrap();
        let positions = |scene: &Scene| {
            let mut rows: Vec<_> = scene
                .world
                .query::<&Object>()
                .iter()
                .map(|(_, o)| (o.id, o.position))
                .collect();
            rows.sort_by_key(|r| r.0);
            rows
        };
        let initial = positions(&scene);
        assert!(scene.physics.is_some());
        for _ in 0..120 {
            assert!(script.current.frame(args).unwrap().is_empty());
            scene.advance_physics(args[0]);
        }
        assert_ne!(positions(&scene), initial);
        assert!(
            script
                .reload("() => () => { throw Error('bad') }", args)
                .is_err()
        );
        assert!(script.current.frame(args).unwrap().is_empty());
        let source = fs::read_to_string(BUNDLE).unwrap();
        let reloaded = script.reload(&source, args).unwrap();
        assert_eq!(reloaded, start);
        scene.apply(&reloaded).unwrap();
        assert_eq!(positions(&scene), initial);
        assert!(scene.physics.is_some());
        scene
            .apply(&Script::new().unwrap().current.frame(args).unwrap())
            .unwrap();
        assert!(scene.physics.is_none());
    }

    #[cfg(feature = "editor")]
    #[test]
    fn editor_rejects_bad_first_ticks_before_replacing_the_scene() {
        for body in [
            "throw Error('bad first frame')",
            "return new Float32Array()",
        ] {
            let source = format!("() => () => {{ {body} }}");
            let candidate = Script {
                current: Vm::start(&source, "{}", 0).unwrap(),
                slot: 0,
                modified: SystemTime::now(),
                last_check: Instant::now(),
                watch: false,
                editor_rejected: None,
                #[cfg(feature = "editor")]
                editor_revision: crate::editor_scene::revision(source.as_bytes()),
            };
            assert!(candidate.editor_first_packet().is_err());
        }
    }

    #[test]
    fn reload_preserves_state_and_rejects_broken_updates() {
        let source = r#"(s, slot) => {
            if (slot !== 2) throw Error('lost scene');
            let n = JSON.parse(s).n ?? 0;
            return dt => {
                if (dt === undefined) return JSON.stringify({n});
                n += dt;
                return new Float32Array(16);
            };
        }"#;
        let mut script = Script {
            current: Vm::start(source, "{}", 2).unwrap(),
            slot: 2,
            modified: SystemTime::now(),
            last_check: Instant::now(),
            watch: true,
            #[cfg(feature = "editor")]
            editor_rejected: None,
            #[cfg(feature = "editor")]
            editor_revision: crate::editor_scene::revision(source.as_bytes()),
        };
        let args = [0.5; 6];
        script.current.frame(args).unwrap();
        assert_eq!(script.current.save().unwrap(), r#"{"n":0.5}"#);
        for broken in [
            "let =",
            "42",
            "() => () => 42",
            "() => () => { throw Error('bad') }",
            "() => () => new Float32Array()",
        ] {
            assert!(script.reload(broken, args).is_err());
        }
        script.current.frame(args).unwrap();
        assert_eq!(script.current.save().unwrap(), r#"{"n":1}"#);
        script.reload(source, args).unwrap();
        assert_eq!(script.current.save().unwrap(), r#"{"n":1.5}"#);
    }

    #[test]
    #[ignore = "requires the built game bundle"]
    fn input_scene_and_reload_share_one_frame_call() {
        let mut script = Script::with_scene(20).unwrap();
        let mut scene = crate::scene::Scene::default();
        let dt = 0.05;
        let start = script.frame(dt, 0., [0.; 4]).unwrap();
        scene.apply(&start).unwrap();
        assert!(scene.wants_movement);
        assert!(script.frame(dt, dt, [0.; 4]).unwrap().is_empty());
        let step = script
            .frame_with_input(dt, dt * 2., [0.; 4], [9., 0.25, 0.5, 1.])
            .unwrap();
        assert_eq!(step.len(), 16);
        assert_eq!(step[0], 7.);
        assert!((step[2] - 2.5 * dt * std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
        assert!(step[3] > 0.78);
        assert_eq!(step[4], -step[2]);
        scene.apply(&step).unwrap();
        let args = [dt, dt * 3., 0., 0., 0., 0., 0., 0.25, 0.75, 1.];
        let source = fs::read_to_string(BUNDLE).unwrap();
        let reset = script.reload(&source, args).unwrap();
        scene.apply(&reset).unwrap();
        assert!(scene.wants_movement);
        let sphere = reset.chunks_exact(16).find(|c| c[0] == 2.).unwrap();
        assert_eq!(sphere[2], step[2]);
        assert_eq!(sphere[4], step[4]);
        assert_eq!(sphere[3], step[3]);
        // Make the numeric ABI observable without any renderer or test-only game API.
        let inspect = "() => (...values) => new Float32Array(values)";
        assert_eq!(
            Vm::start(inspect, "{}", 0).unwrap().frame(args).unwrap(),
            args
        );
    }

    #[test]
    fn empty_frame() {
        let vm = Vm::start("() => () => new Float32Array()", "{}", 0).unwrap();
        assert!(vm.frame([0.; 6]).unwrap().is_empty());
    }
}
