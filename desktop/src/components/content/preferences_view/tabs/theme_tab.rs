use super::super::form_controls::{OptionCardItem, OptionCards};
use crate::components::icon::{Icon, IconName};
use crate::config::{Config, NewWindowBehavior, StartupBehavior};
use crate::custom_css::{
    custom_css_path, edit_custom_css, ensure_watcher_started, CUSTOM_CSS_CHANGED,
};
use crate::theme::Theme;
use crate::utils::file_operations;
use dioxus::prelude::*;

#[component]
pub fn ThemeTab(config: Signal<Config>, has_changes: Signal<bool>) -> Element {
    let theme = config.read().theme.clone();

    let css_path = custom_css_path();
    let css_path_text = css_path.display().to_string();
    let mut css_exists = use_signal({
        let css_path = css_path.clone();
        move || css_path.exists()
    });

    // Keep the "exists" indicator in sync with external changes to custom.css.
    use_future({
        let css_path = css_path.clone();
        move || {
            let css_path = css_path.clone();
            async move {
                let mut rx = CUSTOM_CSS_CHANGED.subscribe();
                ensure_watcher_started();
                while rx.recv().await.is_ok() {
                    css_exists.set(css_path.exists());
                }
            }
        }
    });

    rsx! {
        div {
            class: "preferences-pane",

            h3 { class: "preference-section-title", "Default Settings" }

            div {
                class: "preference-item",
                div {
                    class: "preference-item-header",
                    label { "Default Theme" }
                    p { class: "preference-description", "The color theme used by default." }
                }
                OptionCards {
                    name: "theme-default".to_string(),
                    options: vec![
                        OptionCardItem {
                            value: Theme::Auto,
                            icon: Some(IconName::SunMoon),
                            title: "Auto".to_string(),
                            description: None,
                        },
                        OptionCardItem {
                            value: Theme::Light,
                            icon: Some(IconName::Sun),
                            title: "Light".to_string(),
                            description: None,
                        },
                        OptionCardItem {
                            value: Theme::Dark,
                            icon: Some(IconName::Moon),
                            title: "Dark".to_string(),
                            description: None,
                        },
                    ],
                    selected: theme.default_theme,
                    on_change: move |new_theme| {
                        config.write().theme.default_theme = new_theme;
                        has_changes.set(true);
                    },
                }
            }

            h3 { class: "preference-section-title", "Behavior" }

            div {
                class: "preference-item",
                div {
                    class: "preference-item-header",
                    label { "On Startup" }
                    p { class: "preference-description", "Which theme to apply when the application starts." }
                }
                OptionCards {
                    name: "theme-startup".to_string(),
                    options: vec![
                        OptionCardItem {
                            value: StartupBehavior::Default,
                            icon: None,
                            title: "Default".to_string(),
                            description: Some("Use default theme".to_string()),
                        },
                        OptionCardItem {
                            value: StartupBehavior::LastClosed,
                            icon: None,
                            title: "Last Closed".to_string(),
                            description: Some("Resume from last closed window".to_string()),
                        },
                    ],
                    selected: theme.on_startup,
                    on_change: move |new_behavior| {
                        config.write().theme.on_startup = new_behavior;
                        has_changes.set(true);
                    },
                }
            }

            div {
                class: "preference-item",
                div {
                    class: "preference-item-header",
                    label { "On New Window" }
                    p { class: "preference-description", "Which theme to apply in new windows." }
                }
                OptionCards {
                    name: "theme-new-window".to_string(),
                    options: vec![
                        OptionCardItem {
                            value: NewWindowBehavior::Default,
                            icon: None,
                            title: "Default".to_string(),
                            description: Some("Use default theme".to_string()),
                        },
                        OptionCardItem {
                            value: NewWindowBehavior::LastFocused,
                            icon: None,
                            title: "Last Focused".to_string(),
                            description: Some("Same as current window".to_string()),
                        },
                    ],
                    selected: theme.on_new_window,
                    on_change: move |new_behavior| {
                        config.write().theme.on_new_window = new_behavior;
                        has_changes.set(true);
                    },
                }
            }

            h3 { class: "preference-section-title", "Custom CSS" }

            div {
                class: "preference-item",
                div {
                    class: "preference-item-header",
                    label { "custom.css" }
                    p { class: "preference-description",
                        "Override Arto's appearance with your own CSS. Changes apply instantly."
                    }
                    p { class: "preference-description",
                        if css_exists() {
                            "Status: file exists"
                        } else {
                            "Status: file not created yet (it is created from a commented-out template when you click Edit)"
                        }
                    }
                }
                div {
                    class: "about-config-dir-row",
                    input {
                        class: "about-config-dir-input",
                        r#type: "text",
                        value: "{css_path_text}",
                        readonly: true,
                    }
                    button {
                        class: "about-config-dir-button",
                        onclick: {
                            let css_path = css_path.clone();
                            move |_| {
                                edit_custom_css();
                                css_exists.set(css_path.exists());
                            }
                        },
                        span { class: "about-link-icon", Icon { name: IconName::File, size: 18 } }
                        span { class: "about-link-text", "Edit custom.css" }
                    }
                    button {
                        class: "about-config-dir-button",
                        onclick: {
                            let css_path = css_path.clone();
                            move |_| {
                                if let Some(dir) = css_path.parent() {
                                    file_operations::open_directory_in_finder(dir);
                                }
                            }
                        },
                        span { class: "about-link-icon", Icon { name: IconName::FolderOpen, size: 18 } }
                        span { class: "about-link-text", "Open folder" }
                    }
                }
            }
        }
    }
}
