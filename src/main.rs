use bevy::{
    camera::visibility::RenderLayers, core_pipeline::tonemapping::Tonemapping, log::*, prelude::*,
};
use clap::{self, Parser};

use crate::state::GameState;
use shared::*;

mod exploration;
mod loading;
mod materials;
mod shared;
mod state;

#[derive(Debug, clap::Parser)]
struct CLIArgs {
    #[clap(long, help = "Run in server mode")]
    is_server: bool,
}

fn main() {
    let args = CLIArgs::parse();

    let mut app = App::new();
    if args.is_server {
        info!("Running in server mode");
        app.add_plugins((
            //RenetServerPlugin,
        ));
    } else {
        info!("Running in client mode");
        app.add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Bofus".to_string(),
                    ..default()
                }),
                ..default()
            }),
            // RenetClientPlugin,
            materials::Plugin,
            exploration::Plugin,
        ))
        .init_state::<GameState>()
        .add_systems(Startup, spawn_ui_camera);

        #[cfg(debug_assertions)]
        app.add_plugins((
            // bevy::diagnostic::LogDiagnosticsPlugin::default(),
            // bevy::diagnostic::FrameTimeDiagnosticsPlugin::default(),
            // bevy::gizmos::GizmoPlugin,
        ));

        app.run();
    }
}

fn spawn_ui_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            order: 0,
            ..default()
        },
        Tonemapping::None,
        RenderLayers::layer(1),
    ));
}
