use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fireshot::app::contract::{AppCommand, AppEvent, AppState};
use fireshot::app::runtime::AppRuntime;
use fireshot::domain::annotation::{
    AnnotationDocument, AnnotationError, AnnotationOp, AnnotationTool,
};
use fireshot::domain::geometry::{Point, Rect};
use fireshot::infra::capture_pipeline::SelectionCapturePipeline;
use fireshot::infra::image_encoder_wic::{PngEncodeError, PngEncoder, RgbaFrame, WicPngEncoder};
use fireshot::platform::windows::{FakeWicBackend, NoopWicBackend, PlatformError};
use fireshot::ui::input_map::{
    dispatch_input, map_input_to_command, scale_point_for_dpi, selection_drag_sequence,
    toolbar_hit_test, SelectionGestureKind, UiInput, MAIN_ENTRIES, TOOLBAR_ACTIONS, TOOLBAR_TOOLS,
};
use fireshot::ui::CommandSink;

#[derive(Default)]
struct CollectingSink {
    commands: Vec<AppCommand>,
}

impl CommandSink for CollectingSink {
    fn send(&mut self, command: AppCommand) {
        self.commands.push(command);
    }
}

#[test]
fn l1_dm_001_annotation_model_and_undo_redo_baseline() {
    let mut document = AnnotationDocument::default();
    let rect = AnnotationOp::Rectangle {
        rect: Rect::from_points(Point { x: 40, y: 20 }, Point { x: 10, y: 90 }),
    };
    let brush = AnnotationOp::Brush {
        points: vec![Point { x: 4, y: 4 }, Point { x: 12, y: 20 }],
    };
    let text = AnnotationOp::Text {
        position: Point { x: 20, y: 10 },
        content: "hello".to_string(),
    };

    document
        .apply(rect.clone())
        .expect("rectangle should be valid");
    document
        .apply(brush.clone())
        .expect("brush should be valid");
    document.apply(text.clone()).expect("text should be valid");

    assert_eq!(document.len(), 3);
    assert!(document.can_undo());
    assert!(!document.can_redo());

    assert_eq!(document.undo(), Some(text));
    assert_eq!(document.undo(), Some(brush));
    assert_eq!(document.len(), 1);
    assert!(document.can_redo());

    assert!(document.redo().is_some());
    assert_eq!(document.len(), 2);
    assert!(document.can_undo());

    document
        .apply(AnnotationOp::Arrow {
            from: Point { x: 0, y: 0 },
            to: Point { x: 100, y: 100 },
        })
        .expect("new operation should clear redo stack");
    assert!(!document.can_redo());

    let empty_brush = AnnotationOp::Brush {
        points: vec![Point { x: 0, y: 0 }],
    };
    assert_eq!(
        document
            .apply(empty_brush)
            .expect_err("brush requires at least two points"),
        AnnotationError::InvalidBrushPoints
    );

    let invalid_mosaic = AnnotationOp::Mosaic {
        rect: Rect::from_points(Point { x: 1, y: 1 }, Point { x: 4, y: 4 }),
        block_size: 0,
    };
    assert_eq!(
        document
            .apply(invalid_mosaic)
            .expect_err("mosaic block size must be positive"),
        AnnotationError::InvalidMosaicBlockSize
    );

    let empty_text = AnnotationOp::Text {
        position: Point { x: 0, y: 0 },
        content: "   ".to_string(),
    };
    assert_eq!(
        document
            .apply(empty_text)
            .expect_err("empty text should fail"),
        AnnotationError::EmptyText
    );

    let empty_rect = AnnotationOp::Rectangle {
        rect: Rect::from_points(Point { x: 8, y: 8 }, Point { x: 8, y: 8 }),
    };
    assert_eq!(
        document
            .apply(empty_rect)
            .expect_err("empty rectangle should fail"),
        AnnotationError::EmptyShapeBounds {
            tool: AnnotationTool::Rectangle,
        }
    );
}

