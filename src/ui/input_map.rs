use crate::app::contract::AppCommand;
use crate::domain::geometry::{Point, Rect};
use crate::ui::CommandSink;

pub const MAIN_ENTRIES: [&str; 3] = ["Selection", "Record", "Record GIF"];
pub const TOOLBAR_TOOLS: [&str; 6] = ["Rectangle", "Circle", "Brush", "Arrow", "Mosaic", "Text"];
pub const TOOLBAR_ACTIONS: [&str; 4] = ["Download", "Undo", "Cancel", "Done"];
pub const EXTENSION_ENTRIES: [&str; 2] = ["Advanced Record", "Advanced GIF"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolbarTool {
    Rectangle,
    Circle,
    Brush,
    Arrow,
    Mosaic,
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiInput {
    MainSelection,
    MainRecord,
    MainGif,
    ToolbarUndo,
    ToolbarDownload,
    ToolbarCancel,
    ToolbarDone,
}

pub fn map_input_to_command(input: UiInput) -> AppCommand {
    match input {
        UiInput::MainSelection => AppCommand::StartSelection,
        UiInput::MainRecord => AppCommand::StartRecord,
        UiInput::MainGif => AppCommand::StartGif,
        UiInput::ToolbarUndo => AppCommand::Undo,
        UiInput::ToolbarDownload => AppCommand::Done,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionGestureKind {
    Start,
    Update,
    Finish,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SelectionGestureEvent {
    pub kind: SelectionGestureKind,
    pub anchor: Point,
    pub cursor: Point,
    pub rect: Rect,
}

pub fn selection_drag_sequence(anchor: Point, cursor: Point) -> [SelectionGestureEvent; 3] {
    let rect = Rect::from_points(anchor, cursor);
    [
        SelectionGestureEvent {
            kind: SelectionGestureKind::Start,
            anchor,
            cursor: anchor,
            rect: Rect::from_points(anchor, anchor),
        },
        SelectionGestureEvent {
            kind: SelectionGestureKind::Update,
            anchor,
            cursor,
            rect,
        },
        SelectionGestureEvent {
            kind: SelectionGestureKind::Finish,
            anchor,
            cursor,
            rect,
        },
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HitZone {
    pub label: &'static str,
    pub bounds: Rect,
}

const BASE_HIT_ZONES: [HitZone; 10] = [
    HitZone {
        label: "Rectangle",
        bounds: Rect {
            left: 0,
            top: 0,
            right: 32,
            bottom: 32,
        },
    },
    HitZone {
        label: "Circle",
        bounds: Rect {
            left: 36,
            top: 0,
            right: 68,
            bottom: 32,
        },
    },
    HitZone {
        label: "Brush",
        bounds: Rect {
            left: 72,
            top: 0,
            right: 104,
            bottom: 32,
        },
    },
    HitZone {
        label: "Arrow",
        bounds: Rect {
            left: 108,
            top: 0,
            right: 140,
            bottom: 32,
        },
    },
    HitZone {
        label: "Mosaic",
        bounds: Rect {
            left: 144,
            top: 0,
            right: 176,
            bottom: 32,
        },
    },
    HitZone {
        label: "Text",
        bounds: Rect {
            left: 180,
            top: 0,
            right: 212,
            bottom: 32,
        },
    },
    HitZone {
        label: "Download",
        bounds: Rect {
            left: 216,
            top: 0,
            right: 260,
            bottom: 32,
        },
    },
    HitZone {
        label: "Undo",
        bounds: Rect {
            left: 264,
            top: 0,
            right: 308,
            bottom: 32,
        },
    },
    HitZone {
        label: "Cancel",
        bounds: Rect {
            left: 312,
            top: 0,
            right: 356,
            bottom: 32,
        },
    },
    HitZone {
        label: "Done",
        bounds: Rect {
            left: 360,
            top: 0,
            right: 404,
            bottom: 32,
        },
    },
];

pub fn toolbar_hit_test(point: Point, dpi_percent: u32) -> Option<&'static str> {
    if dpi_percent == 0 {
        return None;
    }

    for zone in BASE_HIT_ZONES {
        let scaled = scale_rect_for_dpi(zone.bounds, dpi_percent);
        if point_in_rect(point, scaled) {
            return Some(zone.label);
        }
    }

    None
}

pub fn scale_point_for_dpi(point: Point, dpi_percent: u32) -> Point {
    Point {
        x: scale_coordinate(point.x, dpi_percent),
        y: scale_coordinate(point.y, dpi_percent),
    }
}

fn point_in_rect(point: Point, rect: Rect) -> bool {
    point.x >= rect.left && point.x < rect.right && point.y >= rect.top && point.y < rect.bottom
}

fn scale_rect_for_dpi(rect: Rect, dpi_percent: u32) -> Rect {
    Rect {
        left: scale_coordinate(rect.left, dpi_percent),
        top: scale_coordinate(rect.top, dpi_percent),
        right: scale_coordinate(rect.right, dpi_percent),
        bottom: scale_coordinate(rect.bottom, dpi_percent),
    }
}

fn scale_coordinate(value: i32, dpi_percent: u32) -> i32 {
    ((value as i64 * dpi_percent as i64) / 100) as i32
}
