use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fireshot::app::contract::{AppCommand, AppCommandKind, AppEvent, AppState, AppWarning};
use fireshot::app::runtime::{
    AppRuntime, GifRecordResult, GifRecorder, NoopScreenshotSaver, NoopVideoRecorder,
    RecordingArtifactMeta,
};
use fireshot::infra::gif_encoder::{read_mock_gif_metadata, GifEncoder, MinimalGifEncoder};
use fireshot::infra::gif_recording_pipeline::{GifRecordingPipeline, GifRecordingPipelineConfig};
use fireshot::platform::windows::{
    CaptureRegion, CapturedFrame, DxgiCaptureBackend, DxgiWithGdiFallback, GdiCaptureBackend,
};
use fireshot::ui::input_map::{
    dispatch_input, map_input_to_command, MAIN_ENTRIES, TOOLBAR_ACTIONS, TOOLBAR_TOOLS, UiInput,
};
use fireshot::ui::CommandSink;

#[derive(Default)]
struct StubGifRecorder {
    start_calls: u32,
    stop_calls: u32,
    cancel_calls: u32,
}

impl GifRecorder for StubGifRecorder {
    fn start_recording(&mut self) -> Result<(), fireshot::app::contract::AppError> {
        self.start_calls += 1;
        Ok(())
    }

    fn stop_recording(
        &mut self,
        path: &Path,
    ) -> Result<GifRecordResult, fireshot::app::contract::AppError> {
        self.stop_calls += 1;
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let tiny_gif: [u8; 43] = [
            71, 73, 70, 56, 57, 97, 1, 0, 1, 0, 128, 0, 0, 0, 0, 0, 255, 255, 255, 33, 249, 4,
            0, 0, 0, 0, 0, 44, 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 68, 1, 0, 59,
        ];
        std::fs::write(path, tiny_gif)
            .map_err(|error| fireshot::app::contract::AppError::Io { kind: error.kind() })?;
        Ok(GifRecordResult {
            path: path.to_path_buf(),
            sampled_frames: 24,
            dropped_frames: 0,
            metadata: RecordingArtifactMeta {
                width: 640,
                height: 360,
                fps: 12,
                frame_count: 24,
                duration_ms: 2_000,
            },
        })
    }

    fn cancel_recording(&mut self) -> Result<(), fireshot::app::contract::AppError> {
        self.cancel_calls += 1;
        Ok(())
    }
}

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
fn l1_ap_003_gif_session_state_machine() {
    let (output_dir, should_cleanup) = runtime_output_dir("l1-ap-003");
    let mut runtime = AppRuntime::with_ports_and_gif(
        Box::new(NoopScreenshotSaver),
        Box::new(NoopVideoRecorder),
        Box::new(StubGifRecorder::default()),
        output_dir.clone(),
    );

    let start_events = runtime
        .dispatch(AppCommand::StartGif)
        .expect("start gif should succeed");
    assert!(start_events
        .iter()
        .any(|event| matches!(event, AppEvent::StateChanged(AppState::RecordingGif))));

    let stop_events = runtime
        .dispatch(AppCommand::StopSession)
        .expect("stop gif should succeed");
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
    assert!(runtime.last_gif_result().is_some());
    assert_eq!(runtime.state(), AppState::Idle);

    let invalid_events = runtime
        .dispatch(AppCommand::StopSession)
        .expect("idle stop should emit warning event");
    assert_eq!(
        invalid_events,
        vec![AppEvent::Warning(AppWarning::InvalidState {
            from: AppState::Idle,
            command: AppCommandKind::StopSession,
        })]
    );

    if should_cleanup {
        let _ = std::fs::remove_file(saved_path);
    }
}

#[test]
fn l2_if_003_gif_structure_and_lzw_valid() {
    let (output, should_cleanup) = gif_output_path("l2-if-003");
    let mut encoder = MinimalGifEncoder::default();
    encoder
        .open(output.as_path(), 320, 180, 12)
        .expect("open should succeed");
    for index in 0..18u64 {
        encoder
            .push(&CapturedFrame::solid_color(
                320,
                180,
                index,
                index * 83,
                [
                    ((index * 23) % 255) as u8,
                    ((index * 41) % 255) as u8,
                    ((index * 13) % 255) as u8,
                    255,
                ],
            ))
            .expect("push should succeed");
    }
    let metadata = encoder.close().expect("close should succeed");

    let bytes = std::fs::read(output.as_path()).expect("gif output should exist");
    assert!(bytes.starts_with(b"GIF89a"));
    assert_eq!(bytes.last().copied(), Some(0x3B));
    assert!(bytes.len() > 1024);

    let frame_markers = bytes.iter().filter(|&&byte| byte == 0x2C).count();
    assert!(frame_markers as u64 >= metadata.frame_count);

    let parsed = read_mock_gif_metadata(output.as_path()).expect("metadata should be readable");
    assert_eq!(parsed.width, 320);
    assert_eq!(parsed.height, 180);
    assert_eq!(parsed.fps, 12);
    assert_eq!(parsed.frame_count, 18);
    assert!(parsed.duration_ms >= 1_300);

    if should_cleanup {
        let _ = std::fs::remove_file(output);
    }
}

