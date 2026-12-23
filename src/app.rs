//! Rune `AppSpec` builder shared by the desktop binary and headless tests.

use rune::AppSpec;

use crate::input::{handle_key, handle_poll};
use crate::state::{AppState, SCENES};
use crate::view::view;

/// Default window size for Standard mode.
pub const WINDOW_SIZE: (f32, f32) = (440.0, 700.0);

/// Builds the [`AppSpec`] for `rune-calc`.
pub fn app_spec() -> AppSpec<AppState> {
    AppSpec {
        min_size: Some((380.0, 580.0)),
        on_key: Some(handle_key),
        poll: Some(handle_poll),
        scenes: SCENES,
        ..AppSpec::new("Rune Calc", WINDOW_SIZE, AppState::new, view)
    }
}
