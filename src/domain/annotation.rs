use crate::domain::geometry::{Point, Rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnotationTool {
    Rectangle,
    Circle,
    Brush,
    Arrow,
    Mosaic,
    Text,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnotationOp {
    Rectangle { rect: Rect },
    Circle { rect: Rect },
    Brush { points: Vec<Point> },
    Arrow { from: Point, to: Point },
    Mosaic { rect: Rect, block_size: u32 },
    Text { position: Point, content: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnotationError {
    EmptyShapeBounds { tool: AnnotationTool },
    InvalidBrushPoints,
    InvalidArrowPoints,
    InvalidMosaicBlockSize,
    EmptyText,
}

impl AnnotationOp {
    pub fn tool(&self) -> AnnotationTool {
        match self {
            Self::Rectangle { .. } => AnnotationTool::Rectangle,
            Self::Circle { .. } => AnnotationTool::Circle,
            Self::Brush { .. } => AnnotationTool::Brush,
            Self::Arrow { .. } => AnnotationTool::Arrow,
            Self::Mosaic { .. } => AnnotationTool::Mosaic,
            Self::Text { .. } => AnnotationTool::Text,
        }
    }

    pub fn validate(&self) -> Result<(), AnnotationError> {
        match self {
            Self::Rectangle { rect } => validate_non_empty_rect(*rect, AnnotationTool::Rectangle),
            Self::Circle { rect } => validate_non_empty_rect(*rect, AnnotationTool::Circle),
            Self::Brush { points } => {
                if points.len() < 2 {
                    return Err(AnnotationError::InvalidBrushPoints);
                }
                Ok(())
            }
            Self::Arrow { from, to } => {
                if from == to {
                    return Err(AnnotationError::InvalidArrowPoints);
                }
                Ok(())
            }
            Self::Mosaic { rect, block_size } => {
                validate_non_empty_rect(*rect, AnnotationTool::Mosaic)?;
                if *block_size == 0 {
                    return Err(AnnotationError::InvalidMosaicBlockSize);
                }
                Ok(())
            }
            Self::Text { content, .. } => {
                if content.trim().is_empty() {
                    return Err(AnnotationError::EmptyText);
                }
                Ok(())
            }
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnnotationDocument {
    applied: Vec<AnnotationOp>,
    redo_stack: Vec<AnnotationOp>,
}

impl AnnotationDocument {
    pub fn apply(&mut self, op: AnnotationOp) -> Result<(), AnnotationError> {
        op.validate()?;
        self.applied.push(op);
        self.redo_stack.clear();
        Ok(())
    }

    pub fn undo(&mut self) -> Option<AnnotationOp> {
        let op = self.applied.pop()?;
        self.redo_stack.push(op.clone());
        Some(op)
    }

    pub fn redo(&mut self) -> Option<AnnotationOp> {
        let op = self.redo_stack.pop()?;
        self.applied.push(op.clone());
        Some(op)
    }

    pub fn operations(&self) -> &[AnnotationOp] {
        &self.applied
    }

    pub fn len(&self) -> usize {
        self.applied.len()
    }

    pub fn can_undo(&self) -> bool {
        !self.applied.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn clear(&mut self) {
        self.applied.clear();
        self.redo_stack.clear();
    }
}

fn validate_non_empty_rect(rect: Rect, tool: AnnotationTool) -> Result<(), AnnotationError> {
    if rect.width() == 0 || rect.height() == 0 {
        return Err(AnnotationError::EmptyShapeBounds { tool });
    }
    Ok(())
}
