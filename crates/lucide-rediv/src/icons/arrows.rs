//! Arrows and chevrons.

use crate::icon::IconData;
use crate::shape::Shape;

/// Lucide `arrow-right`.
pub const ARROW_RIGHT: IconData = IconData::new(
    "arrow-right",
    &[Shape::path("M5 12h14"), Shape::path("m12 5 7 7-7 7")],
);

/// Lucide `arrow-left`.
pub const ARROW_LEFT: IconData = IconData::new(
    "arrow-left",
    &[Shape::path("M19 12H5"), Shape::path("m12 19-7-7 7-7")],
);

/// Lucide `arrow-up`.
pub const ARROW_UP: IconData = IconData::new(
    "arrow-up",
    &[Shape::path("M12 19V5"), Shape::path("m5 12 7-7 7 7")],
);

/// Lucide `arrow-down`.
pub const ARROW_DOWN: IconData = IconData::new(
    "arrow-down",
    &[Shape::path("M12 5v14"), Shape::path("m19 12-7 7-7-7")],
);

/// Lucide `chevron-right`.
pub const CHEVRON_RIGHT: IconData = IconData::new("chevron-right", &[Shape::path("m9 18 6-6-6-6")]);

/// Lucide `chevron-left`.
pub const CHEVRON_LEFT: IconData = IconData::new("chevron-left", &[Shape::path("m15 18-6-6 6-6")]);

/// Lucide `chevron-up`.
pub const CHEVRON_UP: IconData = IconData::new("chevron-up", &[Shape::path("m18 15-6-6-6 6")]);

/// Lucide `chevron-down`.
pub const CHEVRON_DOWN: IconData = IconData::new("chevron-down", &[Shape::path("m6 9 6 6 6-6")]);

/// Lucide `external-link`.
pub const EXTERNAL_LINK: IconData = IconData::new(
    "external-link",
    &[
        Shape::path("M15 3h6v6"),
        Shape::path("M10 14 21 3"),
        Shape::path("M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"),
    ],
);

/// Lucide `log-in`.
pub const LOG_IN: IconData = IconData::new(
    "log-in",
    &[
        Shape::path("M15 3h4a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-4"),
        Shape::polyline("10 17 15 12 10 7"),
        Shape::line(15.0, 12.0, 3.0, 12.0),
    ],
);

/// Lucide `log-out`.
pub const LOG_OUT: IconData = IconData::new(
    "log-out",
    &[
        Shape::path("M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"),
        Shape::polyline("16 17 21 12 16 7"),
        Shape::line(21.0, 12.0, 9.0, 12.0),
    ],
);
