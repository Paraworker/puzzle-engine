use crate::states::AppStatePlugin;
use bevy::prelude::*;
use bevy_tweening::TweeningPlugin;
use rulery::{RulesError, pos::Pos};
use thiserror::Error;

mod assets;
mod expr_contexts;
mod states;

#[derive(Debug, Error)]
pub enum GameError {
    #[error("no active player")]
    NoActivePlayer,
    #[error("no last action")]
    NoLastAction,
    #[error("piece already exists at position: {0}")]
    DuplicatePiece(Pos),
    #[error("no piece at position: {0}")]
    NoPieceAtPos(Pos),
    #[error("rules error: {0}")]
    Rules(#[from] RulesError),
}

fn new_window_plugin() -> WindowPlugin {
    const WINDOW_TITLE: &str = "Crazy Puzzle";

    WindowPlugin {
        primary_window: Some(Window {
            title: WINDOW_TITLE.to_string(),
            ..default()
        }),
        ..default()
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(new_window_plugin()))
        .add_plugins(MeshPickingPlugin)
        .add_plugins(TweeningPlugin)
        .add_plugins(AppStatePlugin)
        .run();
}
