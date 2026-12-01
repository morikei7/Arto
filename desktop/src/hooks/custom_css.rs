//! Hook that applies the user's `custom.css` to the current window and keeps it live.

use crate::custom_css::{
    build_apply_script, custom_css_path, ensure_watcher_started, read_custom_css,
    CUSTOM_CSS_CHANGED,
};
use dioxus::document;
use dioxus::prelude::*;
use tokio::sync::broadcast::error::RecvError;

fn apply(css: &str) {
    // Fire and forget: the script has no result to wait for.
    let _ = document::eval(&build_apply_script(css));
}

/// Apply `custom.css` to this window and update it whenever the file changes.
/// Call once per window component (main windows and child viewer windows).
pub fn use_custom_css() {
    use_future(move || async move {
        // Subscribe before reading so that no change is missed in between.
        let mut rx = CUSTOM_CSS_CHANGED.subscribe();
        ensure_watcher_started();
        apply(&read_custom_css(&custom_css_path()));

        loop {
            match rx.recv().await {
                Ok(css) => apply(&css),
                Err(RecvError::Lagged(_)) => apply(&read_custom_css(&custom_css_path())),
                Err(RecvError::Closed) => break,
            }
        }
    });
}
