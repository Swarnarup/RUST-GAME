use bevy::{prelude::*, window::PrimaryWindow};


fn main() {
    App::new()
    .add_plugins(DefaultPlugins)
    .add_startup_system(spawn_camera)
    .add_startup_system(spawn_player)
    .run();
}

fn spawn_camera (
    mut cmd: Commands,
    windowQ: Query<&Window, With<PrimaryWindow>>
) {
    let win = windowQ.get_single().unwrap();
    cmd.spawn((
        Camera2dBundle {
            transform: Transform::from_xyz(win.width() / 2.0, win.height() / 2.0, 0.0)
            .with_scale(Vec3::new(5.0, 1.0, 1.0)),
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
            transform: Transform::from_xyz(win.width() / 2.0, win.height() / 2.0, 0.0),
            texture: asset_server.load("sprites/bhunia_swarnarup.png"),
            ..default()
        },
        Player {}
    ));
}



