use pixel_rift_engine::prelude::*;
use pixel_rift_engine::math::rect::Rect;
use pixel_rift_game::entities::rift::{RiftEntity, SeedEntity, PowerUpState, RiftPowerUpComponent, GroundPoundState, WallJumpState, update_rift_system};

#[test]
fn test_rift_landing() {
    let mut world = World::new();
    
    // Spawn Rift player slightly above a platform
    let start_pos = Vec2::new(100.0, 30.0);
    let _rift = RiftEntity::new(&mut world, start_pos);

    // Platform directly below spawn: x: 0..300, y: 50..70
    let obstacles = vec![
        Rect::new(Vec2::new(0.0, 50.0), Vec2::new(300.0, 70.0))
    ];

    let mut landed = false;
    for _ in 0..60 { // 1 second at 60Hz
        update_rift_system(&mut world, &obstacles, 0.0, false, false, false, 1.0 / 60.0);
        
        if let Some((_, transform)) = world.query_mut::<&Transform>().into_iter().next() {
            if transform.position.y >= 26.0 {
                landed = true;
                break;
            }
        }
    }

    assert!(landed, "Rift debe aterrizar en la plataforma");

    if let Some((_, (transform, controller))) = world.query_mut::<(&Transform, &PlatformerController)>().into_iter().next() {
        assert!((transform.position.y - 26.0).abs() < 1e-3, "Posición Y debe ajustarse al tope con EPS");
        assert!(controller.is_grounded, "is_grounded debe ser true al aterrizar");
    }
}

#[test]
fn test_seed_pickup() {
    let mut world = World::new();
    
    // Spawn Rift on platform at x: 50.0, y: 26.0
    let _rift = RiftEntity::new(&mut world, Vec2::new(50.0, 26.0));

    // Spawn Seed far away at x: 200.0, y: 30.0 (not colliding initially)
    let _seed = SeedEntity::new(&mut world, Vec2::new(200.0, 30.0));

    let obstacles = vec![
        Rect::new(Vec2::new(0.0, 50.0), Vec2::new(300.0, 70.0))
    ];

    // Initial state should be Normal
    if let Some((_, powerup)) = world.query_mut::<&RiftPowerUpComponent>().into_iter().next() {
        assert_eq!(powerup.state, PowerUpState::Normal);
    }

    // Move right towards seed (input_dir = 1.0) for 100 frames
    for _ in 0..100 {
        update_rift_system(&mut world, &obstacles, 1.0, false, false, false, 1.0 / 60.0);
    }

    // Now powerup state should be SeedCollected after collision
    if let Some((_, powerup)) = world.query_mut::<&RiftPowerUpComponent>().into_iter().next() {
        assert_eq!(
            powerup.state,
            PowerUpState::SeedCollected,
            "Rift debe recoger la semilla al acercarse y cambiar estado al recoger"
        );
    }
}

#[test]
fn test_coyote_time_within_window() {
    let mut world = World::new();
    
    // Start grounded on platform
    let _rift = RiftEntity::new(&mut world, Vec2::new(100.0, 26.0));
    for (_, controller) in world.query_mut::<&mut PlatformerController>() {
        controller.is_grounded = true;
    }

    let obstacles_empty = vec![];

    // Frame 1: Walk off platform
    update_rift_system(&mut world, &obstacles_empty, -1.0, false, false, false, 1.0 / 60.0);

    // Frame 2: Request jump within coyote window
    update_rift_system(&mut world, &obstacles_empty, 0.0, true, false, false, 1.0 / 60.0);

    if let Some((_, transform)) = world.query_mut::<&Transform>().into_iter().next() {
        assert!(
            transform.velocity.y < 0.0,
            "Coyote time debe permitir saltar incluso tras dejar la plataforma (vel_y < 0)"
        );
    }
}

