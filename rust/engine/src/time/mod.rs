pub mod fixed_step {
    pub struct FixedStepTimer {
        pub timestep: f32,
        accumulator: f32,
    }

    impl FixedStepTimer {
        pub fn new(target_fps: u32) -> Self {
            Self {
                timestep: 1.0 / target_fps as f32,
                accumulator: 0.0,
            }
        }

        pub fn advance(&mut self, delta_time: f32, mut update_fn: impl FnMut()) {
            self.accumulator += delta_time;
            while self.accumulator >= self.timestep {
                update_fn();
                self.accumulator -= self.timestep;
            }
        }
    }
}
