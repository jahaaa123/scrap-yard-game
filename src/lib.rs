use bevy::prelude::*;
use std::time::Duration;

const WINDOW_W: f32 = 1280.0;
const WINDOW_H: f32 = 800.0;
const ROAD_HALF_WIDTH: f32 = 300.0;
const PLAYER_Y: f32 = -265.0;
const LANE_X: [f32; 4] = [-210.0, -70.0, 70.0, 210.0];

#[derive(Resource)]
struct Art {
    vehicles: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}

#[derive(Resource)]
struct Highway {
    score: u32,
    best: u32,
    near_misses: u32,
    distance: f32,
    speed: f32,
    spawn_timer: Timer,
    rng: u32,
    crashed: bool,
}

impl Default for Highway {
    fn default() -> Self {
        Self {
            score: 0,
            best: 0,
            near_misses: 0,
            distance: 0.0,
            speed: 260.0,
            spawn_timer: Timer::from_seconds(0.95, TimerMode::Repeating),
            rng: 0x91E1_0DA5,
            crashed: false,
        }
    }
}

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Traffic {
    lane: usize,
    speed_factor: f32,
    collision_radius: f32,
    passed: bool,
}

#[derive(Component)]
struct RoadStripe;

#[derive(Component)]
struct HudLabel(HudKind);

#[derive(Clone, Copy)]
enum HudKind {
    Stats,
    Banner,
    Controls,
}

fn build_app() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.075, 0.105, 0.085)))
        .init_resource::<Highway>()
        .add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "HIGHWAY RUN".into(),
                        resolution: (WINDOW_W as u32, WINDOW_H as u32).into(),
                        canvas: Some("#bevy-canvas".into()),
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: true,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                steer_player,
                scroll_road,
                move_traffic,
                spawn_traffic,
                check_traffic,
                restart_game,
                update_hud,
            )
                .chain(),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    commands.spawn(Camera2d);

    let vehicles = assets.load("vehicles/vehicle_atlas.webp");
    // This is the 3-column x 4-row atlas built from the supplied TopDown Vehicles ZIP.
    // Even-numbered cells are clean vehicles: sedan, pickup, medium truck, SUV, sport, box truck.
    let layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(64),
        3,
        4,
        None,
        None,
    ));
    commands.insert_resource(Art {
        vehicles: vehicles.clone(),
        layout: layout.clone(),
    });

    // Ground and wide highway.
    spawn_rect(
        &mut commands,
        Vec2::new(1500.0, 1000.0),
        Color::srgb(0.14, 0.23, 0.13),
        Vec3::new(0.0, 0.0, -20.0),
    );
    spawn_rect(
        &mut commands,
        Vec2::new(ROAD_HALF_WIDTH * 2.0 + 34.0, 1000.0),
        Color::srgb(0.42, 0.43, 0.39),
        Vec3::new(0.0, 0.0, -12.0),
    );
    spawn_rect(
        &mut commands,
        Vec2::new(ROAD_HALF_WIDTH * 2.0, 1000.0),
        Color::srgb(0.105, 0.115, 0.12),
        Vec3::new(0.0, 0.0, -10.0),
    );

    // Shoulder lines and road edges.
    for x in [-ROAD_HALF_WIDTH + 7.0, ROAD_HALF_WIDTH - 7.0] {
        spawn_rect(
            &mut commands,
            Vec2::new(5.0, 1000.0),
            Color::srgb(0.91, 0.83, 0.56),
            Vec3::new(x, 0.0, -8.0),
        );
        spawn_rect(
            &mut commands,
            Vec2::new(3.0, 1000.0),
            Color::srgb(0.72, 0.74, 0.69),
            Vec3::new(x + if x < 0.0 { -5.0 } else { 5.0 }, 0.0, -8.0),
        );
    }

    // Three dashed lane dividers, recycled instead of constantly spawned.
    for x in [-140.0, 0.0, 140.0] {
        for i in 0..8 {
            let y = -455.0 + i as f32 * 130.0;
            commands.spawn((
                Sprite::from_color(
                    Color::srgb(0.78, 0.79, 0.73),
                    Vec2::new(5.0, 66.0),
                ),
                Transform::from_xyz(x, y, -6.0),
                RoadStripe,
            ));
        }
    }

    // Repeating roadside reflectors add a sense of speed without expensive scenery.
    for x in [-325.0, 325.0] {
        for i in 0..10 {
            let y = -470.0 + i as f32 * 105.0;
            commands.spawn((
                Sprite::from_color(
                    Color::srgb(0.88, 0.73, 0.39),
                    Vec2::new(9.0, 24.0),
                ),
                Transform::from_xyz(x, y, -7.0),
                RoadStripe,
            ));
        }
    }

    // Player: yellow sport car from the user's vehicle atlas.
    let mut player_sprite = Sprite::from_atlas_image(
        vehicles,
        TextureAtlas {
            layout: layout.clone(),
            index: 8,
        },
    );
    player_sprite.custom_size = Some(Vec2::new(54.0, 72.0));
    commands.spawn((
        player_sprite,
        Transform::from_xyz(70.0, PLAYER_Y, 5.0),
        Player,
    ));

    spawn_hud(&mut commands);
}

