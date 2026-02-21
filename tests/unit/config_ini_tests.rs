use fireshot::infra::config_ini::{
    parse_config_ini, AppConfig, DEFAULT_GIF_FPS, DEFAULT_HOTKEY_GIF, DEFAULT_RECORD_FPS,
    DEFAULT_SAVE_DIR,
};

#[test]
fn l1_cf_001_config_ini_parses_and_falls_back() {
    let ini = r#"
        # valid keys
        save_dir=custom_captures
        record_fps=60
        gif_fps=abc
        hotkey_gif=

        # malformed line
        malformed_without_equal
    "#;

    let (config, warnings) = parse_config_ini(ini);

    assert_eq!(
        config,
        AppConfig {
            save_dir: "custom_captures".to_string(),
            record_fps: 60,
            gif_fps: DEFAULT_GIF_FPS,
            hotkey_selection: "Ctrl+Shift+A".to_string(),
            hotkey_record: "Ctrl+Shift+R".to_string(),
            hotkey_gif: DEFAULT_HOTKEY_GIF.to_string(),
        }
    );

    assert_eq!(warnings.len(), 3);
    assert!(warnings.iter().any(|w| w.key == "gif_fps"));
    assert!(warnings.iter().any(|w| w.key == "hotkey_gif"));
    assert!(warnings.iter().any(|w| w.key == "<line>"));
}

#[test]
fn l1_cf_001_config_defaults_when_empty() {
    let (config, warnings) = parse_config_ini("");
    assert!(warnings.is_empty());
    assert_eq!(config.save_dir, DEFAULT_SAVE_DIR);
    assert_eq!(config.record_fps, DEFAULT_RECORD_FPS);
}
