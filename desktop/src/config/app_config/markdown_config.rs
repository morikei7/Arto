use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

fn default_plantuml_server() -> String {
    "http://localhost:8080".to_string()
}

/// Configuration for Markdown rendering behavior
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkdownConfig {
    /// Whether to automatically convert bare URLs to clickable links (default: true)
    #[serde(default = "default_true")]
    pub auto_link_urls: bool,

    /// Base URL of the PlantUML server used to render ```plantuml``` blocks.
    /// PlantUML is a Java tool with no in-browser renderer, so diagrams are
    /// fetched as SVG from a PlantUML server (e.g. a local
    /// `docker run -d -p 8080:8080 plantuml/plantuml-server`).
    #[serde(default = "default_plantuml_server")]
    pub plantuml_server: String,
}

impl Default for MarkdownConfig {
    fn default() -> Self {
        Self {
            auto_link_urls: true,
            plantuml_server: default_plantuml_server(),
        }
    }
}
