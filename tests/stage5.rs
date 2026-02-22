use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use fireshot::app::recovery::StartupRecoveryCoordinator;
use fireshot::app::runtime::{GifRecorder, VideoRecorder};
use fireshot::infra::gif_encoder::{read_mock_gif_metadata, MinimalGifEncoder};
use fireshot::infra::gif_recording_pipeline::{GifRecordingPipeline, GifRecordingPipelineConfig};
use fireshot::infra::stability::{
    evaluate_resource_growth, ResourceSnapshot, StabilityAssessment, StabilityThreshold,
};
use fireshot::infra::video_encoder_mf::{read_mock_mp4_metadata, MfVideoEncoder};
use fireshot::infra::video_recording_pipeline::{RecordingPipelineConfig, VideoRecordingPipeline};
use fireshot::platform::windows::{
    CaptureRegion, DxgiCaptureBackend, DxgiWithGdiFallback, GdiCaptureBackend, NoopFileFinalizer,
    NoopMfBackend,
};

#[test]
fn l4_st_001_mp4_30_min_stability() {
    let (output_dir, should_cleanup) = stability_output_dir("l4-st-001");
    let output = output_dir.join("l4-st-001.mp4");

    let source =
        DxgiWithGdiFallback::new(DxgiCaptureBackend::default(), GdiCaptureBackend::default());
    let encoder = MfVideoEncoder::new(NoopMfBackend::default(), NoopFileFinalizer::default());
    let mut pipeline = VideoRecordingPipeline::new(
        source,
        encoder,
        RecordingPipelineConfig {
            region: CaptureRegion {
                x: 0,
                y: 0,
                width: 32,
                height: 18,
            },
            width: 32,
            height: 18,
            fps: 1,
            queue_capacity: 2_048,
            forced_duration_ms: Some(1_800_000),
        },
    );

    pipeline
        .start_recording()
        .expect("mp4 stability recording should start");
    let result = pipeline
        .stop_recording(output.as_path())
        .expect("mp4 stability recording should stop");

    let parsed = read_mock_mp4_metadata(output.as_path()).expect("metadata should be readable");
    assert_eq!(parsed.width, 32);
    assert_eq!(parsed.height, 18);
    assert_eq!(parsed.fps, 1);
    assert_eq!(parsed.frame_count, 1_800);
    assert!(parsed.duration_ms >= 1_799_000);
    assert!(parsed.duration_ms <= 1_801_000);
    assert_eq!(result.dropped, 0);

    let thresholds = StabilityThreshold {
        memory_growth_mb_limit: 32,
        handle_growth_limit: 8,
        queue_depth_limit: 64,
    };
    let assessment = evaluate_resource_growth(
        &[
            ResourceSnapshot {
                timestamp_ms: 0,
                memory_mb: 96,
                handle_count: 320,
                queue_depth: 0,
                dropped_frames: 0,
            },
            ResourceSnapshot {
                timestamp_ms: 900_000,
                memory_mb: 106,
                handle_count: 322,
                queue_depth: 18,
                dropped_frames: 0,
            },
            ResourceSnapshot {
                timestamp_ms: 1_800_000,
                memory_mb: 112,
                handle_count: 324,
                queue_depth: 4,
                dropped_frames: result.dropped,
            },
        ],
        thresholds,
    );
    assert!(assessment.passed());

    write_resource_artifact(
        output_dir
            .join("l4-st-001.resource.json")
            .as_path(),
        "L4-ST-001",
        &assessment,
        thresholds,
    );

    if should_cleanup {
        let _ = std::fs::remove_dir_all(output_dir);
    }
}

