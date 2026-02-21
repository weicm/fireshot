use fireshot::app::contract::{AppCommand, AppCommandKind, AppEvent, AppState, AppWarning};
use fireshot::app::runtime::AppRuntime;

#[test]
fn runtime_dispatches_state_transitions_and_save_event() {
    let mut runtime = AppRuntime::new();

    let selection = runtime
        .dispatch(AppCommand::StartSelection)
        .expect("idle -> selecting should succeed");
    assert!(selection
        .iter()
        .any(|event| matches!(event, AppEvent::StateChanged(AppState::Selecting))));

    let annotating = runtime
        .dispatch(AppCommand::Done)
        .expect("selecting -> annotating should succeed");
    assert!(annotating
        .iter()
        .any(|event| matches!(event, AppEvent::StateChanged(AppState::Annotating))));
}

#[test]
fn runtime_emits_warning_event_for_invalid_transition() {
    let mut runtime = AppRuntime::new();

    let events = runtime
        .dispatch(AppCommand::Done)
        .expect("runtime dispatch should surface invalid transitions as warning events");

    assert_eq!(
        events,
        vec![AppEvent::Warning(AppWarning::InvalidState {
            from: AppState::Idle,
            command: AppCommandKind::Done,
        })]
    );
}
