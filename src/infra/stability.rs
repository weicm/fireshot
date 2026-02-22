#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceSnapshot {
    pub timestamp_ms: u64,
    pub memory_mb: u64,
    pub handle_count: u64,
    pub queue_depth: usize,
    pub dropped_frames: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StabilityThreshold {
    pub memory_growth_mb_limit: u64,
    pub handle_growth_limit: u64,
    pub queue_depth_limit: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StabilityAssessment {
    pub sample_count: usize,
    pub start_memory_mb: u64,
    pub end_memory_mb: u64,
    pub max_memory_mb: u64,
    pub memory_growth_mb: i64,
    pub start_handle_count: u64,
    pub end_handle_count: u64,
    pub max_handle_count: u64,
    pub handle_growth: i64,
    pub max_queue_depth: usize,
    pub total_dropped_frames: u64,
    pub threshold_breaches: Vec<String>,
}

impl StabilityAssessment {
    pub fn passed(&self) -> bool {
        self.threshold_breaches.is_empty()
    }
}

pub fn evaluate_resource_growth(
    snapshots: &[ResourceSnapshot],
    threshold: StabilityThreshold,
) -> StabilityAssessment {
    if snapshots.is_empty() {
        return StabilityAssessment {
            sample_count: 0,
            start_memory_mb: 0,
            end_memory_mb: 0,
            max_memory_mb: 0,
            memory_growth_mb: 0,
            start_handle_count: 0,
            end_handle_count: 0,
            max_handle_count: 0,
            handle_growth: 0,
            max_queue_depth: 0,
            total_dropped_frames: 0,
            threshold_breaches: vec!["no_samples".to_string()],
        };
    }

    let start = snapshots.first().expect("already checked non-empty");
    let end = snapshots.last().expect("already checked non-empty");
    let max_memory_mb = snapshots
        .iter()
        .map(|snapshot| snapshot.memory_mb)
        .max()
        .unwrap_or(0);
    let max_handle_count = snapshots
        .iter()
        .map(|snapshot| snapshot.handle_count)
        .max()
        .unwrap_or(0);
    let max_queue_depth = snapshots
        .iter()
        .map(|snapshot| snapshot.queue_depth)
        .max()
        .unwrap_or(0);
    let total_dropped_frames = snapshots
        .iter()
        .map(|snapshot| snapshot.dropped_frames)
        .max()
        .unwrap_or(0);

    let memory_growth_mb = end.memory_mb as i64 - start.memory_mb as i64;
    let handle_growth = end.handle_count as i64 - start.handle_count as i64;
    let mut threshold_breaches = Vec::new();

    if memory_growth_mb > threshold.memory_growth_mb_limit as i64 {
        threshold_breaches.push("memory_growth".to_string());
    }
    if handle_growth > threshold.handle_growth_limit as i64 {
        threshold_breaches.push("handle_growth".to_string());
    }
    if max_queue_depth > threshold.queue_depth_limit {
        threshold_breaches.push("queue_depth".to_string());
    }

    StabilityAssessment {
        sample_count: snapshots.len(),
        start_memory_mb: start.memory_mb,
        end_memory_mb: end.memory_mb,
        max_memory_mb,
        memory_growth_mb,
        start_handle_count: start.handle_count,
        end_handle_count: end.handle_count,
        max_handle_count,
        handle_growth,
        max_queue_depth,
        total_dropped_frames,
        threshold_breaches,
    }
}
