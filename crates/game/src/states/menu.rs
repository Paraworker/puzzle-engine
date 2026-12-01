use crate::states::{AppState, error::CurrentError, game_setup::LoadedRules};
use bevy::{
    ecs::system::NonSendMarker,
    picking::hover::Hovered,
    prelude::*,
    tasks::{IoTaskPool, Task, futures::check_ready},
    ui::Pressed,
    ui_widgets::{Activate, Button},
    window::PrimaryWindow,
    winit::WINIT_WINDOWS,
};
use rfd::{AsyncFileDialog, FileHandle};
use rulery::UncheckedGameRules;

const BUTTON_NORMAL: Color = Color::srgba(0.15, 0.15, 0.15, 0.6);
const BUTTON_HOVERED: Color = Color::srgba(0.55, 0.55, 0.55, 0.6);
const BUTTON_PRESSED: Color = Color::srgba(1.0, 1.0, 1.0, 1.0);

const BUTTON_BORDER_NORMAL: Color = Color::srgba(0.0, 0.0, 0.0, 0.9);
const BUTTON_BORDER_HOVERED: Color = Color::srgba(1.0, 1.0, 1.0, 1.0);
const BUTTON_BORDER_PRESSED: Color = Color::srgba(1.0, 1.0, 1.0, 1.0);

const BG_PATH: &str = "textures/menu_bg.png";
const LOGO_PATH: &str = "textures/logo.png";

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<OpenRulesDialog>()
            .add_systems(OnEnter(AppState::Menu), on_enter)
            .add_systems(
                Update,
                (update, pick_rules_file).run_if(in_state(AppState::Menu)),
            )
            .add_systems(OnExit(AppState::Menu), on_exit);
    }
}

#[derive(Component)]
struct MenuMarker;

#[derive(Message)]
struct OpenRulesDialog;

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
            (BUTTON_PRESSED, BUTTON_BORDER_PRESSED)
        } else if hovered.get() {
            (BUTTON_HOVERED, BUTTON_BORDER_HOVERED)
        } else {
            (BUTTON_NORMAL, BUTTON_BORDER_NORMAL)
        };
        *color = fill.into();
        border.set_all(edge);
    }
}

fn on_activate(_: On<Activate>, mut requests: MessageWriter<OpenRulesDialog>) {
    requests.write(OpenRulesDialog);
}

fn pick_rules_file(
    _main_thread: NonSendMarker,
    primary_window: Single<Entity, With<PrimaryWindow>>,
    mut requests: MessageReader<OpenRulesDialog>,
    mut picker: Local<Option<Task<Option<FileHandle>>>>,
    mut commands: Commands,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let requested = !requests.is_empty();
    requests.clear();

    if requested && picker.is_none() {
        let dialog = AsyncFileDialog::new()
            .set_title("Open Rules")
            .add_filter("RON file", &["ron"]);
        // Create the native dialog on the main thread, then await it off-thread.
        let selection = WINIT_WINDOWS.with_borrow(|windows| {
            let dialog = match windows.get_window(*primary_window) {
                Some(window) => dialog.set_parent(&**window),
                None => dialog,
            };
            dialog.pick_file()
        });
        *picker = Some(IoTaskPool::get().spawn(selection));
    }

    let Some(selection) = picker.as_mut().and_then(check_ready) else {
        return;
    };
    *picker = None;
    let Some(file) = selection else {
        return;
    };

    match UncheckedGameRules::load(file.path()).and_then(UncheckedGameRules::check) {
        Ok(rules) => {
            commands.insert_resource(LoadedRules(rules));
            next_state.set(AppState::GameSetup);
        }
        Err(err) => {
            commands.insert_resource(CurrentError(err.into()));
            next_state.set(AppState::Error);
        }
    }
}

fn on_enter(mut commands: Commands, asset_server: Res<AssetServer>) {
    // camera
    commands.spawn((Camera2d, MenuMarker));

    // ui
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            MenuMarker,
        ))
        .with_children(|parent| {
            // logo and button
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|parent| {
                    parent.spawn(spacer());
                    parent.spawn(logo(asset_server.load(LOGO_PATH)));
                    parent.spawn(spacer());
                    parent.spawn(button("Open Rules")).observe(on_activate);
                    parent.spawn(spacer());
                });

            // background
            parent.spawn(background(asset_server.load(BG_PATH)));
        });
}

fn on_exit(mut commands: Commands, entities: Query<Entity, With<MenuMarker>>) {
    for entity in entities {
        commands.entity(entity).despawn();
    }
}

fn logo(image: Handle<Image>) -> impl Bundle + 'static {
    (
        Node {
            width: Val::Percent(40.0),
            height: Val::Auto,
            ..default()
        },
        ImageNode { image, ..default() },
    )
}

fn spacer() -> impl Bundle + 'static {
    Node {
        flex_grow: 1.0,
        ..default()
    }
}

fn button(text: impl Into<String>) -> impl Bundle + 'static {
    (
        Button,
        Hovered::default(),
        Node {
            width: Val::Px(240.0),
            height: Val::Px(80.0),
            border: UiRect::all(Val::Px(5.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Px(12.0)),
            ..default()
        },
        BorderColor::all(BUTTON_BORDER_NORMAL),
        BackgroundColor(BUTTON_NORMAL),
        children![(
            Text::new(text),
            TextFont {
                font_size: FontSize::Px(28.0),
                ..default()
            },
            TextColor(Color::srgb(0.9, 0.9, 0.9)),
            TextShadow {
                offset: Vec2::new(1.0, 2.0),
                color: BUTTON_BORDER_NORMAL.with_alpha(0.55),
            },
        )],
    )
}

fn background(image: Handle<Image>) -> impl Bundle + 'static {
    (
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            top: Val::Px(0.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            bottom: Val::Px(0.0),
            ..default()
        },
        ImageNode::new(image).with_mode(NodeImageMode::Stretch),
        GlobalZIndex(-1),
    )
}
