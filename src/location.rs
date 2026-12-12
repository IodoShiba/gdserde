
use godot::prelude::*;

#[derive(GodotClass, Clone)]
#[class(no_init, base = RefCounted)]
pub struct GdSerdeLocation {
    #[var(no_set)]
    line: i64,
    #[var(no_set)]
    column: i64,
}

impl GdSerdeLocation {
    #[allow(unused)]
    pub(crate) fn new(line: i64, column: i64) -> Self {
        GdSerdeLocation { line, column }
    }

    #[allow(unused)]
    pub(crate) fn from_offset(text: &str, offset: usize) -> Option<Self> {
        let before = text.get(..offset) ?;
        let line_start = before.rfind('\n').map_or(0, |i| i + 1);

        let line = before.matches('\n').count() + 1;
        let column = before[line_start..].chars().count() + 1;

        Some (
            GdSerdeLocation::new(
                line as i64,
                column as i64
            )
        )
    }
}
