use bevy::prelude::*;

use crate::game_state::GameState;

pub struct Plugin;

impl bevy::app::Plugin for Plugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, startup)
            .add_systems(Update, update);
    }
}

#[derive(Component)]
enum UiText {
    Blocking,
    Turn,
}

fn startup(mut commands: Commands) {
    // blocking text, centred
    commands
        .spawn(Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_child((
            Text::default(),
            TextFont::from_font_size(32.0),
            UiText::Blocking,
        ));

    // turn text
    commands.spawn((
        Text::default(),
        TextFont::from_font_size(24.0),
        Node {
            position_type: PositionType::Absolute,
            top: px(5),
            left: px(5),
            ..default()
        },
        UiText::Turn,
    ));
}

fn update(game_state: Res<GameState>, mut query: Query<(&mut Text, &UiText)>) {
    for (mut text, ui_text) in &mut query {
        match ui_text {
            UiText::Blocking => {
                text.0 = game_state.blocking_message.clone().unwrap_or_default();
            }
            UiText::Turn => {
                text.0 = if game_state.blocking_message.is_some() {
                    ""
                } else if game_state.is_crosses {
                    "Your turn. You are crosses."
                } else {
                    "Your turn. You are noughts."
                }
                .to_string();
            }
        }
    }
}
