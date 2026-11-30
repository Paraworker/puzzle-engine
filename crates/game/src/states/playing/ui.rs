use crate::states::{
    AppState,
    game_setup::LoadedRules,
    playing::{
        PlayingMarker,
        phases::{GamePhase, placing::start_place_piece},
        session::GameSession,
    },
};
use bevy::{
    input::mouse::MouseScrollUnit,
    picking::hover::Hovered,
    prelude::*,
    ui::{InteractionDisabled, Pressed},
    ui_widgets::{Activate, ActivateOnPress, Button},
};
use rulery::piece::PieceModel;

const TEXT_COLOR: Color = Color::srgb(0.9, 0.9, 0.9);
const PANEL_BG: Color = Color::srgb(0.118, 0.118, 0.118);
const TOP_BG: Color = Color::srgba(0.118, 0.118, 0.118, 0.75);

const BTN_NORMAL: Color = Color::srgba(0.15, 0.15, 0.15, 0.9);
const BTN_HOVERED: Color = Color::srgba(0.45, 0.45, 0.45, 0.9);
const BTN_PRESSED: Color = Color::srgb(0.85, 0.85, 0.85);
const BTN_DISABLED: Color = Color::srgba(0.1, 0.1, 0.1, 0.6);

const BORDER_NORMAL: Color = Color::srgba(0.0, 0.0, 0.0, 0.9);
const BORDER_HOVERED: Color = Color::WHITE;

/// The text shown in the top status bar (set by the phase systems).
#[derive(Resource)]
pub struct TopPanelText(pub String);

/// Marker for the top status bar's text entity.
#[derive(Component)]
pub struct TopPanelLabel;

/// Which bottom-panel row a count label/button belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Row {
    Stock,
    Captured,
}

/// A clickable "In Stock" button for a given piece model.
#[derive(Component)]
pub struct StockButton {
    model: PieceModel,
}

/// A count label whose text is refreshed for the current player each frame.
#[derive(Component)]
pub struct PieceCount {
    row: Row,
    model: PieceModel,
}

/// Spawns the in-game HUD: a top status bar and a bottom panel with one
/// "In Stock" / "Captured" entry per piece model.
pub fn setup_ui(mut commands: Commands, rules: Res<LoadedRules>) {
    let models: Vec<PieceModel> = rules.pieces().map(|(model, _)| model).collect();

    // Top status bar.
    commands.spawn((
        PlayingMarker,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(0.0),
            left: Val::Px(0.0),
            width: Val::Percent(100.0),
            padding: UiRect::axes(Val::Px(0.0), Val::Px(10.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(TOP_BG),
        children![(
            TopPanelLabel,
            Text::new(""),
            TextFont {
                font_size: FontSize::Px(24.0),
                ..default()
            },
            TextColor(TEXT_COLOR),
        )],
    ));

    // Bottom panel.
    commands
        .spawn((
            PlayingMarker,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                padding: UiRect::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(PANEL_BG),
        ))
        .with_children(|panel| {
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        min_width: Val::Px(0.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(6.0),
                        overflow: Overflow::scroll_x(),
                        ..default()
                    },
                    ScrollPosition::default(),
                ))
                .observe(scroll_stock_panel)
                .with_children(|content| {
                    spawn_row(content, "In Stock", Row::Stock, &models);
                    spawn_row(content, "Captured", Row::Captured, &models);
                });
        });
}

fn scroll_stock_panel(
    mut event: On<PointerScroll>,
    mut panels: Query<(&mut ScrollPosition, &ComputedNode)>,
) {
    let Ok((mut position, computed)) = panels.get_mut(event.entity) else {
        return;
    };
    let scale = match event.unit {
        MouseScrollUnit::Line => 32.0,
        MouseScrollUnit::Pixel => 1.0,
    };
    // Accept both horizontal trackpad gestures and an ordinary vertical mouse wheel.
    let delta = if event.x != 0.0 { event.x } else { event.y };
    let max = ((computed.content_size().x - computed.size().x) * computed.inverse_scale_factor())
        .max(0.0);
    position.x = (position.x - delta * scale).clamp(0.0, max);
    event.propagate(false);
}

