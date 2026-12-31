//! Rift player and power-up entity module.

use pixel_rift_engine::prelude::*;
use pixel_rift_engine::math::rect::Rect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerUpState {
    Normal,
    SeedCollected,
}

#[derive(Debug, Clone, Copy)]
pub struct RiftPowerUpComponent {
    pub state: PowerUpState,
}

#[derive(Debug, Clone, Copy)]
pub struct DoubleJumpState {
    pub max_jumps: u32,
    pub jumps_used: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct WallJumpState {
    pub touching_wall: bool,
    pub wall_dir: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct GroundPoundState {
    pub is_pounding: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct PlayerTag;

#[derive(Debug, Clone, Copy)]
pub struct SeedPickup {
    pub collected: bool,
}

pub struct RiftEntity {
    pub entity: hecs::Entity,
}

impl RiftEntity {
    pub fn new(world: &mut World, start_pos: Vec2) -> Self {
        let entity = world.spawn((
            Transform {
                position: start_pos,
                velocity: Vec2::ZERO,
            },
            BoxCollider {
                size: Vec2::new(16.0, 24.0),
            },
            PlatformerController::default(),
            RiftPowerUpComponent { state: PowerUpState::Normal },
            DoubleJumpState { max_jumps: 2, jumps_used: 0 },
            WallJumpState { touching_wall: false, wall_dir: 0.0 },
            GroundPoundState { is_pounding: false },
            PlayerTag,
        ));

        Self { entity }
    }
}

pub struct SeedEntity {
    pub entity: hecs::Entity,
}

impl SeedEntity {
    pub fn new(world: &mut World, pos: Vec2) -> Self {
        let entity = world.spawn((
            Transform {
                position: pos,
                velocity: Vec2::ZERO,
            },
            BoxCollider {
                size: Vec2::new(12.0, 12.0),
            },
            SeedPickup { collected: false },
        ));
        Self { entity }
    }
}

pub fn update_rift_system(
    world: &mut World,
    obstacles: &[Rect],
    input_dir: f32,
    jump_requested: bool,
    jump_released: bool,
    ground_pound_requested: bool,
    dt: f32,
) {
    // 1. Update player physics and advanced moveset
    for (_, (transform, controller, double_jump, wall_jump, ground_pound)) in
        world.query_mut::<(&mut Transform, &mut PlatformerController, &mut DoubleJumpState, &mut WallJumpState, &mut GroundPoundState)>()
    {
        if controller.is_grounded {
            double_jump.jumps_used = 0;
            ground_pound.is_pounding = false;
        }

        // Check ground pound input via cause (input flag) in mid-air
        if ground_pound_requested && !controller.is_grounded {
            ground_pound.is_pounding = true;
        }

        if ground_pound.is_pounding {
            transform.velocity.y = 800.0; // Fast plunge effect
        } else {
            let was_grounded = controller.is_grounded;

            apply_platformer_physics(
                transform,
                controller,
                980.0,
                input_dir,
                jump_requested,
                jump_released,
                obstacles,
                dt,
            );

            if was_grounded && controller.is_jumping {
                double_jump.jumps_used = 1;
            }

            // Double Jump logic
            if jump_requested && !controller.is_grounded && controller.coyote_timer <= 0.0 && double_jump.jumps_used < double_jump.max_jumps {
                transform.velocity.y = controller.jump_force * 0.85;
                double_jump.jumps_used += 1;
                controller.is_jumping = true;
            }

            // Wall Jump logic
            wall_jump.touching_wall = false;
            let player_right = transform.position.x + 16.0;
            let player_left = transform.position.x;
            let player_top = transform.position.y;
            let player_bottom = transform.position.y + 24.0;

            for obs in obstacles {
                // Touching left face of right wall
                if (player_right - obs.min.x).abs() <= 3.0 && player_top < obs.max.y && player_bottom > obs.min.y {
                    wall_jump.touching_wall = true;
                    wall_jump.wall_dir = -1.0; // Jump left away from right wall
                }
                // Touching right face of left wall
                else if (player_left - obs.max.x).abs() <= 3.0 && player_top < obs.max.y && player_bottom > obs.min.y {
                    wall_jump.touching_wall = true;
                    wall_jump.wall_dir = 1.0; // Jump right away from left wall
                }
            }

            if jump_requested && !controller.is_grounded && wall_jump.touching_wall {
                transform.velocity.y = controller.jump_force;
                transform.velocity.x = wall_jump.wall_dir * 300.0;
                controller.is_jumping = true;
                double_jump.jumps_used = 1;
            }
        }
    }

    // 2. Check collision between player and seeds (real pickup)
    let mut player_pos = None;
    let mut player_size = Vec2::ZERO;
    if let Some((_, (transform, collider, _))) = world.query_mut::<(&Transform, &BoxCollider, &PlayerTag)>().into_iter().next() {
        player_pos = Some(transform.position);
        player_size = collider.size;
    }

    if let Some(p_pos) = player_pos {
        let player_rect = Rect::new(p_pos, p_pos + player_size);
        
        let mut seed_collected = false;
        for (_, (transform, collider, seed)) in world.query_mut::<(&Transform, &BoxCollider, &mut SeedPickup)>() {
            if !seed.collected {
                let seed_rect = Rect::new(transform.position, transform.position + collider.size);
                if player_rect.intersects(&seed_rect) {
                    seed.collected = true;
                    seed_collected = true;
                }
            }
        }

        if seed_collected {
            for (_, (powerup, _)) in world.query_mut::<(&mut RiftPowerUpComponent, &PlayerTag)>() {
                powerup.state = PowerUpState::SeedCollected;
            }
        }
    }
}
