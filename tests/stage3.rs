use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fireshot::app::contract::{AppCommand, AppEvent, AppState, AppWarning};
use fireshot::app::runtime::{
    AppRuntime, NoopScreenshotSaver, RecordingArtifactMeta, VideoRecordResult, VideoRecorder,
};
use fireshot::infra::video_encoder_mf::{
    read_mock_mp4_metadata, MfVideoEncoder, VideoEncodeError, VideoEncoder,
};
use fireshot::infra::video_recording_pipeline::{RecordingPipelineConfig, VideoRecordingPipeline};
use fireshot::platform::windows::{
    CaptureBackend, CaptureRegion, CapturedFrame, DxgiCaptureBackend, DxgiWithGdiFallback,
    GdiCaptureBackend, NoopFileFinalizer, NoopMfBackend, PlatformError,
};
use fireshot::ui::input_map::{MAIN_ENTRIES, TOOLBAR_ACTIONS, TOOLBAR_TOOLS};

#[derive(Default)]
struct StubVideoRecorder {
    start_calls: u32,
    stop_calls: u32,
    cancel_calls: u32,
}

impl VideoRecorder for StubVideoRecorder {
    fn start_recording(&mut self) -> Result<(), fireshot::app::contract::AppError> {
        self.start_calls += 1;
        Ok(())
    }

    fn stop_recording(
        &mut self,
        path: &Path,
    ) -> Result<VideoRecordResult, fireshot::app::contract::AppError> {
        self.stop_calls += 1;
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(path, b"stub-record")
            .map_err(|error| fireshot::app::contract::AppError::Io { kind: error.kind() })?;
        Ok(VideoRecordResult {
            path: path.to_path_buf(),
            dropped: 0,
            metadata: RecordingArtifactMeta {
                width: 640,
                height: 360,
                fps: 30,
                frame_count: 15,
                duration_ms: 500,
            },
        })
    }

    fn cancel_recording(&mut self) -> Result<(), fireshot::app::contract::AppError> {
        self.cancel_calls += 1;
        Ok(())
    }
}

#[test]
fn l1_ap_002_recording_session_state_machine() {
    let (output_dir, should_cleanup) = runtime_output_dir("l1-ap-002");
    let mut runtime = AppRuntime::with_ports(
        Box::new(NoopScreenshotSaver),
        Box::new(StubVideoRecorder::default()),
        output_dir.clone(),
    );

    let start_events = runtime
        .dispatch(AppCommand::StartRecord)
        .expect("start record should succeed");
    assert!(start_events
        .iter()
        .any(|event| matches!(event, AppEvent::StateChanged(AppState::RecordingVideo))));

    let stop_events = runtime
        .dispatch(AppCommand::StopSession)
        .expect("stop record should succeed");
    assert!(stop_events
        .iter()
        .any(|event| matches!(event, AppEvent::StateChanged(AppState::Idle))));
    let saved_path = stop_events
        .iter()
        .find_map(|event| match event {
            AppEvent::Saved(path) => Some(path.clone()),
            _ => None,
        })
        .expect("stop should emit saved path");
    assert!(saved_path.exists());
    assert_eq!(runtime.state(), AppState::Idle);

    let invalid_events = runtime
        .dispatch(AppCommand::StopSession)
        .expect("idle stop should emit warning event");
    assert_eq!(
        invalid_events,
        vec![AppEvent::Warning(AppWarning::InvalidState {
            from: AppState::Idle,
            command: fireshot::app::contract::AppCommandKind::StopSession,
        })]
    );

    if should_cleanup {
        let _ = std::fs::remove_file(saved_path);
    }
}

#[test]
fn l2_pf_002_gdi_capture_stable_frames() {
    let mut gdi = GdiCaptureBackend::default();
    gdi.start(CaptureRegion {
        x: 0,
        y: 0,
        width: 800,
        height: 600,
    })
    .expect("gdi start should succeed");

    for index in 0..30u64 {
        let frame = gdi
            .next_frame()
            .expect("frame acquisition should succeed")
            .expect("frame should exist");
        assert_eq!(frame.frame_index, index);
        assert_eq!(frame.width, 800);
        assert_eq!(frame.height, 600);
    }
    gdi.stop().expect("gdi stop should succeed");
}

