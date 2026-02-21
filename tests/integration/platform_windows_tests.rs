use std::path::PathBuf;

use fireshot::platform::windows::{
    CaptureBackend, CaptureRegion, FakeWindowsPlatform, FileFinalizer, HotkeyBackend,
    WindowsPlatform,
};

#[test]
fn l2_pf_001_platform_adapter_smoke_with_fake_backends() {
    let mut platform = FakeWindowsPlatform::default();

    assert!(platform.capture_backend().is_available());
    platform
        .capture_backend()
        .start(CaptureRegion {
            x: 16,
            y: 16,
            width: 1920,
            height: 1080,
        })
        .expect("fake capture start should succeed");
    platform
        .capture_backend()
        .stop()
        .expect("fake capture stop should succeed");

    platform
        .hotkey_backend()
        .register("selection", "Ctrl+Shift+A")
        .expect("first hotkey registration should pass");
    platform
        .hotkey_backend()
        .unregister_all()
        .expect("hotkeys should be unregistered");

    let output = PathBuf::from("captures/stage1-smoke.mp4");
    platform
        .finalizer()
        .finalize(output.as_path())
        .expect("fake finalizer should record outputs");
}

#[test]
fn l2_pf_004_hotkey_conflict_returns_diagnostic_error() {
    let mut platform = FakeWindowsPlatform::default();
    platform
        .hotkey_backend()
        .register("selection", "Ctrl+Shift+A")
        .expect("initial registration should succeed");

    let conflict = platform
        .hotkey_backend()
        .register("record", "Ctrl+Shift+A")
        .expect_err("second action on same chord must fail");

    assert_eq!(conflict.api, "RegisterHotKey");
    assert_eq!(conflict.code, 409);
    assert_eq!(conflict.message, "hotkey conflict");
}
