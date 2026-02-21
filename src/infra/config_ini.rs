pub const DEFAULT_SAVE_DIR: &str = "captures";
pub const DEFAULT_RECORD_FPS: u32 = 30;
pub const DEFAULT_GIF_FPS: u32 = 12;
pub const DEFAULT_HOTKEY_SELECTION: &str = "Ctrl+Shift+A";
pub const DEFAULT_HOTKEY_RECORD: &str = "Ctrl+Shift+R";
pub const DEFAULT_HOTKEY_GIF: &str = "Ctrl+Shift+G";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub save_dir: String,
    pub record_fps: u32,
    pub gif_fps: u32,
    pub hotkey_selection: String,
    pub hotkey_record: String,
    pub hotkey_gif: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            save_dir: DEFAULT_SAVE_DIR.to_string(),
            record_fps: DEFAULT_RECORD_FPS,
            gif_fps: DEFAULT_GIF_FPS,
            hotkey_selection: DEFAULT_HOTKEY_SELECTION.to_string(),
            hotkey_record: DEFAULT_HOTKEY_RECORD.to_string(),
            hotkey_gif: DEFAULT_HOTKEY_GIF.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigParseWarning {
    pub key: String,
    pub raw_value: String,
    pub fallback: String,
}

pub fn parse_config_ini(content: &str) -> (AppConfig, Vec<ConfigParseWarning>) {
    let mut config = AppConfig::default();
    let mut warnings = Vec::new();

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let Some((raw_key, raw_value)) = line.split_once('=') else {
            warnings.push(ConfigParseWarning {
                key: "<line>".to_string(),
                raw_value: line.to_string(),
                fallback: "ignored".to_string(),
            });
            continue;
        };

        let key = raw_key.trim();
        let value = raw_value.trim();

        match key {
            "save_dir" => {
                if value.is_empty() {
                    warnings.push(ConfigParseWarning {
                        key: key.to_string(),
                        raw_value: value.to_string(),
                        fallback: DEFAULT_SAVE_DIR.to_string(),
                    });
                } else {
                    config.save_dir = value.to_string();
                }
            }
            "record_fps" => {
                config.record_fps = parse_u32_with_fallback(
                    key,
                    value,
                    DEFAULT_RECORD_FPS,
                    &mut warnings,
                );
            }
            "gif_fps" => {
                config.gif_fps =
                    parse_u32_with_fallback(key, value, DEFAULT_GIF_FPS, &mut warnings);
            }
            "hotkey_selection" => {
                if value.is_empty() {
                    warnings.push(ConfigParseWarning {
                        key: key.to_string(),
                        raw_value: value.to_string(),
                        fallback: DEFAULT_HOTKEY_SELECTION.to_string(),
                    });
                } else {
                    config.hotkey_selection = value.to_string();
                }
            }
            "hotkey_record" => {
                if value.is_empty() {
                    warnings.push(ConfigParseWarning {
                        key: key.to_string(),
                        raw_value: value.to_string(),
                        fallback: DEFAULT_HOTKEY_RECORD.to_string(),
                    });
                } else {
                    config.hotkey_record = value.to_string();
                }
            }
            "hotkey_gif" => {
                if value.is_empty() {
                    warnings.push(ConfigParseWarning {
                        key: key.to_string(),
                        raw_value: value.to_string(),
                        fallback: DEFAULT_HOTKEY_GIF.to_string(),
                    });
                } else {
                    config.hotkey_gif = value.to_string();
                }
            }
            _ => {}
        }
    }

    (config, warnings)
}

fn parse_u32_with_fallback(
    key: &str,
    value: &str,
    default_value: u32,
    warnings: &mut Vec<ConfigParseWarning>,
) -> u32 {
    match value.parse::<u32>() {
        Ok(parsed) if parsed > 0 => parsed,
        _ => {
            warnings.push(ConfigParseWarning {
                key: key.to_string(),
                raw_value: value.to_string(),
                fallback: default_value.to_string(),
            });
            default_value
        }
    }
}