#[test]
fn test_coyote_time_expired() {
    let mut world = World::new();
    
    let _rift = RiftEntity::new(&mut world, Vec2::new(100.0, 30.0));
    let obstacles = vec![
        Rect::new(Vec2::new(0.0, 50.0), Vec2::new(300.0, 70.0))
    ];

    // Frame 1: Grounded update
    update_rift_system(&mut world, &obstacles, 0.0, false, false, false, 1.0 / 60.0);

    // Manually set is_grounded = false and elapsed coyote timer beyond 150ms
    for (_, controller) in world.query_mut::<&mut PlatformerController>() {
        controller.is_grounded = false;
        controller.coyote_timer = -0.1;
    }

    // Try to jump after coyote expired
    update_rift_system(&mut world, &obstacles, 0.0, true, false, false, 1.0 / 60.0);

    let is_jumping = world.query_mut::<&PlatformerController>().into_iter().next().unwrap().1.is_jumping;
    assert!(
        !is_jumping,
        "Fuera del coyote window, el salto no debe ejecutarse (is_jumping debe ser false)"
    );
}

#[test]
fn test_jump_buffer_within_window() {
    let mut world = World::new();
    
    // Spawn Rift in air falling towards platform
    let _rift = RiftEntity::new(&mut world, Vec2::new(100.0, 20.0));
    for (_, transform) in world.query_mut::<&mut Transform>() {
        transform.velocity.y = 200.0; // Falling down
    }

    let obstacles = vec![
        Rect::new(Vec2::new(0.0, 50.0), Vec2::new(300.0, 70.0))
    ];

    // Press jump in air before landing (jump buffer)
    update_rift_system(&mut world, &obstacles, 0.0, true, false, false, 1.0 / 60.0);

    // Simulate until landing
    let mut jumped_on_landing = false;
    for _ in 0..30 {
        update_rift_system(&mut world, &obstacles, 0.0, false, false, false, 1.0 / 60.0);
        if let Some((_, transform)) = world.query_mut::<&Transform>().into_iter().next() {
            if transform.velocity.y < 0.0 {
                jumped_on_landing = true;
                break;
            }
        }
    }

    assert!(
        jumped_on_landing,
        "Jump buffer debe ejecutar el salto automáticamente al tocar el suelo"
    );
}

#[test]
fn test_variable_jump_cut() {
    let mut world = World::new();
    
    let _rift = RiftEntity::new(&mut world, Vec2::new(100.0, 26.0));
    for (_, controller) in world.query_mut::<&mut PlatformerController>() {
        controller.is_grounded = true;
    }

    let obstacles_empty = vec![];

    // Frame 1: Jump requested
    update_rift_system(&mut world, &obstacles_empty, 0.0, true, false, false, 1.0 / 60.0);
    let mut vel_after_jump = 0.0;
    if let Some((_, transform)) = world.query_mut::<&Transform>().into_iter().next() {
        vel_after_jump = transform.velocity.y;
    }

    // Frame 2: Jump released while ascending
    update_rift_system(&mut world, &obstacles_empty, 0.0, false, true, false, 1.0 / 60.0);
    let mut vel_after_cut = 0.0;
    if let Some((_, transform)) = world.query_mut::<&Transform>().into_iter().next() {
        vel_after_cut = transform.velocity.y;
    }

    assert!(
        vel_after_cut > vel_after_jump && vel_after_cut < 0.0,
        "Soltar el botón de salto en ascenso debe cortar la velocidad vertical (variable jump cut)"
    );
}

#[test]
fn test_double_jump() {
    let mut world = World::new();
    
    // Spawn grounded on platform at y=50.0 top -> y=26.0 position
    let _rift = RiftEntity::new(&mut world, Vec2::new(100.0, 26.0));
    let obstacles = vec![
        Rect::new(Vec2::new(0.0, 50.0), Vec2::new(300.0, 70.0))
    ];

    // 1. Grounded jump (jumps_used 0 -> 1)
    update_rift_system(&mut world, &obstacles, 0.0, true, false, false, 1.0 / 60.0);
    
    // 2. Simulate 5 frames ascending in air
    for _ in 0..5 {
        update_rift_system(&mut world, &obstacles, 0.0, false, false, false, 1.0 / 60.0);
    }
    let vel_before_double = world.query_mut::<&Transform>().into_iter().next().unwrap().1.velocity.y;

    // 3. Second jump in air (double jump, jumps_used 1 -> 2)
    update_rift_system(&mut world, &obstacles, 0.0, true, false, false, 1.0 / 60.0);
    let vel_after_double = world.query_mut::<&Transform>().into_iter().next().unwrap().1.velocity.y;

    assert!(
        vel_after_double < vel_before_double && vel_after_double < 0.0,
        "El doble salto debe proporcionar un impulso ascendente adicional en el aire"
    );
}