#[test]
fn l2_pf_003_dxgi_failure_fallback_to_gdi() {
    let mut dxgi = DxgiCaptureBackend::default();
    dxgi.inject_frame_failure_after(1);
    let gdi = GdiCaptureBackend::default();
    let mut source = DxgiWithGdiFallback::new(dxgi, gdi);

    source
        .start(CaptureRegion {
            x: 10,
            y: 20,
            width: 1024,
            height: 576,
        })
        .expect("start should succeed via dxgi");

    let first = source
        .next_frame()
        .expect("first frame should come from dxgi")
        .expect("first frame should exist");
    assert_eq!(first.width, 1024);
    assert!(!source.fallback_triggered());

    let second = source
        .next_frame()
        .expect("second frame should fallback to gdi")
        .expect("second frame should exist");
    assert_eq!(second.width, 1024);
    assert!(source.fallback_triggered());
    assert!(source.using_gdi());
    source.stop().expect("stop should succeed");
}

#[test]
fn l2_if_002_mp4_encoding_playable() {
    let (output, should_cleanup) = mp4_output_path("l2-if-002");
    let mut encoder = MfVideoEncoder::new(NoopMfBackend::default(), NoopFileFinalizer::default());
    encoder
        .open(output.as_path(), 640, 360, 30)
        .expect("open should succeed");
    for index in 0..10u64 {
        encoder
            .push(&CapturedFrame::solid_color(
                640,
                360,
                index,
                index * 33,
                [200, 100, 10, 255],
            ))
            .expect("push should succeed");
    }
    let metadata = encoder.close().expect("close should succeed");
    assert!(metadata.path.exists());
    assert_eq!(metadata.width, 640);
    assert_eq!(metadata.height, 360);
    assert_eq!(metadata.fps, 30);
    assert_eq!(metadata.frame_count, 10);

    let bytes = std::fs::read(output.as_path()).expect("encoded mp4 should exist");
    assert!(bytes.len() > 16);
    assert_eq!(&bytes[4..8], b"ftyp");

    let parsed = read_mock_mp4_metadata(output.as_path()).expect("metadata should be readable");
    assert_eq!(parsed.width, 640);
    assert_eq!(parsed.height, 360);
    assert_eq!(parsed.fps, 30);
    assert_eq!(parsed.frame_count, 10);

    if should_cleanup {
        let _ = std::fs::remove_file(output);
    }
}

#[test]
fn l2_pf_006_mf_initialize_failure_path() {
    let (output, should_cleanup) = mp4_output_path("l2-pf-006");
    let mut backend = fireshot::platform::windows::FakeMfBackend::default();
    backend.inject_initialize_failure(PlatformError {
        api: "MFStartup",
        code: -2147024891,
        message: "mf init failed",
    });
    let mut encoder = MfVideoEncoder::new(backend, NoopFileFinalizer::default());
    let error = encoder
        .open(output.as_path(), 640, 360, 30)
        .expect_err("open should fail when mf init fails");

    assert_eq!(
        error,
        VideoEncodeError::Platform {
            api: "MFStartup",
            code: -2147024891,
            message: "mf init failed",
        }
    );
    assert!(!output.exists());

    if should_cleanup {
        let _ = std::fs::remove_file(output);
    }
}

#[test]
fn l3_e2e_002_record_end_to_end() {
    let (output_dir, should_cleanup) = runtime_output_dir("l3-e2e-002");
    let source =
        DxgiWithGdiFallback::new(DxgiCaptureBackend::default(), GdiCaptureBackend::default());
    let encoder = MfVideoEncoder::new(NoopMfBackend::default(), NoopFileFinalizer::default());
    let pipeline = VideoRecordingPipeline::new(
        source,
        encoder,
        RecordingPipelineConfig {
            region: CaptureRegion {
                x: 0,
                y: 0,
                width: 1280,
                height: 720,
            },
            width: 1280,
            height: 720,
            fps: 10,
            queue_capacity: 120,
            forced_duration_ms: Some(5_000),
        },
    );
    let mut runtime = AppRuntime::with_ports(
        Box::new(NoopScreenshotSaver),
        Box::new(pipeline),
        output_dir.clone(),
    );

    runtime
        .dispatch(AppCommand::StartRecord)
        .expect("record should start");
    let stop_events = runtime
        .dispatch(AppCommand::StopSession)
        .expect("record should stop");

    let saved_path = stop_events
        .iter()
        .find_map(|event| match event {
            AppEvent::Saved(path) => Some(path.clone()),
            _ => None,
        })
        .expect("stop should emit saved path");
    assert!(saved_path.exists());

    let parsed = read_mock_mp4_metadata(saved_path.as_path()).expect("mp4 metadata should exist");
    assert_eq!(parsed.width, 1280);
    assert_eq!(parsed.height, 720);
    assert_eq!(parsed.fps, 10);
    assert!(parsed.duration_ms >= 4_900);
    assert!(parsed.duration_ms <= 5_100);

    if should_cleanup {
        let _ = std::fs::remove_file(saved_path);
    }
}