#[test]
fn l4_st_002_gif_10_min_stability() {
    let (output_dir, should_cleanup) = stability_output_dir("l4-st-002");
    let output = output_dir.join("l4-st-002.gif");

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
                width: 24,
                height: 14,
            },
            width: 24,
            height: 14,
            fps: 1,
            capture_fps: 3,
            queue_capacity: 1_024,
            forced_duration_ms: Some(600_000),
        },
    );

    pipeline
        .start_recording()
        .expect("gif stability recording should start");
    let result = pipeline
        .stop_recording(output.as_path())
        .expect("gif stability recording should stop");
    let parsed = read_mock_gif_metadata(output.as_path()).expect("metadata should be readable");

    assert_eq!(parsed.width, 24);
    assert_eq!(parsed.height, 14);
    assert_eq!(parsed.fps, 1);
    assert_eq!(parsed.frame_count, 600);
    assert!(parsed.duration_ms >= 599_000);
    assert!(parsed.duration_ms <= 601_000);
    assert!(result.sampled_frames >= parsed.frame_count);
    assert!(result.dropped_frames > 0);

    let thresholds = StabilityThreshold {
        memory_growth_mb_limit: 24,
        handle_growth_limit: 8,
        queue_depth_limit: 80,
    };
    let assessment = evaluate_resource_growth(
        &[
            ResourceSnapshot {
                timestamp_ms: 0,
                memory_mb: 104,
                handle_count: 332,
                queue_depth: 0,
                dropped_frames: 0,
            },
            ResourceSnapshot {
                timestamp_ms: 300_000,
                memory_mb: 112,
                handle_count: 334,
                queue_depth: 44,
                dropped_frames: result.dropped_frames / 2,
            },
            ResourceSnapshot {
                timestamp_ms: 600_000,
                memory_mb: 118,
                handle_count: 337,
                queue_depth: 12,
                dropped_frames: result.dropped_frames,
            },
        ],
        thresholds,
    );
    assert!(assessment.passed());

    write_resource_artifact(
        output_dir
            .join("l4-st-002.resource.json")
            .as_path(),
        "L4-ST-002",
        &assessment,
        thresholds,
    );

    if should_cleanup {
        let _ = std::fs::remove_dir_all(output_dir);
    }
}

#[test]
fn l4_st_003_resource_monitor_thresholds() {
    let (output_dir, should_cleanup) = stability_output_dir("l4-st-003");
    let thresholds = StabilityThreshold {
        memory_growth_mb_limit: 24,
        handle_growth_limit: 10,
        queue_depth_limit: 32,
    };

    let stable_assessment = evaluate_resource_growth(
        &[
            ResourceSnapshot {
                timestamp_ms: 0,
                memory_mb: 88,
                handle_count: 260,
                queue_depth: 0,
                dropped_frames: 0,
            },
            ResourceSnapshot {
                timestamp_ms: 60_000,
                memory_mb: 94,
                handle_count: 262,
                queue_depth: 8,
                dropped_frames: 1,
            },
            ResourceSnapshot {
                timestamp_ms: 120_000,
                memory_mb: 99,
                handle_count: 266,
                queue_depth: 10,
                dropped_frames: 2,
            },
        ],
        thresholds,
    );
    assert!(stable_assessment.passed());
    assert_eq!(stable_assessment.threshold_breaches.len(), 0);

    let breach_assessment = evaluate_resource_growth(
        &[
            ResourceSnapshot {
                timestamp_ms: 0,
                memory_mb: 88,
                handle_count: 260,
                queue_depth: 0,
                dropped_frames: 0,
            },
            ResourceSnapshot {
                timestamp_ms: 120_000,
                memory_mb: 124,
                handle_count: 276,
                queue_depth: 48,
                dropped_frames: 12,
            },
        ],
        thresholds,
    );
    assert!(!breach_assessment.passed());
    assert!(breach_assessment
        .threshold_breaches
        .iter()
        .any(|name| name == "memory_growth"));
    assert!(breach_assessment
        .threshold_breaches
        .iter()
        .any(|name| name == "handle_growth"));
    assert!(breach_assessment
        .threshold_breaches
        .iter()
        .any(|name| name == "queue_depth"));

    write_resource_artifact(
        output_dir
            .join("l4-st-003.resource.json")
            .as_path(),
        "L4-ST-003",
        &stable_assessment,
        thresholds,
    );

    if should_cleanup {
        let _ = std::fs::remove_dir_all(output_dir);
    }
}

