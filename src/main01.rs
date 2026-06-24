use std::process::Command;

use bevy::prelude::*;

// IDEA:
// Entity (Unique Id)   | Component (an object)     | System (function that works on data)
// basically Rust u32   | Rust struct               | Rust function
fn main() {
    App::new()
    .add_plugins(DefaultPlugins)
    .add_plugin(MyPlugin).run();
}

pub struct MyPlugin;

impl Plugin for MyPlugin {
    fn build(&self, app: &mut App) {
        app.add_startup_system(shout).add_system(print_entity);
    }
}

fn shout(mut cmd: Commands) {
    cmd.spawn(
        MyEntity {
        name: "Alice".to_string()
    });
    cmd.spawn(
        MyEntity {
        name: "Alex".to_string()
    });
}

fn print_entity(q: Query<&MyEntity>) {
    for n in q.iter() {
        println!("name: {}", n.name);
    }
}

#[derive(Component)]
pub struct MyEntity {
    pub name: String,
}