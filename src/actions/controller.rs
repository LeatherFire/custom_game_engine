//! Apple GameController. Poll only while a focused game has pad bindings.
use objc2::{class, msg_send, rc::autoreleasepool, runtime::AnyObject};

#[link(name = "GameController", kind = "framework")]
unsafe extern "C" {}

type Object = *mut AnyObject;

// SAFETY: All GCController objects below are accessed within the same
// autorelease pool. Only the 21 scalar values leave this module.
unsafe fn read(pad: Object) -> [f32; 21] {
    if pad.is_null() {
        return [0.; 21];
    }
    unsafe {
        let left: Object = msg_send![pad, leftThumbstick];
        let right: Object = msg_send![pad, rightThumbstick];
        let dpad: Object = msg_send![pad, dpad];
        macro_rules! value {
            ($device:expr, $key:ident) => {{
                let button: Object = msg_send![$device, $key];
                if button.is_null() {
                    0.0f32
                } else {
                    let v: f32 = msg_send![button, value];
                    v
                }
            }};
        }
        [
            value!(pad, buttonA),
            value!(pad, buttonB),
            value!(pad, buttonX),
            value!(pad, buttonY),
            value!(pad, leftShoulder),
            value!(pad, rightShoulder),
            value!(pad, leftTrigger),
            value!(pad, rightTrigger),
            value!(pad, buttonOptions),
            value!(pad, buttonMenu),
            value!(pad, leftThumbstickButton),
            value!(pad, rightThumbstickButton),
            value!(dpad, up),
            value!(dpad, down),
            value!(dpad, left),
            value!(dpad, right),
            value!(pad, buttonHome),
            value!(left, xAxis),
            -value!(left, yAxis),
            value!(right, xAxis),
            -value!(right, yAxis),
        ]
    }
}
pub(super) fn sample() -> [f32; 21] {
    // SAFETY: NSArray and its first supported extended profile are alive in this pool.
    autoreleasepool(|_| unsafe {
        let list: Object = msg_send![class!(GCController), controllers];
        let count: usize = msg_send![list, count];
        for i in 0..count {
            let controller: Object = msg_send![list,objectAtIndex:i];
            let pad: Object = msg_send![controller, extendedGamepad];
            if !pad.is_null() {
                return read(pad);
            }
        }
        [0.; 21]
    })
}

#[test]
fn apple_snapshot_is_not_a_physical_controller() {
    // SAFETY: Apple supplies a mutable disconnected snapshot for software tests.
    autoreleasepool(|_| unsafe {
        let controller: Object = msg_send![class!(GCController), controllerWithExtendedGamepad];
        let gamepad: Object = msg_send![controller, extendedGamepad];
        assert!(!gamepad.is_null());
        let left: Object = msg_send![gamepad, leftThumbstick];
        let rt: Object = msg_send![gamepad, rightTrigger];
        let a: Object = msg_send![gamepad, buttonA];
        let _: () = msg_send![left,setValueForXAxis:-0.75f32 yAxis:0.25f32];
        let _: () = msg_send![rt,setValue:0.625f32];
        let _: () = msg_send![a,setValue:1.0f32];
        let pad = read(gamepad);
        assert_eq!(
            [pad[0], pad[7], pad[17], pad[18]],
            [1., 0.625, -0.75, -0.25]
        );
    });
}
