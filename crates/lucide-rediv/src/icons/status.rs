//! Status, files and security.

use crate::icon::IconData;
use crate::shape::Shape;

/// Lucide `info`.
pub const INFO: IconData = IconData::new(
    "info",
    &[
        Shape::circle(12.0, 12.0, 10.0),
        Shape::path("M12 16v-4"),
        Shape::path("M12 8h.01"),
    ],
);

/// Lucide `circle-alert`.
pub const CIRCLE_ALERT: IconData = IconData::new(
    "circle-alert",
    &[
        Shape::circle(12.0, 12.0, 10.0),
        Shape::line(12.0, 8.0, 12.0, 12.0),
        Shape::line(12.0, 16.0, 12.01, 16.0),
    ],
);

/// Lucide `triangle-alert`.
pub const TRIANGLE_ALERT: IconData = IconData::new(
    "triangle-alert",
    &[
        Shape::path("m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"),
        Shape::path("M12 9v4"),
        Shape::path("M12 17h.01"),
    ],
);

/// Lucide `circle-check`.
pub const CIRCLE_CHECK: IconData = IconData::new(
    "circle-check",
    &[
        Shape::circle(12.0, 12.0, 10.0),
        Shape::path("m9 12 2 2 4-4"),
    ],
);

/// Lucide `file`.
pub const FILE: IconData = IconData::new(
    "file",
    &[
        Shape::path("M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"),
        Shape::path("M14 2v4a2 2 0 0 0 2 2h4"),
    ],
);

/// Lucide `folder`.
pub const FOLDER: IconData = IconData::new(
    "folder",
    &[Shape::path(
        "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z",
    )],
);

/// Lucide `code`.
pub const CODE: IconData = IconData::new(
    "code",
    &[
        Shape::polyline("16 18 22 12 16 6"),
        Shape::polyline("8 6 2 12 8 18"),
    ],
);

/// Lucide `terminal`.
pub const TERMINAL: IconData = IconData::new(
    "terminal",
    &[
        Shape::polyline("4 17 10 11 4 5"),
        Shape::line(12.0, 19.0, 20.0, 19.0),
    ],
);

/// Lucide `lock`.
pub const LOCK: IconData = IconData::new(
    "lock",
    &[
        Shape::rect(3.0, 11.0, 18.0, 11.0, 2.0),
        Shape::path("M7 11V7a5 5 0 0 1 10 0v4"),
    ],
);

/// Lucide `shield`.
pub const SHIELD: IconData = IconData::new(
    "shield",
    &[Shape::path(
        "M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z",
    )],
);

/// Lucide `zap`.
pub const ZAP: IconData = IconData::new(
    "zap",
    &[Shape::polygon("13 2 3 14 12 14 11 22 21 10 12 10 13 2")],
);