#[test]
fn test_wall_jump() {
    let mut world = World::new();
    
    // Spawn Rift precisely touching the obstacle at x=116.0 (Rift x=100.0, width=16.0 -> right edge is 116.0)
    let _rift = RiftEntity::new(&mut world, Vec2::new(100.0, 40.0));
    for (_, controller) in world.query_mut::<&mut PlatformerController>() {
        controller.is_grounded = false;
    }
    let obstacles = vec![
        Rect::new(Vec2::new(116.0, 0.0), Vec2::new(130.0, 100.0))
    ];

    // Frame 1: run update without input/jump so wall detection checks initial overlapping/touching position
    update_rift_system(&mut world, &obstacles, 0.0, false, false, false, 1.0 / 60.0);
    // Frame 2: jump while touching wall
    update_rift_system(&mut world, &obstacles, 0.0, true, false, false, 1.0 / 60.0);

    let (transform, wall_jump_state) = world.query_mut::<(&Transform, &WallJumpState)>().into_iter().next().unwrap().1;
    assert!(
        wall_jump_state.touching_wall && transform.velocity.x < 0.0 && transform.velocity.y < 0.0,
        "Wall jump debe detectar pared y rechazar (touching={}, vel_x={}, vel_y={})",
        wall_jump_state.touching_wall,
        transform.velocity.x,
        transform.velocity.y
    );
}

#[test]
fn test_ground_pound() {
    let mut world = World::new();
    
    let _rift = RiftEntity::new(&mut world, Vec2::new(100.0, 20.0));
    let obstacles_empty = vec![];

    // Test input path: request ground pound via cause (ground_pound_requested = true in mid-air)
    update_rift_system(&mut world, &obstacles_empty, 0.0, false, false, true, 1.0 / 60.0);

    let is_pounding = world.query_mut::<&GroundPoundState>().into_iter().next().unwrap().1.is_pounding;
    let vel_y = world.query_mut::<&Transform>().into_iter().next().unwrap().1.velocity.y;

    assert!(is_pounding, "Ground pound state debe activarse por input");
    assert_eq!(
        vel_y, 800.0,
        "Ground pound debe acelerar la caída vertical hacia abajo (vel_y = 800.0)"
    );
}

#[test]
fn test_rift_full_moveset() {
    let mut world = World::new();
    
    // Spawn grounded on platform
    let _rift = RiftEntity::new(&mut world, Vec2::new(100.0, 26.0));
    let obstacles = vec![
        Rect::new(Vec2::new(0.0, 50.0), Vec2::new(300.0, 70.0)),
        Rect::new(Vec2::new(116.0, 0.0), Vec2::new(130.0, 100.0)) // wall
    ];

    // 1. Grounded Jump
    update_rift_system(&mut world, &obstacles, 0.0, true, false, false, 1.0 / 60.0);
    for _ in 0..5 {
        update_rift_system(&mut world, &obstacles, 0.0, false, false, false, 1.0 / 60.0);
    }

    // 2. Double Jump in air
    update_rift_system(&mut world, &obstacles, 0.0, true, false, false, 1.0 / 60.0);
    for _ in 0..5 {
        update_rift_system(&mut world, &obstacles, 0.0, false, false, false, 1.0 / 60.0);
    }

    // 3. Wall Jump against right wall
    for _ in 0..10 {
        update_rift_system(&mut world, &obstacles, 1.0, false, false, false, 1.0 / 60.0);
    }
    update_rift_system(&mut world, &obstacles, 1.0, true, false, false, 1.0 / 60.0);

    // 4. Ground Pound via input cause
    update_rift_system(&mut world, &obstacles, 0.0, false, false, true, 1.0 / 60.0);

    let (transform, gp_state) = world.query_mut::<(&Transform, &GroundPoundState)>().into_iter().next().unwrap().1;

    assert!(gp_state.is_pounding, "El moveset completo debe culminar con estado ground pound activo");
    assert_eq!(
        transform.velocity.y, 800.0,
        "El moveset completo debe finalizar con velocidad de ground pound (vel_y = 800.0)"
    );
}
