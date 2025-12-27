use bevy::prelude::*;
use bevy_simple_text_input::TextInputPlugin;
use clap::Parser;

mod exploration;
mod mainmenu;
mod save_file;
mod shaders;

#[derive(Resource, Parser, Debug)]
#[command(version, about, long_about = None)]
struct ProcessArgs {
    /// Name of the file to get the player info from
    #[cfg(debug_assertions)]
    #[arg(long)]
    player_info_file: Option<String>,
    /// Whether or not we want to open the map editor
    #[cfg(debug_assertions)]
    #[arg(long)]
    map_editor: bool,
    /// Draw map grid on top of background
    #[arg(long, short = 'g')]
    show_grid: bool,
}

#[allow(non_camel_case_types)]
#[derive(States, Debug, Clone, PartialEq, Eq, Hash)]
enum GameState {
    Startup,
    MainMenu,
    MainMenu_CharacterCreation,
    Exploration_Loading,
    Exploration,
}

fn main() {
    let args = ProcessArgs::parse();

    let mut app = App::new();
    app.add_plugins((DefaultPlugins, TextInputPlugin));
    app.insert_state(GameState::Startup);
    app.add_systems(OnEnter(GameState::Startup), transition_to_main_menu);

    exploration::init(&mut app);
    mainmenu::init(&mut app);
    save_file::init(&mut app);
    shaders::init(&mut app, &args);

    // #[cfg(debug_assertions)]
    // app.add_plugins(bevy::dev_tools::fps_overlay::FpsOverlayPlugin {
    //     config: bevy::dev_tools::fps_overlay::FpsOverlayConfig {
    //         enabled: false,
    //         ..default()
    //     },
    // });

    app.insert_resource(args);
    app.run();
}

fn transition_to_main_menu(mut next_state: ResMut<NextState<GameState>>) {
    info!("Startup complete");
    next_state.set(GameState::MainMenu);
}
