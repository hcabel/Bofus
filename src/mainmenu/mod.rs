use bevy::prelude::*;

use crate::{GameState, exploration::player, save_file::SaveFile};

mod character_creation;
mod fetch_player_info;

pub fn init(app: &mut App) {
    character_creation::init(app);
    fetch_player_info::init(app);
    app.add_systems(
        OnTransition {
            exited: GameState::Startup,
            entered: GameState::MainMenu,
        },
        spawn_ui_camera,
    )
    .add_systems(
        OnEnter(GameState::MainMenu),
        (fetch_player_info::spawn_task, spawn_main_menu),
    )
    .add_systems(
        Update,
        spawn_characters_button
            .run_if(in_state(GameState::MainMenu))
            .run_if(resource_added::<fetch_player_info::SaveFilesHandle>),
    )
    .add_systems(OnExit(GameState::MainMenu), despawn_currently_opened_menu)
    .add_systems(
        OnTransition {
            exited: GameState::MainMenu,
            entered: GameState::Exploration_Loading,
        },
        cleanup_menu_entities,
    );
}

/// Holds the root entity of the currently opened menu.
#[derive(Resource)]
struct OpenedMenuRootNode(Entity);

#[derive(Component)]
struct OpenedMenuObserver;

fn spawn_ui_camera(mut commands: Commands) {
    commands.spawn(Camera2d::default());
}

fn spawn_main_menu(mut commands: Commands) {
    let width_percent = 50.0;
    let height_percent = 80.0;
    let mut root = commands.spawn(Node {
        display: Display::Flex,
        width: Val::Percent(width_percent),
        height: Val::Percent(height_percent),
        top: Val::Percent((100.0 - height_percent) / 2.0),
        left: Val::Percent((100.0 - width_percent) / 2.0),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(5.0),
        border: UiRect::all(Val::Px(1.0)),
        ..default()
    });
    root.with_children(|parent| {
        // --- New character ---
        let mut new_character_button = parent.spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(50.0),
                border: UiRect::all(Val::Px(5.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                margin: UiRect::bottom(Val::Px(50.0)),
                ..default()
            },
            BorderRadius::all(Val::Px(10.0)),
            BorderColor(Color::WHITE),
        ));
        new_character_button.observe(character_creation::open_character_creation_menu_on_click);
        new_character_button.with_child((
            Text::new("+"),
            TextFont {
                font_size: 20.0,
                ..default()
            },
        ));

        // --- Quit game ---
        parent
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(50.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::hsl(0.0, 0.5, 0.5)),
            ))
            .with_child((
                Text::new("Quit game"),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
            ))
            .observe(quit_game_on_click);
    });
    let root_id = root.id();
    commands.insert_resource(OpenedMenuRootNode(root_id));
}

fn spawn_characters_button(
    mut commands: Commands,
    save_files: Res<fetch_player_info::SaveFilesHandle>,
    save_file_assets: Res<Assets<SaveFile>>,
    main_menu_root: Res<OpenedMenuRootNode>,
) {
    let mut root = commands.entity(main_menu_root.0);
    for save_file_handle in &save_files.0 {
        let save_file = save_file_assets
            .get(save_file_handle)
            .expect("Save file asset should be loaded");
        root.with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(50.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::hsl(120.0, 0.5, 0.5)),
                ))
                .observe(start_game_on_click)
                .with_child((
                    Text::new(&save_file.name),
                    TextFont {
                        font_size: 20.0,
                        ..default()
                    },
                ));
        });
    }
}

fn start_game_on_click(
    trigger: Trigger<Pointer<Released>>,
    mut commands: Commands,
    mut next_game_state: ResMut<NextState<GameState>>,
    save_file_assets: Res<Assets<SaveFile>>,
    save_files: Res<fetch_player_info::SaveFilesHandle>,
    q_text: Query<&Text>,
) {
    let entity = trigger.event().target;
    let text = q_text
        .get(entity)
        .expect("Text component should be present on the clicked entity");
    let save_file = save_files
        .0
        .iter()
        .find(|handle| {
            save_file_assets
                .get(handle.id())
                .map_or(false, |sf| sf.name == text.0)
        })
        .expect("Save file handle should be present for the clicked character");
    let save_file = save_file_assets
        .get(save_file)
        .expect("Save file asset should be loaded");
    info!("Starting game with character: {}", text.0);
    commands.insert_resource(player::Info(save_file.clone()));
    commands.insert_resource(player::Location(save_file.last_location));
    commands.remove_resource::<fetch_player_info::SaveFilesHandle>();
    next_game_state.set(GameState::Exploration_Loading);
}

fn quit_game_on_click(_: Trigger<Pointer<Released>>, mut exit: EventWriter<AppExit>) {
    exit.write(AppExit::Success);
}

/// remove all entities that compose the currently opened menu
fn despawn_currently_opened_menu(
    mut commands: Commands,
    main_menu_root: Res<OpenedMenuRootNode>,
    q_opened_menu_observer: Query<Entity, With<OpenedMenuObserver>>,
) {
    commands.entity(main_menu_root.0).despawn();
    commands.remove_resource::<OpenedMenuRootNode>();
    for entity in q_opened_menu_observer.iter() {
        commands.entity(entity).despawn();
    }
}

/// Cleanup entities that persist across menus
fn cleanup_menu_entities(mut commands: Commands, q_camera: Query<Entity, With<Camera2d>>) {
    for entity in q_camera.iter() {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<fetch_player_info::SaveFilesHandle>();
}
