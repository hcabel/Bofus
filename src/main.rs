use std::os;

use bevy::{log::*, prelude::*};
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
            DefaultPlugins,
            // RenetClientPlugin,
            materials::Plugin,
            exploration::Plugin,
        ))
        .init_state::<GameState>();

        #[cfg(debug_assertions)]
        app.add_plugins((
            // bevy::diagnostic::LogDiagnosticsPlugin::default(),
            // bevy::diagnostic::FrameTimeDiagnosticsPlugin::default(),
            // bevy::gizmos::GizmoPlugin,
        ));

        app.run();
    }
}