#[test]
fn l3_e2e_004_multi_display_recording_validation() {
    let (output_dir, should_cleanup) = runtime_output_dir("l3-e2e-004");
    let source =
        DxgiWithGdiFallback::new(DxgiCaptureBackend::default(), GdiCaptureBackend::default());
    let encoder = MfVideoEncoder::new(NoopMfBackend::default(), NoopFileFinalizer::default());
    let pipeline = VideoRecordingPipeline::new(
        source,
        encoder,
        RecordingPipelineConfig {
            region: CaptureRegion {
                x: -1920,
                y: 0,
                width: 3840,
                height: 1080,
            },
            width: 3840,
            height: 1080,
            fps: 12,
            queue_capacity: 160,
            forced_duration_ms: Some(3_000),
        },
    );
    let mut runtime = AppRuntime::with_ports(
        Box::new(NoopScreenshotSaver),
        Box::new(pipeline),
        output_dir.clone(),
    );

    runtime
        .dispatch(AppCommand::StartRecord)
        .expect("multi-display record should start");
    let stop_events = runtime
        .dispatch(AppCommand::StopSession)
        .expect("multi-display record should stop");
    let saved_path = stop_events
        .iter()
        .find_map(|event| match event {
            AppEvent::Saved(path) => Some(path.clone()),
            _ => None,
        })
        .expect("stop should emit saved path");

    let parsed = read_mock_mp4_metadata(saved_path.as_path()).expect("metadata should exist");
    assert_eq!(parsed.width, 3840);
    assert_eq!(parsed.height, 1080);
    assert_eq!(parsed.fps, 12);
    assert!(parsed.frame_count >= 30);

    if should_cleanup {
        let _ = std::fs::remove_file(saved_path);
    }
}

#[test]
fn l2_ui_008_extension_entry_isolation() {
    assert_eq!(MAIN_ENTRIES, ["Selection", "Record", "Record GIF"]);
    assert_eq!(
        TOOLBAR_TOOLS,
        ["Rectangle", "Circle", "Brush", "Arrow", "Mosaic", "Text"]
    );
    assert_eq!(TOOLBAR_ACTIONS, ["Download", "Undo", "Cancel", "Done"]);

    for extension in fireshot::ui::input_map::EXTENSION_ENTRIES {
        assert!(!MAIN_ENTRIES.contains(&extension));
        assert!(!TOOLBAR_TOOLS.contains(&extension));
        assert!(!TOOLBAR_ACTIONS.contains(&extension));
    }
}

fn runtime_output_dir(case_id: &str) -> (PathBuf, bool) {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after epoch")
        .as_nanos();

    if let Ok(artifacts_dir) = std::env::var("FIRESHOT_ARTIFACTS_DIR") {
        let output_dir = PathBuf::from(artifacts_dir)
            .join("mp4")
            .join(format!("{case_id}-{timestamp}"));
        let _ = std::fs::create_dir_all(&output_dir);
        return (output_dir, false);
    }

    let output_dir = std::env::temp_dir()
        .join("fireshot-stage3-tests")
        .join(format!("{case_id}-{timestamp}"));
    let _ = std::fs::create_dir_all(&output_dir);
    (output_dir, true)
}

fn mp4_output_path(case_id: &str) -> (PathBuf, bool) {
    let (dir, should_cleanup) = runtime_output_dir(case_id);
    (dir.join(format!("{case_id}.mp4")), should_cleanup)
}