#[test]
fn l2_ui_002_selection_overlay_and_toolbar_event_flow() {
    let sequence = selection_drag_sequence(Point { x: 240, y: 180 }, Point { x: 120, y: 40 });
    assert_eq!(sequence[0].kind, SelectionGestureKind::Start);
    assert_eq!(sequence[1].kind, SelectionGestureKind::Update);
    assert_eq!(sequence[2].kind, SelectionGestureKind::Finish);
    assert_eq!(sequence[2].rect.left, 120);
    assert_eq!(sequence[2].rect.top, 40);
    assert_eq!(sequence[2].rect.right, 240);
    assert_eq!(sequence[2].rect.bottom, 180);

    let mut sink = CollectingSink::default();
    dispatch_input(&mut sink, UiInput::MainSelection);
    dispatch_input(&mut sink, UiInput::ToolbarUndo);
    dispatch_input(&mut sink, UiInput::ToolbarCancel);
    dispatch_input(&mut sink, UiInput::ToolbarDone);

    assert_eq!(
        sink.commands,
        vec![
            AppCommand::StartSelection,
            AppCommand::Undo,
            AppCommand::Cancel,
            AppCommand::Done,
        ]
    );
    assert_eq!(
        map_input_to_command(UiInput::ToolbarDownload),
        AppCommand::Done
    );
}

#[test]
fn l2_ui_003_dpi_hit_test_consistent_between_100_and_150() {
    let point_100 = Point { x: 10, y: 10 };
    let point_150 = scale_point_for_dpi(point_100, 150);
    assert_eq!(toolbar_hit_test(point_100, 100), Some("Rectangle"));
    assert_eq!(toolbar_hit_test(point_150, 150), Some("Rectangle"));

    let action_100 = Point { x: 230, y: 10 };
    let action_150 = scale_point_for_dpi(action_100, 150);
    assert_eq!(toolbar_hit_test(action_100, 100), Some("Download"));
    assert_eq!(toolbar_hit_test(action_150, 150), Some("Download"));
}

#[test]
fn l2_ui_005_main_entries_match_v1_baseline() {
    assert_eq!(MAIN_ENTRIES, ["Selection", "Record", "Record GIF"]);
}

#[test]
fn l2_ui_006_toolbar_controls_match_v1_baseline() {
    assert_eq!(
        TOOLBAR_TOOLS,
        ["Rectangle", "Circle", "Brush", "Arrow", "Mosaic", "Text"]
    );
    assert_eq!(TOOLBAR_ACTIONS, ["Download", "Undo", "Cancel", "Done"]);
}

#[test]
fn l2_ui_007_control_labels_match_baseline_text() {
    for label in MAIN_ENTRIES
        .iter()
        .chain(TOOLBAR_TOOLS.iter())
        .chain(TOOLBAR_ACTIONS.iter())
    {
        assert_eq!(label.trim(), *label);
        assert!(!label.is_empty());
    }
}

#[test]
fn l1_ap_001_selection_to_annotating_state_transition_stable() {
    let mut runtime = AppRuntime::new();

    let selection_events = runtime
        .dispatch(AppCommand::StartSelection)
        .expect("selection should start");
    assert!(selection_events
        .iter()
        .any(|event| matches!(event, AppEvent::StateChanged(AppState::Selecting))));

    let annotating_events = runtime
        .dispatch(AppCommand::Done)
        .expect("selecting -> annotating should pass");
    assert!(annotating_events
        .iter()
        .any(|event| matches!(event, AppEvent::StateChanged(AppState::Annotating))));

    runtime
        .dispatch(AppCommand::ApplyAnnotation(AnnotationOp::Rectangle {
            rect: Rect::from_points(Point { x: 1, y: 1 }, Point { x: 10, y: 20 }),
        }))
        .expect("apply annotation should keep annotating state");
    assert_eq!(runtime.state(), AppState::Annotating);
    assert_eq!(runtime.annotation_count(), 1);

    runtime
        .dispatch(AppCommand::Undo)
        .expect("undo should pass");
    assert_eq!(runtime.annotation_count(), 0);
    runtime
        .dispatch(AppCommand::Redo)
        .expect("redo should pass");
    assert_eq!(runtime.annotation_count(), 1);
}

