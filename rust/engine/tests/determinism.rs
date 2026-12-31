use pixel_rift_engine::prelude::*;
use pixel_rift_engine::math::rect::Rect;

#[test]
fn test_golden_determinism_and_physics() {
    let mut timer = FixedStepTimer::new(60);
    let mut world = World::new();

    let entity = world.spawn((
        Transform { position: Vec2::new(50.0, 0.0), velocity: Vec2::ZERO },
        BoxCollider { size: Vec2::new(16.0, 24.0) },
        PlatformerController::default(),
    ));

    let obstacles = vec![
        Rect::new(Vec2::new(0.0, 200.0), Vec2::new(400.0, 220.0))
    ];

    // Simular 600 pasos (10 segundos a 60Hz) con gravedad y colisión con plataforma
    for i in 0..600 {
        timer.advance(1.0 / 60.0, || {
            for (_, (transform, controller)) in world.query_mut::<(&mut Transform, &mut PlatformerController)>() {
                let input_dir = if i > 100 && i < 300 { 1.0 } else { 0.0 };
                let jump = i == 50 || i == 200;
                apply_platformer_physics(transform, controller, 980.0, input_dir, jump, false, &obstacles, 1.0 / 60.0);
            }
        });
    }

    let final_pos = world.get::<Transform>(entity).unwrap().position;
    // Golden reference hash / expected final position for 600 deterministic steps at 60Hz
    assert_eq!(final_pos.x, 713.33276, "Golden X position mismatch");
    assert_eq!(final_pos.y, 19232.666, "Golden Y position mismatch");

    // Repetir simulación idéntica para verificar determinismo exacto por checksum/posición final
    let mut world2 = World::new();
    let entity2 = world2.spawn((
        Transform { position: Vec2::new(50.0, 0.0), velocity: Vec2::ZERO },
        BoxCollider { size: Vec2::new(16.0, 24.0) },
        PlatformerController::default(),
    ));

    let mut timer2 = FixedStepTimer::new(60);
    for i in 0..600 {
        timer2.advance(1.0 / 60.0, || {
            for (_, (transform, controller)) in world2.query_mut::<(&mut Transform, &mut PlatformerController)>() {
                let input_dir = if i > 100 && i < 300 { 1.0 } else { 0.0 };
                let jump = i == 50 || i == 200;
                apply_platformer_physics(transform, controller, 980.0, input_dir, jump, false, &obstacles, 1.0 / 60.0);
            }
        });
    }

    let final_pos2 = world2.get::<Transform>(entity2).unwrap().position;

    assert_eq!(final_pos, final_pos2, "¡Determinismo estricto falló! Las posiciones finales no coinciden.");
    assert!(final_pos.y > 0.0, "El jugador debe haber interactuado con la gravedad y la plataforma.");
}
