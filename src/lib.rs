#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

#[cfg(feature = "animation")]
pub use animation;
pub use functions::*;
pub use proc_macros::*;
#[cfg(feature = "ui")]
pub use ui;

use bevy::input::keyboard::KeyCode;

/// Keycodes for upwards movement
pub const UP_KEYCODES: [KeyCode; 2] = [KeyCode::KeyW, KeyCode::ArrowUp];
/// Keycodes for leftwards movement
pub const LEFT_KEYCODES: [KeyCode; 2] = [KeyCode::KeyA, KeyCode::ArrowLeft];
/// Keycodes for downwards movement
pub const DOWN_KEYCODES: [KeyCode; 2] = [KeyCode::KeyS, KeyCode::ArrowDown];
/// Keycodes for rightwards movement
pub const RIGHT_KEYCODES: [KeyCode; 2] = [KeyCode::KeyD, KeyCode::ArrowRight];