#[test]
fn l2_if_001_png_encoding_writes_readable_png_with_expected_dimensions() {
    let output = temp_output_path("l2-if-001");
    let frame = RgbaFrame::solid_color(128, 72, [255, 0, 0, 255]);
    let mut encoder = WicPngEncoder::new(NoopWicBackend::default());
    encoder
        .save_png(&frame, output.as_path())
        .expect("png should be encoded");

    let bytes = std::fs::read(output.as_path()).expect("png bytes should exist");
    assert!(bytes.starts_with(&[137, 80, 78, 71, 13, 10, 26, 10]));
    let (width, height) = read_png_dimensions(&bytes);
    assert_eq!(width, 128);
    assert_eq!(height, 72);

    cleanup_file(output.as_path());
}

#[test]
fn l2_pf_005_wic_initialize_failure_surfaces_platform_error() {
    let output = temp_output_path("l2-pf-005");
    let frame = RgbaFrame::solid_color(32, 32, [0, 0, 0, 255]);
    let mut wic = FakeWicBackend::default();
    wic.inject_initialize_failure(PlatformError {
        api: "WICInitialize",
        code: -2147467259,
        message: "wic init failed",
    });
    let mut encoder = WicPngEncoder::new(wic);

    let error = encoder
        .save_png(&frame, output.as_path())
        .expect_err("wic initialization failure should bubble up");
    assert_eq!(
        error,
        PngEncodeError::Platform {
            api: "WICInitialize",
            code: -2147467259,
            message: "wic init failed",
        }
    );
    assert_eq!(encoder.into_inner().initialize_calls(), 1);
    assert!(!output.exists());
}

#[test]
fn l3_e2e_001_selection_annotation_png_end_to_end() {
    let (output, should_cleanup) = e2e_png_output_path("l3-e2e-001");
    let pipeline =
        SelectionCapturePipeline::new(WicPngEncoder::new(NoopWicBackend::default()), 320, 180);
    let mut runtime = AppRuntime::with_screenshot_saver(Box::new(pipeline));

    runtime
        .dispatch(AppCommand::StartSelection)
        .expect("selection should start");
    runtime
        .dispatch(AppCommand::Done)
        .expect("selection done should enter annotating");
    runtime
        .dispatch(AppCommand::ApplyAnnotation(AnnotationOp::Rectangle {
            rect: Rect::from_points(Point { x: 10, y: 10 }, Point { x: 220, y: 120 }),
        }))
        .expect("rectangle annotation should succeed");
    runtime
        .dispatch(AppCommand::ApplyAnnotation(AnnotationOp::Text {
            position: Point { x: 40, y: 30 },
            content: "stage2".to_string(),
        }))
        .expect("text annotation should succeed");

    let save_events = runtime
        .dispatch(AppCommand::SaveTo(output.clone()))
        .expect("save should succeed");
    assert!(save_events
        .iter()
        .any(|event| matches!(event, AppEvent::StateChanged(AppState::Saving))));
    assert!(save_events
        .iter()
        .any(|event| matches!(event, AppEvent::StateChanged(AppState::Idle))));
    assert!(save_events
        .iter()
        .any(|event| matches!(event, AppEvent::Saved(path) if path == &output)));
    assert_eq!(runtime.state(), AppState::Idle);
    assert!(output.exists());

    let png_bytes = std::fs::read(output.as_path()).expect("png output should exist");
    let (width, height) = read_png_dimensions(&png_bytes);
    assert_eq!(width, 320);
    assert_eq!(height, 180);

    if should_cleanup {
        cleanup_file(output.as_path());
    }
}

fn temp_output_path(case_id: &str) -> PathBuf {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after epoch")
        .as_nanos();
    std::env::temp_dir()
        .join("fireshot-stage2-tests")
        .join(format!("{case_id}-{timestamp}.png"))
}

fn e2e_png_output_path(case_id: &str) -> (PathBuf, bool) {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after epoch")
        .as_nanos();

    if let Ok(artifacts_dir) = std::env::var("FIRESHOT_ARTIFACTS_DIR") {
        let path = PathBuf::from(artifacts_dir)
            .join("png")
            .join(format!("{case_id}-{timestamp}.png"));
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        return (path, false);
    }

    (temp_output_path(case_id), true)
}

fn read_png_dimensions(bytes: &[u8]) -> (u32, u32) {
    assert!(bytes.len() >= 24, "png should include IHDR bytes");
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    (width, height)
}

fn cleanup_file(path: &Path) {
    let _ = std::fs::remove_file(path);
}
