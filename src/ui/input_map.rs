use crate::app::contract::AppCommand;
use crate::ui::CommandSink;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiInput {
    MainSelection,
    MainRecord,
    MainGif,
    ToolbarCancel,
    ToolbarDone,
}

pub fn map_input_to_command(input: UiInput) -> AppCommand {
    match input {
        UiInput::MainSelection => AppCommand::StartSelection,
        UiInput::MainRecord => AppCommand::StartRecord,
        UiInput::MainGif => AppCommand::StartGif,
        UiInput::ToolbarCancel => AppCommand::Cancel,
        UiInput::ToolbarDone => AppCommand::Done,
    }
}

pub fn map_hotkey_to_command(chord: &str) -> Option<AppCommand> {
    match chord.trim() {
        "Ctrl+Shift+A" => Some(AppCommand::StartSelection),
        "Ctrl+Shift+R" => Some(AppCommand::StartRecord),
        "Ctrl+Shift+G" => Some(AppCommand::StartGif),
        _ => None,
    }
}

pub fn dispatch_input<S: CommandSink>(sink: &mut S, input: UiInput) {
    sink.send(map_input_to_command(input));
}
