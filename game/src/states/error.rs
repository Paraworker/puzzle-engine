use crate::{GameError, states::AppState};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
    ui_widgets::{Activate, ActivateOnPress, Button},
};

const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.35, 0.35);

pub struct ErrorPlugin;

impl Plugin for ErrorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Error), on_enter)
            .add_systems(Update, update.run_if(in_state(AppState::Error)))
            .add_systems(OnExit(AppState::Error), on_exit);
    }
}

#[derive(Resource)]
pub struct CurrentError(pub GameError);

#[derive(Component)]
struct ErrorMarker;

fn on_enter(mut commands: Commands, error: Res<CurrentError>) {
    // camera
    commands.spawn((Camera2d, ErrorMarker));

    // ui
    commands
        .spawn((
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            ErrorMarker,
        ))
        .with_children(|parent| {
            parent.spawn(spacer());
            parent.spawn(label(error.0.to_string()));
            parent.spawn(spacer());
            parent.spawn(button()).observe(on_activate);
            parent.spawn(spacer());
        });
}

fn on_exit(mut commands: Commands, entities: Query<Entity, With<ErrorMarker>>) {
    for entity in entities {
        commands.entity(entity).despawn();
    }

    commands.remove_resource::<CurrentError>();
}

fn update(
    mut buttons: Query<
        (
            &Hovered,
            Has<Pressed>,
            &mut BackgroundColor,
            &mut BorderColor,
        ),
        With<Button>,
    >,
) {
    for (hovered, pressed, mut color, mut border) in &mut buttons {
        let (fill, edge) = if pressed {
            (PRESSED_BUTTON, Color::WHITE)
        } else if hovered.get() {
            (HOVERED_BUTTON, Color::WHITE)
        } else {
            (NORMAL_BUTTON, Color::BLACK)
        };
        *color = fill.into();
        border.set_all(edge);
    }
}

fn on_activate(_: On<Activate>, mut next_state: ResMut<NextState<AppState>>) {
    if matches!(*next_state, NextState::Unchanged) {
        next_state.set(AppState::Menu);
    }
}

fn label(err_msg: impl Into<String>) -> impl Bundle + 'static {
    (
        Node {
            width: Val::Percent(80.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![(
            Text::new(err_msg),
            TextFont {
                font_size: FontSize::Px(18.0),
                ..default()
            },
            TextColor(Color::srgb(0.9, 0.9, 0.9)),
        )],
    )
}

fn spacer() -> impl Bundle + 'static {
    Node {
        flex_grow: 1.0,
        ..default()
    }
}

fn button() -> impl Bundle + 'static {
    (
        Button,
        ActivateOnPress,
        Hovered::default(),
        Node {
            width: Val::Px(250.0),
            height: Val::Px(80.0),
            border: UiRect::all(Val::Px(5.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(12.0)),
            ..default()
        },
        BorderColor::all(Color::BLACK),
        BackgroundColor(NORMAL_BUTTON),
        children![(
            Text::new("Back to Menu"),
            TextFont {
                font_size: FontSize::Px(28.0),
                ..default()
            },
            TextColor(Color::srgb(0.9, 0.9, 0.9)),
            TextShadow::default(),
        )],
    )
}
