//! User-provided custom CSS (`custom.css` next to `config.json`).
//!
//! The file is applied to every window (see `hooks::use_custom_css`) and live-reloaded
//! through a single process-wide watcher that publishes changes on a broadcast channel.

use crate::config::Config;
use notify_debouncer_full::{
    new_debouncer,
    notify::{EventKind, RecursiveMode},
    DebounceEventResult,
};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Once};
use std::time::Duration;
use tokio::sync::broadcast;

const CUSTOM_CSS_FILENAME: &str = "custom.css";
const DEBOUNCE: Duration = Duration::from_millis(500);

/// Sample `custom.css`. Everything in it is commented out.
pub const TEMPLATE: &str = include_str!("custom_css/template.css");

/// Broadcast channel carrying the full new content of `custom.css` (empty when the file
/// is missing or unreadable). Subscribers call `.subscribe()` to get a receiver.
pub static CUSTOM_CSS_CHANGED: LazyLock<broadcast::Sender<String>> =
    LazyLock::new(|| broadcast::channel(16).0);

/// Derive the `custom.css` path from the path of `config.json`.
fn custom_css_path_for(config_path: &Path) -> PathBuf {
    match config_path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.join(CUSTOM_CSS_FILENAME),
        _ => PathBuf::from(CUSTOM_CSS_FILENAME),
    }
}

/// Path of `custom.css` (same directory as `config.json`).
pub fn custom_css_path() -> PathBuf {
    custom_css_path_for(&Config::path())
}

/// Read the CSS file. Missing file, read errors and invalid UTF-8 all yield an empty string.
pub fn read_custom_css(path: &Path) -> String {
    match fs::read(path) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(css) => css,
            Err(e) => {
                tracing::warn!(?path, %e, "custom.css is not valid UTF-8; ignoring it");
                String::new()
            }
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            tracing::warn!(?path, %e, "Failed to read custom.css; ignoring it");
            String::new()
        }
    }
}

/// Create `path` from the template. Never overwrites an existing file.
/// Returns `true` if the file was created.
pub fn create_from_template(path: &Path) -> io::Result<bool> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(mut file) => {
            file.write_all(TEMPLATE.as_bytes())?;
            Ok(true)
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}

/// Create the file from the template when missing, then open it with the OS default
/// application (falling back to Notepad on Windows).
pub fn edit_custom_css() {
    let path = custom_css_path();
    if let Err(e) = create_from_template(&path) {
        tracing::error!(?path, %e, "Failed to create custom.css");
        return;
    }
    if let Err(e) = open::that(&path) {
        tracing::warn!(?path, %e, "Failed to open custom.css with the default application");
        #[cfg(target_os = "windows")]
        if let Err(e) = std::process::Command::new("notepad.exe").arg(&path).spawn() {
            tracing::error!(?path, %e, "Failed to open custom.css with notepad");
        }
    }
}

/// Whether any of the event paths refers to `custom.css`.
fn event_touches_custom_css<'a>(paths: impl IntoIterator<Item = &'a PathBuf>) -> bool {
    paths.into_iter().any(|p| {
        p.file_name().is_some_and(|n| {
            n.to_string_lossy()
                .eq_ignore_ascii_case(CUSTOM_CSS_FILENAME)
        })
    })
}

/// Start the process-wide watcher (idempotent). It is not tied to any window.
pub fn ensure_watcher_started() {
    static START: Once = Once::new();
    START.call_once(|| {
        std::thread::spawn(watch_thread);
    });
}

fn watch_thread() {
    let path = custom_css_path();
    let dir = match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir.to_path_buf(),
        _ => PathBuf::from("."),
    };
    // The directory must exist to be watched (custom.css itself may not).
    if let Err(e) = fs::create_dir_all(&dir) {
        tracing::warn!(?dir, %e, "Failed to create the config directory for watching");
    }

    let file_path = path.clone();
    let mut debouncer = match new_debouncer(DEBOUNCE, None, move |result: DebounceEventResult| {
        match result {
            Ok(events) => {
                let relevant = events.iter().any(|event| {
                    !matches!(event.kind, EventKind::Access(_))
                        && event_touches_custom_css(&event.paths)
                });
                if relevant {
                    let css = read_custom_css(&file_path);
                    tracing::debug!(len = css.len(), "custom.css changed");
                    // No receivers is fine (e.g. no window subscribed yet).
                    let _ = CUSTOM_CSS_CHANGED.send(css);
                }
            }
            Err(errors) => {
                for error in errors {
                    tracing::warn!(?error, "custom.css watcher error");
                }
            }
        }
    }) {
        Ok(d) => d,
        Err(e) => {
            tracing::error!(%e, "Failed to create the custom.css watcher");
            return;
        }
    };

    if let Err(e) = debouncer.watch(&dir, RecursiveMode::NonRecursive) {
        tracing::error!(?dir, %e, "Failed to watch the config directory for custom.css");
        return;
    }
    tracing::info!(?dir, "Started watching custom.css");

    // Keep the debouncer (and thus the watch) alive for the whole process lifetime.
    loop {
        std::thread::park();
    }
}

