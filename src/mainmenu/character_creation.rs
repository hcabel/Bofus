use crate::{GameState, exploration::map::tile, save_file::SaveFile};
use bevy::{prelude::*, ui::FocusPolicy};
use bevy_simple_text_input::{
    TextInput, TextInputInactive, TextInputPlaceholder, TextInputSettings, TextInputSubmitEvent,
    TextInputSystem, TextInputTextFont, TextInputValue,
};

pub fn init(app: &mut App) {
    app.add_systems(OnEnter(GameState::MainMenu_CharacterCreation), spawn_menu)
        .add_systems(
            Update,
            (text_input_listener, text_input_focus)
                .after(TextInputSystem)
                .run_if(in_state(GameState::MainMenu_CharacterCreation)),
        )
        .add_systems(
            OnExit(GameState::MainMenu_CharacterCreation),
            super::despawn_currently_opened_menu,
        );
}

pub fn open_character_creation_menu_on_click(
    _trigger: Trigger<Pointer<Released>>,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    next_game_state.set(GameState::MainMenu_CharacterCreation);
}

const TEXT_INPUT_BORDER_COLOR_ACTIVE: Color = Color::srgb(0.75, 0.52, 0.99);
const TEXT_INPUT_BORDER_COLOR_INACTIVE: Color = Color::srgb(0.25, 0.25, 0.25);

fn spawn_menu(mut commands: Commands) {
    let width_percent = 50.0;
    let height_percent = 80.0;
    let mut root = commands.spawn((
        Node {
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
        },
        Interaction::None,
    ));
    root.with_children(|parent| {
        // --- Character creation title ---
        parent.spawn((
            Text::new("--- Character Creation ---"),
            TextFont {
                font_size: 30.0,
                ..default()
            },
        ));

        // --- Character name input ---
        parent.spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(50.0),
                border: UiRect::all(Val::Px(5.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                margin: UiRect::bottom(Val::Px(20.0)),
                ..default()
            },
            BorderColor(TEXT_INPUT_BORDER_COLOR_INACTIVE),
            FocusPolicy::Block,
            TextInputInactive(true),
            TextInput,
            TextInputTextFont(TextFont {
                font_size: 12.0,
                ..default()
            }),
            TextInputSettings {
                retain_on_submit: true,
                ..default()
            },
            TextInputPlaceholder {
                value: "Enter character name...".to_string(),
                text_color: Some(TextColor(Color::hsl(0.0, 0.0, 0.1))),
                ..default()
            },
        ));

        // --- Create character button ---
        let mut submit = parent.spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(50.0),
                border: UiRect::all(Val::Px(5.0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BorderColor(Color::WHITE),
        ));
        submit.observe(
            |_trigger: Trigger<Pointer<Released>>,
             mut next_game_state: ResMut<NextState<GameState>>,
             q_text_input_value: Query<&TextInputValue>| {
                // Save file to disk
                let text_input_value = q_text_input_value
                    .single()
                    .expect("TextInputValue should be present")
                    .0
                    .trim();
                if text_input_value.is_empty() {
                    warn!("Character name cannot be empty.");
                    return;
                }
                info!("Creating character with name: {}", text_input_value);
                let new_file = SaveFile {
                    name: text_input_value.to_string(),
                    last_location: tile::Coordinate::new(5, 20),
                };
                new_file.save(text_input_value).unwrap();
                next_game_state.set(GameState::MainMenu);
            },
        );
        submit.with_child((
            Text::new("+"),
            TextFont {
                font_size: 20.0,
                ..default()
            },
        ));
    });
    let root_id = root.id();
    commands.insert_resource(super::OpenedMenuRootNode(root_id));
}

fn text_input_listener(
    mut events: EventReader<TextInputSubmitEvent>,
    mut q_text_input: Query<(Entity, &mut TextInputInactive, &mut BorderColor)>,
) {
    for event in events.read() {
        info!("{:?} submitted: {}", event.entity, event.value);
        for (entity, mut inactive, mut border_color) in &mut q_text_input {
            if entity == event.entity {
                inactive.0 = true;
                *border_color = TEXT_INPUT_BORDER_COLOR_INACTIVE.into();
            }
        }
        break;
    }
}

fn text_input_focus(
    query: Query<(Entity, &Interaction), Changed<Interaction>>,
    mut q_text_input: Query<(Entity, &mut TextInputInactive, &mut BorderColor)>,
) {
    for (interaction_entity, interaction) in &query {
        if *interaction == Interaction::Pressed {
            for (entity, mut inactive, mut border_color) in &mut q_text_input {
                if entity == interaction_entity {
                    inactive.0 = false;
                    *border_color = TEXT_INPUT_BORDER_COLOR_ACTIVE.into();
                } else {
                    inactive.0 = true;
                    *border_color = TEXT_INPUT_BORDER_COLOR_INACTIVE.into();
                }
            }
        }
    }
}