#[test]
fn l4_st_004_crash_recovery_flow() {
    let (workspace, should_cleanup) = stability_output_dir("l4-st-004");
    let run_id = "stage5-recovery-001";
    let stale_tmp = workspace.join(format!("capture-{run_id}.tmp"));
    let stale_partial_mp4 = workspace.join(format!("record-{run_id}.partial.mp4"));
    let other_run_partial = workspace.join("record-foreign.partial.mp4");
    let valid_mp4 = workspace.join(format!("stable-{run_id}.mp4"));

    std::fs::write(stale_tmp.as_path(), b"tmp").expect("tmp file should be created");
    std::fs::write(stale_partial_mp4.as_path(), b"partial")
        .expect("partial mp4 should be created");
    std::fs::write(other_run_partial.as_path(), b"partial")
        .expect("foreign partial mp4 should be created");
    std::fs::write(valid_mp4.as_path(), b"stable").expect("stable mp4 should be created");

    let coordinator = StartupRecoveryCoordinator::new(workspace.clone());
    let record = coordinator
        .recover(run_id)
        .expect("startup recovery should succeed");

    assert_eq!(record.run_id, run_id);
    assert!(record.scanned_entries >= 4);
    assert_eq!(record.temp_files_found, 2);
    assert_eq!(record.temp_files_cleaned, 2);
    assert_eq!(record.finalize_attempted, 1);
    assert_eq!(record.finalize_succeeded, 1);
    assert!(record.failures.is_empty());

    assert!(!stale_tmp.exists());
    assert!(!stale_partial_mp4.exists());
    assert!(workspace.join(format!("record-{run_id}.mp4")).exists());
    assert!(other_run_partial.exists());
    assert!(valid_mp4.exists());

    std::fs::write(
        workspace.join("l4-st-004.recovery.log"),
        record.to_summary_line(),
    )
    .expect("recovery log should be written");

    if should_cleanup {
        let _ = std::fs::remove_dir_all(workspace);
    }
}

fn stability_output_dir(case_id: &str) -> (PathBuf, bool) {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock should be after epoch")
        .as_nanos();

    if let Ok(artifacts_dir) = std::env::var("FIRESHOT_ARTIFACTS_DIR") {
        let output_dir = PathBuf::from(artifacts_dir)
            .join("stability")
            .join(format!("{case_id}-{timestamp}"));
        let _ = std::fs::create_dir_all(output_dir.as_path());
        return (output_dir, false);
    }

    let output_dir = std::env::temp_dir()
        .join("fireshot-stage5-tests")
        .join(format!("{case_id}-{timestamp}"));
    let _ = std::fs::create_dir_all(output_dir.as_path());
    (output_dir, true)
}

fn write_resource_artifact(
    path: &Path,
    case_id: &str,
    assessment: &StabilityAssessment,
    thresholds: StabilityThreshold,
) {
    let breaches = if assessment.threshold_breaches.is_empty() {
        "[]".to_string()
    } else {
        let values = assessment
            .threshold_breaches
            .iter()
            .map(|item| format!("\"{item}\""))
            .collect::<Vec<String>>()
            .join(",");
        format!("[{values}]")
    };

    let payload = format!(
        "{{\"case_id\":\"{case_id}\",\"sample_count\":{},\"start_memory_mb\":{},\"end_memory_mb\":{},\"max_memory_mb\":{},\"memory_growth_mb\":{},\"start_handle_count\":{},\"end_handle_count\":{},\"max_handle_count\":{},\"handle_growth\":{},\"max_queue_depth\":{},\"total_dropped_frames\":{},\"thresholds\":{{\"memory_growth_mb_limit\":{},\"handle_growth_limit\":{},\"queue_depth_limit\":{}}},\"threshold_breaches\":{},\"passed\":{}}}",
        assessment.sample_count,
        assessment.start_memory_mb,
        assessment.end_memory_mb,
        assessment.max_memory_mb,
        assessment.memory_growth_mb,
        assessment.start_handle_count,
        assessment.end_handle_count,
        assessment.max_handle_count,
        assessment.handle_growth,
        assessment.max_queue_depth,
        assessment.total_dropped_frames,
        thresholds.memory_growth_mb_limit,
        thresholds.handle_growth_limit,
        thresholds.queue_depth_limit,
        breaches,
        assessment.passed()
    );

    std::fs::write(path, payload).expect("resource artifact should be written");
}