fn spawn_rect(commands: &mut Commands, size: Vec2, color: Color, position: Vec3) {
    commands.spawn((
        Sprite::from_color(color, size),
        Transform::from_translation(position),
    ));
}

fn spawn_hud(commands: &mut Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Px(62.0),
                padding: UiRect::axes(Val::Px(24.0), Val::Px(8.0)),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.035, 0.03, 0.94)),
            ZIndex(20),
        ))
        .with_children(|bar| {
            bar.spawn((
                Text::new("HIGHWAY RUN"),
                TextFont {
                    font_size: 25.0,
                    ..default()
                },
                TextColor(Color::srgb(0.96, 0.77, 0.36)),
            ));
            bar.spawn((
                Text::new("SCORE 000000   BEST 000000   NEAR MISSES 0   130 KM/H"),
                TextFont {
                    font_size: 19.0,
                    ..default()
                },
                TextColor(Color::srgb(0.91, 0.93, 0.87)),
                HudLabel(HudKind::Stats),
            ));
        });

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(30.0),
                top: Val::Px(70.0),
                width: Val::Percent(40.0),
                height: Val::Px(30.0),
                padding: UiRect::all(Val::Px(4.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.035, 0.03, 0.0)),
            ZIndex(20),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("DODGE THE TRAFFIC  •  NEAR MISSES GIVE BONUS POINTS"),
                TextFont {
                    font_size: 15.0,
                    ..default()
                },
                TextColor(Color::srgb(0.96, 0.91, 0.72)),
                HudLabel(HudKind::Banner),
            ));
        });

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                bottom: Val::Px(0.0),
                width: Val::Percent(100.0),
                min_height: Val::Px(44.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.025, 0.035, 0.03, 0.92)),
            ZIndex(20),
        ))
        .with_children(|bar| {
            bar.spawn((
                Text::new("A / D OR LEFT / RIGHT TO STEER     •     DODGE CARS     •     R TO RESTART AFTER A CRASH"),
                TextFont {
                    font_size: 15.0,
                    ..default()
                },
                TextColor(Color::srgb(0.82, 0.86, 0.79)),
                HudLabel(HudKind::Controls),
            ));
        });
}

fn steer_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    game: Res<Highway>,
    mut player: Query<&mut Transform, With<Player>>,
) {
    if game.crashed {
        return;
    }

    let Ok(mut transform) = player.single_mut() else {
        return;
    };

    let mut direction = 0.0;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        direction -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        direction += 1.0;
    }

    transform.translation.x += direction * 470.0 * time.delta_secs();
    transform.translation.x = transform.translation.x.clamp(-245.0, 245.0);

    // A tiny lean makes steering easier to read while keeping the sprite crisp.
    transform.rotation = Quat::from_rotation_z(-direction * 0.055);
}

fn scroll_road(
    time: Res<Time>,
    mut game: ResMut<Highway>,
    mut stripes: Query<&mut Transform, With<RoadStripe>>,
) {
    if game.crashed {
        return;
    }

    let scroll = game.speed * time.delta_secs();
    game.distance += scroll * 0.055;
    game.speed = (260.0 + game.distance * 0.055).min(520.0);

    for mut transform in &mut stripes {
        transform.translation.y -= scroll;
        if transform.translation.y < -500.0 {
            transform.translation.y += 1040.0;
        }
    }
}

