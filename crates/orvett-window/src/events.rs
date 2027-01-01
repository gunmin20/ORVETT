use orvett_input::{Button, Input, KeyCode, MouseButton};
use winit::{
    event::{MouseButton as Mouse, MouseScrollDelta, WindowEvent},
    keyboard::{KeyCode as Key, PhysicalKey},
};

macro_rules! keys {
    ($code:expr,$($key:ident),+) => {
        match $code {$(Key::$key=>Some(KeyCode::$key),)+ _=>None}
    }
}

pub(crate) fn apply(input: &mut Input, event: &WindowEvent) {
    let (button, state) = match event {
        WindowEvent::KeyboardInput { event, .. } if !event.repeat => {
            let PhysicalKey::Code(code) = event.physical_key else {
                return;
            };
            let Some(k) = keys!(
                code, KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM,
                KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
                ArrowLeft, ArrowRight, ArrowUp, ArrowDown, Space, Escape, Enter, ShiftLeft,
                ShiftRight, Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8,
                Digit9
            ) else {
                return;
            };
            (Button::Key(k), event.state)
        }
        WindowEvent::MouseInput { button, state, .. } => {
            let b = match button {
                Mouse::Left => MouseButton::Left,
                Mouse::Right => MouseButton::Right,
                Mouse::Middle => MouseButton::Middle,
                Mouse::Forward => MouseButton::Forward,
                Mouse::Back => MouseButton::Back,
                Mouse::Other(n) => MouseButton::Other(*n),
            };
            (Button::Mouse(b), *state)
        }
        WindowEvent::CursorMoved { position, .. } => {
            return input.move_to([position.x, position.y]);
        }
        WindowEvent::MouseWheel { delta, .. } => {
            return input.scroll(match delta {
                MouseScrollDelta::LineDelta(x, y) => [f64::from(*x), f64::from(*y)],
                MouseScrollDelta::PixelDelta(p) => [p.x / 40., p.y / 40.],
            });
        }
        WindowEvent::Focused(active) => return input.focus(*active),
        WindowEvent::CursorLeft { .. } => return input.cursor_left(),
        WindowEvent::Occluded(_) => {
            return input.reset_pointer();
        }
        WindowEvent::Resized(size) if size.width == 0 || size.height == 0 => {
            return input.reset_pointer();
        }
        _ => return,
    };
    if state.is_pressed() {
        input.press(button)
    } else {
        input.release(button)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_width_breaks_pointer_continuity() {
        let mut input = Input::default();
        input.move_to([12., 20.]);
        apply(
            &mut input,
            &WindowEvent::Resized(winit::dpi::PhysicalSize::new(0, 480)),
        );
        input.move_to([800., 300.]);
        assert_eq!(input.mouse_delta(), [0.; 2]);
    }

    #[test]
    fn exit_preserves_pending_motion_and_scroll_until_fixed_tick() {
        let mut i = Input::default();
        i.move_to([1., 3.]);
        i.move_to([3., 6.]);
        i.scroll([0., 1.]);
        apply(
            &mut i,
            &WindowEvent::CursorLeft {
                device_id: winit::event::DeviceId::dummy(),
            },
        );
        assert_eq!(i.mouse_position(), None);
        assert_eq!(i.wheel(), [0., 1.]);
        i.end_frame();
        i.move_to([100., 200.]);
        i.begin_fixed();
        assert_eq!(i.mouse_delta(), [2., 3.]);
        assert_eq!(i.wheel(), [0., 1.]);
        i.end_fixed();
        i.begin_fixed();
        assert_eq!(i.wheel(), [0.; 2]);
    }

    #[test]
    fn restore_discards_hidden_cursor_samples() {
        let mut i = Input::default();
        apply(&mut i, &WindowEvent::Occluded(true));
        i.move_to([1., 3.]);
        apply(&mut i, &WindowEvent::Occluded(false));
        i.move_to([100., 200.]);
        assert_eq!(i.mouse_delta(), [0.; 2]);
    }
}