#[test]
fn l2_if_004_gif_sampling_and_backpressure() {
    let (output, should_cleanup) = gif_output_path("l2-if-004");
    let source =
        DxgiWithGdiFallback::new(DxgiCaptureBackend::default(), GdiCaptureBackend::default());
    let encoder = MinimalGifEncoder::default();
    let mut pipeline = GifRecordingPipeline::new(
        source,
        encoder,
        GifRecordingPipelineConfig {
            region: CaptureRegion {
                x: 0,
                y: 0,
                width: 800,
                height: 450,
            },
            width: 800,
            height: 450,
            fps: 12,
            capture_fps: 60,
            queue_capacity: 8,
            forced_duration_ms: Some(3_000),
        },
    );

    pipeline
        .start_recording()
        .expect("pipeline start should succeed");
    let result = pipeline
        .stop_recording(output.as_path())
        .expect("pipeline stop should succeed");

    assert!(result.path.exists());
    assert!(result.sampled_frames > 0);
    assert!(result.dropped_frames > 0);
    assert!(result.sampled_frames >= result.metadata.frame_count);
    assert!(result.metadata.frame_count <= 8);

    let parsed = read_mock_gif_metadata(output.as_path()).expect("metadata should be readable");
    assert_eq!(parsed.width, 800);
    assert_eq!(parsed.height, 450);
    assert_eq!(parsed.fps, 12);

    if should_cleanup {
        let _ = std::fs::remove_file(output);
    }
}

#[test]
fn l2_ui_004_gif_ui_control_flow() {
    assert_eq!(map_input_to_command(UiInput::MainGif), AppCommand::StartGif);

    let mut sink = CollectingSink::default();
    dispatch_input(&mut sink, UiInput::MainGif);
    assert_eq!(sink.commands, vec![AppCommand::StartGif]);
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

#[test]
fn l3_e2e_003_gif_end_to_end() {
    let (output_dir, should_cleanup) = runtime_output_dir("l3-e2e-003");
    let source =
        DxgiWithGdiFallback::new(DxgiCaptureBackend::default(), GdiCaptureBackend::default());
    let encoder = MinimalGifEncoder::default();
    let pipeline = GifRecordingPipeline::new(
        source,
        encoder,
        GifRecordingPipelineConfig {
            region: CaptureRegion {
                x: 10,
                y: 20,
                width: 960,
                height: 540,
            },
            width: 960,
            height: 540,
            fps: 12,
            capture_fps: 30,
            queue_capacity: 120,
            forced_duration_ms: Some(3_000),
        },
    );
    let mut runtime = AppRuntime::with_ports_and_gif(
        Box::new(NoopScreenshotSaver),
        Box::new(NoopVideoRecorder),
        Box::new(pipeline),
        output_dir.clone(),
    );

    runtime
        .dispatch(AppCommand::StartGif)
        .expect("gif should start");
    let stop_events = runtime
        .dispatch(AppCommand::StopSession)
        .expect("gif should stop");

    let saved_path = stop_events
        .iter()
        .find_map(|event| match event {
            AppEvent::Saved(path) => Some(path.clone()),
            _ => None,
        })
        .expect("stop should emit saved path");
    assert!(saved_path.exists());

    let bytes = std::fs::read(saved_path.as_path()).expect("gif output should exist");
    assert!(bytes.starts_with(b"GIF89a"));

    let parsed = read_mock_gif_metadata(saved_path.as_path()).expect("metadata should exist");
    assert_eq!(parsed.width, 960);
    assert_eq!(parsed.height, 540);
    assert_eq!(parsed.fps, 12);
    assert!(parsed.frame_count >= 30);
    assert!(parsed.duration_ms >= 2_900);
    assert!(parsed.duration_ms <= 3_200);

    if should_cleanup {
        let _ = std::fs::remove_file(saved_path);
    }
}

fn runtime_output_dir(case_id: &str) -> (PathBuf, bool) {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after epoch")
        .as_nanos();

    if let Ok(artifacts_dir) = std::env::var("FIRESHOT_ARTIFACTS_DIR") {
        let output_dir = PathBuf::from(artifacts_dir)
            .join("gif")
            .join(format!("{case_id}-{timestamp}"));
        let _ = std::fs::create_dir_all(&output_dir);
        return (output_dir, false);
    }

    let output_dir = std::env::temp_dir()
        .join("fireshot-stage4-tests")
        .join(format!("{case_id}-{timestamp}"));
    let _ = std::fs::create_dir_all(&output_dir);
    (output_dir, true)
}

fn gif_output_path(case_id: &str) -> (PathBuf, bool) {
    let (dir, should_cleanup) = runtime_output_dir(case_id);
    (dir.join(format!("{case_id}.gif")), should_cleanup)
}