fn move_traffic(
    time: Res<Time>,
    game: Res<Highway>,
    mut commands: Commands,
    mut traffic: Query<(Entity, &mut Transform, &Traffic)>,
) {
    if game.crashed {
        return;
    }

    for (entity, mut transform, car) in &mut traffic {
        transform.translation.y -= game.speed * car.speed_factor * time.delta_secs();
        if transform.translation.y < -510.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn spawn_traffic(
    mut commands: Commands,
    time: Res<Time>,
    mut game: ResMut<Highway>,
    art: Res<Art>,
    traffic: Query<(&Transform, &Traffic)>,
) {
    if game.crashed {
        return;
    }

    game.spawn_timer.tick(time.delta());
    if !game.spawn_timer.just_finished() || traffic.iter().count() >= 10 {
        return;
    }

    // Choose a lane that has enough room near the spawn edge.
    let start_lane = (next_random(&mut game.rng) % 4) as usize;
    let mut chosen_lane = None;
    for offset in 0..4 {
        let lane = (start_lane + offset) % 4;
        let occupied = traffic.iter().any(|(transform, car)| {
            car.lane == lane && transform.translation.y > 190.0
        });
        if !occupied {
            chosen_lane = Some(lane);
            break;
        }
    }
    let Some(lane) = chosen_lane else {
        return;
    };

    // The atlas contains six clean vehicle types from the supplied ZIP.
    let choices: [(usize, f32, f32, f32); 6] = [
        (0, 52.0, 68.0, 25.0),  // sedan
        (2, 56.0, 72.0, 27.0),  // pickup
        (4, 66.0, 82.0, 34.0),  // medium truck
        (6, 54.0, 70.0, 26.0),  // SUV
        (8, 52.0, 68.0, 25.0),  // sports car
        (10, 66.0, 82.0, 34.0), // box truck
    ];
    let pick = (next_random(&mut game.rng) as usize) % choices.len();
    let (frame, width, height, collision_radius) = choices[pick];
    let variation = (next_random(&mut game.rng) % 1000) as f32 / 1000.0;

    let mut sprite = Sprite::from_atlas_image(
        art.vehicles.clone(),
        TextureAtlas {
            layout: art.layout.clone(),
            index: frame,
        },
    );
    sprite.custom_size = Some(Vec2::new(width, height));

    commands.spawn((
        sprite,
        Transform::from_xyz(LANE_X[lane], 500.0, 3.0),
        Traffic {
            lane,
            speed_factor: 0.78 + variation * 0.42,
            collision_radius,
            passed: false,
        },
    ));
}

fn check_traffic(
    mut game: ResMut<Highway>,
    player: Query<&Transform, With<Player>>,
    mut traffic: Query<(&Transform, &mut Traffic)>,
) {
    if game.crashed {
        return;
    }

    let Ok(player_transform) = player.single() else {
        return;
    };
    let player_x = player_transform.translation.x;

    for (transform, mut car) in &mut traffic {
        let dx = (transform.translation.x - player_x).abs();
        let dy = (transform.translation.y - PLAYER_Y).abs();

        if dy < 48.0 && dx < car.collision_radius + 20.0 {
            game.crashed = true;
            game.best = game.best.max(game.score);
            break;
        }

        if !car.passed && transform.translation.y < PLAYER_Y - 70.0 {
            car.passed = true;
            game.score += 10;

            if dx < 102.0 && dx > car.collision_radius + 20.0 {
                game.near_misses += 1;
                game.score += 25;
            }
            game.best = game.best.max(game.score);
        }
    }
}

fn restart_game(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut game: ResMut<Highway>,
    traffic: Query<Entity, With<Traffic>>,
    mut player: Query<&mut Transform, With<Player>>,
) {
    if !game.crashed || !keys.just_pressed(KeyCode::KeyR) {
        return;
    }

    for entity in &traffic {
        commands.entity(entity).despawn();
    }

    if let Ok(mut transform) = player.single_mut() {
        transform.translation = Vec3::new(70.0, PLAYER_Y, 5.0);
        transform.rotation = Quat::IDENTITY;
    }

    game.score = 0;
    game.near_misses = 0;
    game.distance = 0.0;
    game.speed = 260.0;
    game.crashed = false;
    game.spawn_timer.reset();
}

fn update_hud(game: Res<Highway>, mut labels: Query<(&mut Text, &HudLabel)>) {
    for (mut text, label) in &mut labels {
        match label.0 {
            HudKind::Stats => {
                let kmh = (game.speed * 0.5) as u32;
                text.0 = format!(
                    "SCORE {:06}   BEST {:06}   NEAR MISSES {}   {} KM/H",
                    game.score, game.best, game.near_misses, kmh
                );
            }
            HudKind::Banner => {
                text.0 = if game.crashed {
                    format!("CRASHED!  FINAL SCORE: {}  •  PRESS R TO DRIVE AGAIN", game.score)
                } else {
                    "DODGE THE TRAFFIC  •  NEAR MISSES GIVE BONUS POINTS".into()
                };
            }
            HudKind::Controls => {
                text.0 = if game.crashed {
                    "PRESS R TO RESTART     •     TRY TO BEAT YOUR BEST SCORE".into()
                } else {
                    "A / D OR LEFT / RIGHT TO STEER     •     DODGE CARS     •     NEAR MISSES = BONUS".into()
                };
            }
        }
    }
}

fn next_random(state: &mut u32) -> u32 {
    // Small deterministic xorshift generator: no heap allocation or external RNG required.
    let mut value = *state;
    value ^= value << 13;
    value ^= value >> 17;
    value ^= value << 5;
    *state = value;
    value
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start_game() {
    build_app();
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run_game() {
    build_app();
}
