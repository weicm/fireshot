use fireshot::app::contract::AppCommand;
use fireshot::ui::input_map::{
    dispatch_input, map_hotkey_to_command, map_input_to_command, UiInput,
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
fn l2_ui_001_ui_input_mapping_covers_main_entries_and_invalid_hotkey() {
    assert_eq!(
        map_input_to_command(UiInput::MainSelection),
        AppCommand::StartSelection
    );
    assert_eq!(
        map_input_to_command(UiInput::MainRecord),
        AppCommand::StartRecord
    );
    assert_eq!(map_input_to_command(UiInput::MainGif), AppCommand::StartGif);
    assert_eq!(
        map_input_to_command(UiInput::ToolbarCancel),
        AppCommand::Cancel
    );
    assert_eq!(map_input_to_command(UiInput::ToolbarDone), AppCommand::Done);

    assert_eq!(
        map_hotkey_to_command("Ctrl+Shift+R"),
        Some(AppCommand::StartRecord)
    );
    assert_eq!(map_hotkey_to_command("Ctrl+Shift+X"), None);

    let mut sink = CollectingSink::default();
    dispatch_input(&mut sink, UiInput::MainSelection);
    dispatch_input(&mut sink, UiInput::MainRecord);
    dispatch_input(&mut sink, UiInput::MainGif);

    assert_eq!(
        sink.commands,
        vec![
            AppCommand::StartSelection,
            AppCommand::StartRecord,
            AppCommand::StartGif,
        ]
    );
}
