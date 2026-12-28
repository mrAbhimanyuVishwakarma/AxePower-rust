use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const SKIN_CURRENT_SCHEMA_VERSION: u32 = 1;

fn default_schema_version() -> u32 {
    SKIN_CURRENT_SCHEMA_VERSION
}
fn default_base() -> String {
    "dark".to_string()
}

/// One skin, as written in `skins/<id>/skin.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkinDefinition {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default = "default_base")]
    pub base: String,
    #[serde(default)]
    pub colors: SkinColors,
    #[serde(default)]
    pub glass: SkinGlass,
    #[serde(default)]
    pub overrides: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkinColors {
    pub window: Option<String>,
    pub sidebar: Option<String>,
    pub card: Option<String>,
    pub card_elevated: Option<String>,
    pub hover: Option<String>,
    pub border: Option<String>,
    pub divider: Option<String>,
    pub text_primary: Option<String>,
    pub text_secondary: Option<String>,
    pub text_muted: Option<String>,
    pub text_disabled: Option<String>,
    pub accent: Option<String>,
    pub success: Option<String>,
    pub warning: Option<String>,
    pub error: Option<String>,
    pub eco: Option<String>,
    pub smart: Option<String>,
    pub beast: Option<String>,
    pub button_primary: Option<String>,
    pub button_primary_text: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkinGlass {
    pub backdrop: Option<String>,
    pub sheen: Option<i32>,
    pub rim: Option<bool>,
    pub shadow: Option<bool>,
}
