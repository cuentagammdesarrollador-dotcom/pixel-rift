pub mod aabb {
    use crate::math::vec2::Vec2;
    use crate::math::rect::Rect;

    #[derive(Debug, Clone, Copy)]
    pub struct Transform {
        pub position: Vec2,
        pub velocity: Vec2,
    }

    #[derive(Debug, Clone, Copy)]
    pub struct BoxCollider {
        pub size: Vec2,
    }

    #[derive(Debug, Clone, Copy)]
    pub struct PlatformTag;

    #[derive(Debug, Clone, Copy)]
    pub struct OneWayPlatformTag;

    #[derive(Debug, Clone, Copy)]
    pub struct PlatformerController {
        pub is_grounded: bool,
        pub coyote_timer: f32,
        pub jump_buffer_timer: f32,
        pub is_jumping: bool,
        pub jump_force: f32,
        pub speed: f32,
    }

    impl Default for PlatformerController {
        fn default() -> Self {
            Self {
                is_grounded: false,
                coyote_timer: 0.0,
                jump_buffer_timer: 0.0,
                is_jumping: false,
                jump_force: -400.0,
                speed: 200.0,
            }
        }
    }

    pub fn sweep_aabb(pos: Vec2, vel: Vec2, size: Vec2, obstacles: &[Rect], dt: f32) -> (Vec2, bool) {
        let mut new_pos = pos + vel * dt;
        let mut grounded = false;

        let player_box = Rect::new(new_pos, new_pos + size);

        for obs in obstacles {
            if player_box.intersects(obs) {
                // Resolución vertical simple por AABB
                if vel.y > 0.0 {
                    new_pos.y = obs.min.y - size.y;
                    grounded = true;
                } else if vel.y < 0.0 {
                    new_pos.y = obs.max.y;
                }
            }
        }

        (new_pos, grounded)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn apply_platformer_physics(
        transform: &mut Transform,
        controller: &mut PlatformerController,
        gravity: f32,
        input_dir: f32,
        jump_requested: bool,
        jump_released: bool,
        obstacles: &[Rect],
        dt: f32,
    ) {
        // Jump buffer
        if jump_requested {
            controller.jump_buffer_timer = 0.12; // 120ms buffer
        } else if controller.jump_buffer_timer > 0.0 {
            controller.jump_buffer_timer -= dt;
        }

        // Horizontal movement
        transform.velocity.x = input_dir * controller.speed;

        // Gravity
        if !controller.is_grounded {
            transform.velocity.y += gravity * dt;
            if controller.coyote_timer > 0.0 {
                controller.coyote_timer -= dt;
            }
        } else {
            controller.coyote_timer = 0.15; // 150ms coyote time
        }

        // Jump execution (con buffer y coyote time)
        let can_jump = controller.is_grounded || controller.coyote_timer > 0.0;
        if controller.jump_buffer_timer > 0.0 && can_jump {
            transform.velocity.y = controller.jump_force;
            controller.is_grounded = false;
            controller.coyote_timer = 0.0;
            controller.jump_buffer_timer = 0.0;
            controller.is_jumping = true;
        }

        // Variable jump height (si sueltas el botón de salto y vas subiendo, frena el salto)
        if jump_released && controller.is_jumping && transform.velocity.y < 0.0 {
            transform.velocity.y *= 0.5;
            controller.is_jumping = false;
        }

        // Aplicar movimiento y colisiones
        let (new_pos, grounded) = sweep_aabb(transform.position, transform.velocity, Vec2::new(16.0, 24.0), obstacles, dt);
        transform.position = new_pos;
        controller.is_grounded = grounded;
        if grounded {
            controller.is_jumping = false;
            transform.velocity.y = 0.0;
        }
    }
}
