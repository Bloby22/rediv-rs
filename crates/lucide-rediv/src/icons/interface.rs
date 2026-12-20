//! Interface objects: people, places, devices and media.

use crate::icon::IconData;
use crate::shape::Shape;

/// Lucide `home`.
pub const HOME: IconData = IconData::new(
    "home",
    &[
        Shape::path("m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"),
        Shape::polyline("9 22 9 12 15 12 15 22"),
    ],
);

/// Lucide `user`.
pub const USER: IconData = IconData::new(
    "user",
    &[
        Shape::path("M19 21v-2a4 4 0 0 0-4-4H9a4 4 0 0 0-4 4v2"),
        Shape::circle(12.0, 7.0, 4.0),
    ],
);

/// Lucide `heart`.
pub const HEART: IconData = IconData::new(
    "heart",
    &[Shape::path(
        "M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z",
    )],
);

/// Lucide `star`.
pub const STAR: IconData = IconData::new(
    "star",
    &[Shape::polygon(
        "12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2",
    )],
);

/// Lucide `bell`.
pub const BELL: IconData = IconData::new(
    "bell",
    &[
        Shape::path("M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9"),
        Shape::path("M10.3 21a1.94 1.94 0 0 0 3.4 0"),
    ],
);

/// Lucide `calendar`.
pub const CALENDAR: IconData = IconData::new(
    "calendar",
    &[
        Shape::rect(3.0, 4.0, 18.0, 18.0, 2.0),
        Shape::line(16.0, 2.0, 16.0, 6.0),
        Shape::line(8.0, 2.0, 8.0, 6.0),
        Shape::line(3.0, 10.0, 21.0, 10.0),
    ],
);

/// Lucide `clock`.
pub const CLOCK: IconData = IconData::new(
    "clock",
    &[
        Shape::circle(12.0, 12.0, 10.0),
        Shape::polyline("12 6 12 12 16 14"),
    ],
);

/// Lucide `eye`.
pub const EYE: IconData = IconData::new(
    "eye",
    &[
        Shape::path(
            "M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0",
        ),
        Shape::circle(12.0, 12.0, 3.0),
    ],
);

/// Lucide `eye-off`.
pub const EYE_OFF: IconData = IconData::new(
    "eye-off",
    &[
        Shape::path(
            "M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49",
        ),
        Shape::path("M14.084 14.158a3 3 0 0 1-4.242-4.242"),
        Shape::path(
            "M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143",
        ),
        Shape::path("m2 2 20 20"),
    ],
);

/// Lucide `sun`.
pub const SUN: IconData = IconData::new(
    "sun",
    &[
        Shape::circle(12.0, 12.0, 4.0),
        Shape::path("M12 2v2"),
        Shape::path("M12 20v2"),
        Shape::path("m4.93 4.93 1.41 1.41"),
        Shape::path("m17.66 17.66 1.41 1.41"),
        Shape::path("M2 12h2"),
        Shape::path("M20 12h2"),
        Shape::path("m6.34 17.66-1.41 1.41"),
        Shape::path("m19.07 4.93-1.41 1.41"),
    ],
);

/// Lucide `moon`.
pub const MOON: IconData =
    IconData::new("moon", &[Shape::path("M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z")]);

/// Lucide `monitor`.
pub const MONITOR: IconData = IconData::new(
    "monitor",
    &[
        Shape::rect(2.0, 3.0, 20.0, 14.0, 2.0),
        Shape::line(8.0, 21.0, 16.0, 21.0),
        Shape::line(12.0, 17.0, 12.0, 21.0),
    ],
);

/// Lucide `smartphone`.
pub const SMARTPHONE: IconData = IconData::new(
    "smartphone",
    &[
        Shape::rect(5.0, 2.0, 14.0, 20.0, 2.0),
        Shape::path("M12 18h.01"),
    ],
);

/// Lucide `mail`.
pub const MAIL: IconData = IconData::new(
    "mail",
    &[
        Shape::rect(2.0, 4.0, 20.0, 16.0, 2.0),
        Shape::path("m22 7-8.97 5.7a1.94 1.94 0 0 1-2.06 0L2 7"),
    ],
);

/// Lucide `message-circle`.
pub const MESSAGE_CIRCLE: IconData = IconData::new(
    "message-circle",
    &[Shape::path("M7.9 20A9 9 0 1 0 4 16.1L2 22Z")],
);

/// Lucide `globe`.
pub const GLOBE: IconData = IconData::new(
    "globe",
    &[
        Shape::circle(12.0, 12.0, 10.0),
        Shape::path("M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"),
        Shape::path("M2 12h20"),
    ],
);

/// Lucide `play`.
pub const PLAY: IconData = IconData::new("play", &[Shape::polygon("6 3 20 12 6 21 6 3")]);

/// Lucide `pause`.
pub const PAUSE: IconData = IconData::new(
    "pause",
    &[
        Shape::rect(6.0, 4.0, 4.0, 16.0, 1.0),
        Shape::rect(14.0, 4.0, 4.0, 16.0, 1.0),
    ],
);

/// Lucide `music`.
pub const MUSIC: IconData = IconData::new(
    "music",
    &[
        Shape::path("M9 18V5l12-2v13"),
        Shape::circle(6.0, 18.0, 3.0),
        Shape::circle(18.0, 16.0, 3.0),
    ],
);

/// Lucide `image`.
pub const IMAGE: IconData = IconData::new(
    "image",
    &[
        Shape::rect(3.0, 3.0, 18.0, 18.0, 2.0),
        Shape::circle(9.0, 9.0, 2.0),
        Shape::path("m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"),
    ],
);
