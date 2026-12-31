//! Input state for Pixel Rift engine.
//! Tracks keyboard/gamepad input for platformer controls.

/// Current input state for a frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct InputState {
    pub horizontal: f32,
    pub jump_pressed: bool,
    pub jump_released: bool,
}

impl InputState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_horizontal(&mut self, value: f32) {
        self.horizontal = value;
    }

    pub fn set_jump_pressed(&mut self, pressed: bool) {
        self.jump_pressed = pressed;
    }

    pub fn set_jump_released(&mut self, released: bool) {
        self.jump_released = released;
    }
}