/// Spawns one labelled row of per-model count entries.
fn spawn_row(panel: &mut ChildSpawnerCommands, header: &str, row: Row, models: &[PieceModel]) {
    panel
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|line| {
            line.spawn((
                Text::new(header),
                TextLayout::no_wrap(),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(TEXT_COLOR),
            ));

            for &model in models {
                let entry = Node {
                    flex_shrink: 0.0,
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                };

                let count = (
                    PieceCount { row, model },
                    Text::new(""),
                    TextLayout::no_wrap(),
                    TextFont {
                        font_size: FontSize::Px(18.0),
                        ..default()
                    },
                    TextColor(TEXT_COLOR),
                );

                match row {
                    // "In Stock" entries are clickable buttons.
                    Row::Stock => {
                        line.spawn((
                            Button,
                            ActivateOnPress,
                            Hovered::default(),
                            StockButton { model },
                            entry,
                            BorderColor::all(BORDER_NORMAL),
                            BackgroundColor(BTN_NORMAL),
                            children![count],
                        ))
                        .observe(handle_stock_button);
                    }
                    // "Captured" entries are read-only.
                    Row::Captured => {
                        line.spawn((
                            entry,
                            BorderColor::all(BORDER_NORMAL),
                            BackgroundColor(BTN_DISABLED),
                            children![count],
                        ));
                    }
                }
            }
        });
}

/// Mirrors [`TopPanelText`] into the top status bar.
pub fn update_top_panel(text: Res<TopPanelText>, mut query: Query<&mut Text, With<TopPanelLabel>>) {
    if let Ok(mut label) = query.single_mut() {
        if label.0 != text.0 {
            label.0 = text.0.clone();
        }
    }
}

/// Refreshes every count label and stock-button appearance for the player whose
/// turn it currently is.
pub fn update_buttons(
    mut commands: Commands,
    session: Res<GameSession>,
    phase: Res<State<GamePhase>>,
    next_state: Res<NextState<AppState>>,
    mut labels: Query<(&PieceCount, &mut Text)>,
    mut buttons: Query<(
        Entity,
        &StockButton,
        &Hovered,
        Has<Pressed>,
        Has<InteractionDisabled>,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    let (_, player) = session.players.get_by_index(session.turn.current_player());

    for (count, mut text) in &mut labels {
        let state = player.piece(count.model);
        let value = match count.row {
            Row::Stock => state.stock().to_string(),
            Row::Captured => state.captured().to_string(),
        };
        let text_value = format!("{}: {}", count.model, value);
        if text.0 != text_value {
            text.0 = text_value;
        }
    }

    let selecting =
        matches!(phase.get(), GamePhase::Selecting) && matches!(*next_state, NextState::Unchanged);

    for (entity, button, hovered, pressed, disabled, mut bg, mut border) in &mut buttons {
        let enabled = selecting && !player.piece(button.model).stock().is_depleted();

        if enabled && disabled {
            commands.entity(entity).remove::<InteractionDisabled>();
        } else if !enabled && !disabled {
            commands
                .entity(entity)
                .insert(InteractionDisabled)
                .remove::<Pressed>();
        }

        let (fill, edge) = if !enabled {
            (BTN_DISABLED, BORDER_NORMAL)
        } else if pressed {
            (BTN_PRESSED, BORDER_HOVERED)
        } else if hovered.get() {
            (BTN_HOVERED, BORDER_HOVERED)
        } else {
            (BTN_NORMAL, BORDER_NORMAL)
        };

        *bg = fill.into();
        border.set_all(edge);
    }
}

/// Starts placing a piece when its in-stock button is clicked.
fn handle_stock_button(
    activation: On<Activate>,
    mut commands: Commands,
    session: Res<GameSession>,
    phase: Res<State<GamePhase>>,
    next_state: Res<NextState<AppState>>,
    mut next_phase: ResMut<NextState<GamePhase>>,
    buttons: Query<&StockButton>,
) {
    // Pieces can only be placed from the selecting phase.
    if !matches!(phase.get(), GamePhase::Selecting) || !matches!(*next_state, NextState::Unchanged)
    {
        return;
    }

    // Avoid a duplicate transition.
    if let NextState::Pending(_) = *next_phase {
        return;
    }

    let (color, player) = session.players.get_by_index(session.turn.current_player());

    let Ok(button) = buttons.get(activation.entity) else {
        return;
    };
    if !player.piece(button.model).stock().is_depleted() {
        start_place_piece(&mut commands, &mut next_phase, button.model, color);
    }
}
