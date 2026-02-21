use crate::domain::geometry::{Point, Rect};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnotationOp {
    Rectangle { rect: Rect },
    Circle { rect: Rect },
    Brush { points: Vec<Point> },
    Arrow { from: Point, to: Point },
    Mosaic { rect: Rect, block_size: u32 },
    Text { position: Point, content: String },
}
