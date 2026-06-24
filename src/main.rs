use bevy::{prelude::*, window::PrimaryWindow};


fn main() {
    App::new()
    .add_plugins(DefaultPlugins)
    .add_startup_system(spawn_camera)
    .add_startup_system(spawn_player)
    .add_system(player_mover)
    .add_system(confind_player)
    .run();
}

fn spawn_camera (
    mut cmd: Commands,
    windowQ: Query<&Window, With<PrimaryWindow>>
) {
    let win = windowQ.get_single().unwrap();
    cmd.spawn((
        Camera2dBundle {
            transform: Transform::from_xyz(win.width() / 2.0, win.height() / 2.0, 0.0),
            ..default()
        },
    ));
}

#[derive(Component)]
pub struct Player {}

fn spawn_player(
    mut cmd: Commands,
    windowQ: Query<&Window, With<PrimaryWindow>>,
    asset_server: Res<AssetServer>,
    // Res means Resources... media, system etc..
) {
    let win = windowQ.get_single().unwrap();
    cmd.spawn((
        SpriteBundle {
            transform: Transform::from_xyz(win.width() / 2.0, win.height() / 2.0, 0.0)
            .with_scale(Vec3::new(0.2, 0.2, 1.0)),
            texture: asset_server.load("sprites/bhunia_swarnarup.png"),
            ..default()
        },
        Player {}
    ));
}

/*
    SpriteBundle -> packed the "Transform" component with Player..
    which we'll be using right now
*/
const SPEED: f32 = 2000.0;
fn player_mover(
    keyboard_input: Res<Input<KeyCode>>,
    mut player: Query<&mut Transform, With<Player>>,
    time: Res<Time>                         // These Time and Input <- resources are important
) {
    if let Ok(mut tf_component) = player.get_single_mut() {
        let mut dir = Vec3::ZERO;
        if keyboard_input.pressed(KeyCode::Left) || keyboard_input.pressed(KeyCode::A) {
            dir += Vec3::new(-1.0, 0.0, 0.0);
        }
        if keyboard_input.pressed(KeyCode::Right) || keyboard_input.pressed(KeyCode::D) {
            dir += Vec3::new(1.0, 0.0, 0.0);
        }
        if keyboard_input.pressed(KeyCode::Up) || keyboard_input.pressed(KeyCode::W) {
            dir += Vec3::new(0.0, 1.0, 0.0);
        }
        if keyboard_input.pressed(KeyCode::Down) || keyboard_input.pressed(KeyCode::S) {
            dir += Vec3::new(0.0, -1.0, 0.0);
        }
        
        if dir.length() > 1.0 {
            dir = dir.normalize();
        }
        tf_component.translation += dir * SPEED * time.delta_seconds();
    }
}



fn confind_player(
    mut player: Query<&mut Transform, With<Player>>,
    windowQ: Query<&Window, With<PrimaryWindow>>
) {
    let win = windowQ.get_single().unwrap();
    if let Ok(mut tf_component) = player.get_single_mut() {
        if tf_component.translation.x > win.width() {
            tf_component.translation.x = win.width();
        }
        if tf_component.translation.x < 0.0 {
            tf_component.translation.x = 0.0;
        }
        if tf_component.translation.y > win.height() {
            tf_component.translation.y = win.height();
        }
        if tf_component.translation.y < 0.0 {
            tf_component.translation.y = 0.0;
        }
    }
}