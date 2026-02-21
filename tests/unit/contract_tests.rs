use std::path::PathBuf;

use fireshot::app::contract::{
    AppCommand, AppError, AppErrorCategory, AppEvent, AppState, AppWarning, ALL_APP_STATES,
    ALL_COMMAND_KINDS, ALL_ERROR_CATEGORIES, CONTRACT_VERSION,
};
use fireshot::app::state_machine::AppStateMachine;
use fireshot::domain::annotation::AnnotationOp;
use fireshot::domain::geometry::{Point, Rect};
use fireshot::platform::windows::{
    CaptureBackend, CaptureRegion, FileFinalizer, HotkeyBackend, NoopWindowsPlatform,
    WindowsPlatform,
};

#[test]
fn l1_ct_001_contract_surface_is_frozen() {
    assert_eq!(CONTRACT_VERSION, "contract_v1");
    assert_eq!(ALL_APP_STATES.len(), 7);
    assert_eq!(ALL_COMMAND_KINDS.len(), 10);

    let annotation = AnnotationOp::Rectangle {
        rect: Rect::from_points(Point { x: 4, y: 8 }, Point { x: 12, y: 16 }),
    };
    let save_path = PathBuf::from("captures/example.png");

    let command = AppCommand::ApplyAnnotation(annotation);
    assert_eq!(
        command.kind(),
        fireshot::app::contract::AppCommandKind::ApplyAnnotation
    );

    let event = AppEvent::Saved(save_path);
    match event {
        AppEvent::Saved(path) => assert!(path.ends_with("example.png")),
        _ => panic!("event variant changed unexpectedly"),
    }
}

#[test]
fn l1_ct_002_error_model_consistency() {
    let categories = [
        AppError::Platform {
            api: "DXGI",
            code: -1,
        }
        .category(),
        AppError::Io {
            kind: std::io::ErrorKind::NotFound,
        }
        .category(),
        AppError::InvalidState {
            from: AppState::Idle,
            command: fireshot::app::contract::AppCommandKind::Done,
        }
        .category(),
        AppError::Encode {
            message: "writer closed".to_string(),
        }
        .category(),
        AppError::Config {
            key: "record_fps",
            message: "invalid value".to_string(),
        }
        .category(),
    ];

    assert_eq!(
        categories,
        [
            AppErrorCategory::Platform,
            AppErrorCategory::Io,
            AppErrorCategory::InvalidState,
            AppErrorCategory::Encode,
            AppErrorCategory::Config,
        ]
    );
    assert_eq!(
        ALL_ERROR_CATEGORIES,
        [
            AppErrorCategory::Platform,
            AppErrorCategory::Io,
            AppErrorCategory::InvalidState,
            AppErrorCategory::Encode,
            AppErrorCategory::Config,
        ]
    );

    let mut state_machine = AppStateMachine::default();
    let warning = state_machine
        .apply(&AppCommand::Done)
        .expect_err("Idle->Done should stay illegal in contract_v1");
    assert_eq!(
        warning,
        AppWarning::InvalidState {
            from: AppState::Idle,
            command: fireshot::app::contract::AppCommandKind::Done,
        }
    );
}

#[test]
fn l1_pf_000_platform_min_interface_compiles() {
    let mut platform = NoopWindowsPlatform::default();
    assert!(platform.capture_backend().is_available());
    platform
        .capture_backend()
        .start(CaptureRegion {
            x: 0,
            y: 0,
            width: 320,
            height: 180,
        })
        .expect("noop capture should start");
    platform
        .capture_backend()
        .stop()
        .expect("noop capture should stop");
    platform
        .hotkey_backend()
        .register("selection", "Ctrl+Shift+A")
        .expect("noop hotkey register should pass");
    platform
        .hotkey_backend()
        .unregister_all()
        .expect("noop hotkey unregister should pass");
    platform
        .finalizer()
        .finalize(PathBuf::from("captures/tmp.mp4").as_path())
        .expect("noop finalizer should pass");
}