/// Build the JS that installs `css` into the page.
///
/// A single `<style id="arto-custom-css">` is kept as the last child of `<head>` so it wins
/// over every bundled stylesheet at equal specificity, including styles the renderer
/// appends later. A MutationObserver (installed once per page) moves it back to the end.
pub fn build_apply_script(css: &str) -> String {
    let css_json = serde_json::to_string(css).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"(() => {{
    const css = {css_json};
    const head = document.head;
    if (!head) return;
    let style = document.getElementById("arto-custom-css");
    if (!style) {{
        style = document.createElement("style");
        style.id = "arto-custom-css";
    }}
    style.textContent = css;
    if (head.lastElementChild !== style) head.appendChild(style);
    if (!window.__artoCustomCssObserver) {{
        window.__artoCustomCssObserver = new MutationObserver(() => {{
            const el = document.getElementById("arto-custom-css");
            if (el && document.head.lastElementChild !== el) document.head.appendChild(el);
        }});
        window.__artoCustomCssObserver.observe(head, {{ childList: true }});
    }}
}})();"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use indoc::indoc;

    #[test]
    fn path_is_next_to_config_json() {
        let p = custom_css_path_for(Path::new("/home/u/.config/arto/config.json"));
        assert_eq!(p, Path::new("/home/u/.config/arto").join("custom.css"));
    }

    #[test]
    fn path_falls_back_to_relative_file_name() {
        assert_eq!(
            custom_css_path_for(Path::new("config.json")),
            PathBuf::from("custom.css")
        );
    }

    #[test]
    fn template_is_fully_commented_out() {
        let mut rest = TEMPLATE;
        let mut stripped = String::new();
        while let Some(start) = rest.find("/*") {
            stripped.push_str(&rest[..start]);
            let end = rest[start + 2..].find("*/").expect("unterminated comment");
            rest = &rest[start + 2 + end + 2..];
        }
        stripped.push_str(rest);
        assert!(stripped.trim().is_empty(), "uncommented: {stripped:?}");
    }

    #[test]
    fn create_from_template_creates_missing_file_and_dirs() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("custom.css");
        assert!(create_from_template(&path).unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), TEMPLATE);
    }

    #[test]
    fn create_from_template_never_overwrites() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("custom.css");
        fs::write(&path, "body { color: red; }").unwrap();
        assert!(!create_from_template(&path).unwrap());
        assert_eq!(fs::read_to_string(&path).unwrap(), "body { color: red; }");
    }

    #[test]
    fn read_handles_missing_and_invalid_utf8() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("custom.css");
        assert_eq!(read_custom_css(&path), "");
        fs::write(&path, [0xff, 0xfe, 0xfd]).unwrap();
        assert_eq!(read_custom_css(&path), "");
        fs::write(&path, "a { b: c }").unwrap();
        assert_eq!(read_custom_css(&path), "a { b: c }");
    }

    #[test]
    fn event_filter_matches_only_custom_css() {
        let hit = [
            PathBuf::from("/x/arto/config.json"),
            PathBuf::from("/x/arto/custom.css"),
        ];
        assert!(event_touches_custom_css(&hit));
        let miss = [
            PathBuf::from("/x/arto/config.json"),
            PathBuf::from("/x/arto/custom.css.tmp"),
        ];
        assert!(!event_touches_custom_css(&miss));
        assert!(event_touches_custom_css(&[PathBuf::from(
            "C:\\a\\Custom.CSS"
        )]));
    }

    #[test]
    fn script_embeds_css_as_valid_json_string() {
        let css = indoc! {r#"
            a::after { content: "it's `x`"; }
            </style><script>alert(1)</script>
            /* back\slash */
        "#};
        let script = build_apply_script(css);
        let literal = script
            .lines()
            .find_map(|l| l.trim().strip_prefix("const css = "))
            .and_then(|l| l.strip_suffix(';'))
            .expect("css literal line");
        let parsed: String = serde_json::from_str(literal).expect("valid JS/JSON string");
        assert_eq!(parsed, css);
        assert!(script.contains("arto-custom-css"));
        assert!(script.contains("__artoCustomCssObserver"));
    }
}
