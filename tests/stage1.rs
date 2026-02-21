use std::path::PathBuf;

use fireshot::app::contract::{AppCommand, AppEvent, AppState};
use fireshot::app::runtime::AppRuntime;
use fireshot::platform::windows::{
    CaptureBackend, CaptureRegion, FakeWindowsPlatform, FileFinalizer, HotkeyBackend,
    WindowsPlatform,
};
use fireshot::ui::input_map::map_hotkey_to_command;

#[path = "integration/platform_windows_tests.rs"]
mod platform_windows_tests;
#[path = "integration/runtime_tests.rs"]
mod runtime_tests;
#[path = "integration/ui_input_tests.rs"]
mod ui_input_tests;

#[test]
fn l1_ts_002_stage1_test_harness_bootstraps_l1_l2_baseline() {
    let mut runtime = AppRuntime::new();
    let selection_events = runtime
        .dispatch(AppCommand::StartSelection)
        .expect("start selection should work");
    assert_eq!(runtime.state(), AppState::Selecting);
    assert!(selection_events
        .iter()
        .any(|event| matches!(event, AppEvent::StateChanged(AppState::Selecting))));

    let annotate_events = runtime
        .dispatch(AppCommand::Done)
        .expect("selecting -> done should enter annotating");
    assert!(annotate_events
        .iter()
        .any(|event| matches!(event, AppEvent::StateChanged(AppState::Annotating))));

    assert_eq!(
        map_hotkey_to_command("Ctrl+Shift+A"),
        Some(AppCommand::StartSelection)
    );

    let mut platform = FakeWindowsPlatform::default();
    assert!(platform.capture_backend().is_available());
    platform
        .capture_backend()
        .start(CaptureRegion {
            x: 0,
            y: 0,
            width: 100,
            height: 50,
        })
        .expect("fake capture should start");
    platform
        .capture_backend()
        .stop()
        .expect("fake capture should stop");
    platform
        .hotkey_backend()
        .register("selection", "Ctrl+Shift+A")
        .expect("fake hotkey register should succeed");
    platform
        .hotkey_backend()
        .unregister_all()
        .expect("fake hotkeys should be clearable");
    platform
        .finalizer()
        .finalize(PathBuf::from("captures/stage1-baseline.png").as_path())
        .expect("fake finalizer should record path");
}
