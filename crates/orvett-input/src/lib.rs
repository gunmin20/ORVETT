//! Platform-independent button edges and pointer samples.
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyCode {
    KeyA,
    KeyB,
    KeyC,
    KeyD,
    KeyE,
    KeyF,
    KeyG,
    KeyH,
    KeyI,
    KeyJ,
    KeyK,
    KeyL,
    KeyM,
    KeyN,
    KeyO,
    KeyP,
    KeyQ,
    KeyR,
    KeyS,
    KeyT,
    KeyU,
    KeyV,
    KeyW,
    KeyX,
    KeyY,
    KeyZ,
    ArrowLeft,
    ArrowRight,
    ArrowUp,
    ArrowDown,
    Space,
    Escape,
    Enter,
    ShiftLeft,
    ShiftRight,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
    Other(u16),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Button {
    Key(KeyCode),
    Mouse(MouseButton),
}
impl From<KeyCode> for Button {
    fn from(k: KeyCode) -> Self {
        Self::Key(k)
    }
}
impl From<MouseButton> for Button {
    fn from(b: MouseButton) -> Self {
        Self::Mouse(b)
    }
}

#[derive(Default)]
struct Changes {
    down: HashSet<Button>,
    up: HashSet<Button>,
    delta: [f64; 2],
    wheel: [f64; 2],
}
impl Changes {
    fn clear(&mut self) {
        self.down.clear();
        self.up.clear();
        self.delta = [0.; 2];
        self.wheel = [0.; 2];
    }
}

#[derive(Default)]
pub struct Input {
    held: HashSet<Button>,
    position: Option<[f64; 2]>,
    unfocused: bool,
    fixed: bool,
    frame: Changes,
    tick: Changes,
}
impl Input {
    fn changes(&self) -> &Changes {
        if self.fixed { &self.tick } else { &self.frame }
    }
    pub fn pressed(&self, b: impl Into<Button>) -> bool {
        self.held.contains(&b.into())
    }
    pub fn just_pressed(&self, b: impl Into<Button>) -> bool {
        self.changes().down.contains(&b.into())
    }
    pub fn just_released(&self, b: impl Into<Button>) -> bool {
        self.changes().up.contains(&b.into())
    }
    pub fn mouse_position(&self) -> Option<[f64; 2]> {
        self.position
    }
    pub fn mouse_delta(&self) -> [f64; 2] {
        self.changes().delta
    }
    pub fn wheel(&self) -> [f64; 2] {
        self.changes().wheel
    }
    pub fn press(&mut self, b: impl Into<Button>) {
        let b = b.into();
        if !self.unfocused && self.held.insert(b) {
            self.frame.down.insert(b);
            self.tick.down.insert(b);
        }
    }
    pub fn release(&mut self, b: impl Into<Button>) {
        let b = b.into();
        if self.held.remove(&b) {
            self.frame.up.insert(b);
            self.tick.up.insert(b);
        }
    }
    pub fn move_to(&mut self, pos: [f64; 2]) {
        if self.unfocused || !pos.into_iter().all(f64::is_finite) {
            return;
        }
        if let Some(prev) = self.position.replace(pos) {
            for changes in [&mut self.frame, &mut self.tick] {
                for i in 0..2 {
                    changes.delta[i] += pos[i] - prev[i];
                }
            }
        }
    }
    pub fn scroll(&mut self, lines: [f64; 2]) {
        if self.unfocused || !lines.into_iter().all(f64::is_finite) {
            return;
        }
        for changes in [&mut self.frame, &mut self.tick] {
            for (axis, d) in changes.wheel.iter_mut().zip(lines) {
                *axis += d;
            }
        }
    }
    /// Forget the cursor baseline without discarding pending frame or tick input.
    pub fn cursor_left(&mut self) {
        self.position = None;
    }

    /// Discard pointer history and pending motion and scroll on a lifecycle reset.
    pub fn reset_pointer(&mut self) {
        self.position = None;
        for c in [&mut self.frame, &mut self.tick] {
            c.delta = [0.; 2];
            c.wheel = [0.; 2];
        }
    }
    pub fn reset(&mut self) {
        self.held.clear();
        self.position = None;
        self.frame.clear();
        self.tick.clear();
    }
    pub fn focus(&mut self, focused: bool) {
        self.unfocused = !focused;
        if !focused {
            self.reset_pointer();
            for changes in [&mut self.frame, &mut self.tick] {
                changes.down.clear();
                changes.up.extend(self.held.iter().copied());
            }
            self.held.clear();
        }
    }
    /// Called once before the fixed systems of each simulation tick.
    pub fn begin_fixed(&mut self) {
        self.fixed = true;
    }
    pub fn end_fixed(&mut self) {
        self.tick.clear();
        self.fixed = false;
    }
    pub fn end_frame(&mut self) {
        self.frame.clear();
    }
}

#[derive(Default)]
pub struct ActionMap(HashMap<String, Vec<Button>>);
impl ActionMap {
    pub fn bind(&mut self, name: &str, b: impl Into<Button>) {
        let buttons = self.0.entry(name.to_owned()).or_default();
        let b = b.into();
        if !buttons.contains(&b) {
            buttons.push(b);
        }
    }
    pub fn unbind(&mut self, name: &str) {
        self.0.remove(name);
    }
    pub fn active(&self, name: &str, input: &Input) -> bool {
        self.0
            .get(name)
            .is_some_and(|buttons| buttons.iter().any(|&b| input.pressed(b)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn held_focus_and_rebinding() {
        let mut input = Input::default();
        let mut actions = ActionMap::default();
        actions.bind("jump", KeyCode::Space);
        actions.bind("jump", MouseButton::Right);
        input.press(MouseButton::Right);
        input.press(KeyCode::KeyW);
        assert!(actions.active("jump", &input) && input.pressed(KeyCode::KeyW));
        input.end_frame();
        input.press(KeyCode::KeyW);
        assert!(!input.just_pressed(KeyCode::KeyW));
        input.focus(false);
        input.press(KeyCode::KeyW);
        assert!(!input.pressed(KeyCode::KeyW) && input.just_released(MouseButton::Right));
        input.focus(true);
        input.press(KeyCode::Space);
        assert!(actions.active("jump", &input));
        actions.unbind("jump");
        assert!(!actions.active("jump", &input));
        input.reset();
        assert!(!input.pressed(KeyCode::Space));
    }
    #[test]
    fn reset_discards_old_pointer_baseline() {
        let mut i = Input::default();
        i.move_to([1., 2.]);
        i.move_to([4., 6.]);
        i.move_to([5., 6.]);
        assert_eq!(i.mouse_delta(), [4., 4.]);
        i.reset_pointer();
        i.move_to([1000., 20.]);
        assert_eq!(i.mouse_delta(), [0.; 2]);
    }
}
