use bevy::{
    DefaultPlugins,
    app::{App, Startup, Update},
    camera::Camera2d,
    color::Color,
    ecs::system::{Commands, Res, Single},
    input::{ButtonInput, keyboard::KeyCode},
    math::{Vec2, Vec3},
    sprite::Text2d,
    text::{TextColor, TextFont},
    time::Time,
    transform::components::Transform,
    utils::default,
};

use crate::player::Player;

mod player;

const PLAYER_DEFAULT_SPEED: f32 = 300.0;

fn main() {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, move_player)
        .run();
}

fn setup(mut cmd: Commands) {
    cmd.spawn(Camera2d);

    cmd.spawn((
        Text2d::new("@"),
        TextFont {
            font_size: 12.0,
            font: default(),
            ..default()
        },
        TextColor(Color::WHITE),
        Transform::from_translation(Vec3::ZERO),
        Player {
            speed: PLAYER_DEFAULT_SPEED,
        },
    ));
}

fn move_player(
    input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Single<(&mut Transform, &Player)>,
) {
    let mut direction = Vec2::ZERO;
    if input.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }
    if input.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }
    if input.pressed(KeyCode::KeyW) {
        direction.y += 1.0;
    }
    if input.pressed(KeyCode::KeyS) {
        direction.y -= 1.0;
    }

    if direction != Vec2::ZERO {
        let delta = direction.normalize() * query.1.speed * time.delta_secs();
        query.0.translation.x += delta.x;
        query.0.translation.y += delta.y;
    }
}
