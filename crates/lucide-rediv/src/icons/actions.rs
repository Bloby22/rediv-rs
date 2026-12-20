//! Actions: add, remove, edit, save, search and friends.

use crate::icon::IconData;
use crate::shape::Shape;

/// Lucide `plus`.
pub const PLUS: IconData =
    IconData::new("plus", &[Shape::path("M5 12h14"), Shape::path("M12 5v14")]);

/// Lucide `minus`.
pub const MINUS: IconData = IconData::new("minus", &[Shape::path("M5 12h14")]);

/// Lucide `x`.
pub const X: IconData = IconData::new("x", &[Shape::path("M18 6 6 18"), Shape::path("m6 6 12 12")]);

/// Lucide `check`.
pub const CHECK: IconData = IconData::new("check", &[Shape::path("M20 6 9 17l-5-5")]);

/// Lucide `search`.
pub const SEARCH: IconData = IconData::new(
    "search",
    &[
        Shape::circle(11.0, 11.0, 8.0),
        Shape::path("m21 21-4.3-4.3"),
    ],
);

/// Lucide `menu`.
pub const MENU: IconData = IconData::new(
    "menu",
    &[
        Shape::line(4.0, 6.0, 20.0, 6.0),
        Shape::line(4.0, 12.0, 20.0, 12.0),
        Shape::line(4.0, 18.0, 20.0, 18.0),
    ],
);

/// Lucide `sliders-horizontal`.
pub const SLIDERS_HORIZONTAL: IconData = IconData::new(
    "sliders-horizontal",
    &[
        Shape::line(21.0, 4.0, 14.0, 4.0),
        Shape::line(10.0, 4.0, 3.0, 4.0),
        Shape::line(21.0, 12.0, 12.0, 12.0),
        Shape::line(8.0, 12.0, 3.0, 12.0),
        Shape::line(21.0, 20.0, 16.0, 20.0),
        Shape::line(12.0, 20.0, 3.0, 20.0),
        Shape::line(14.0, 2.0, 14.0, 6.0),
        Shape::line(8.0, 10.0, 8.0, 14.0),
        Shape::line(16.0, 18.0, 16.0, 22.0),
    ],
);

/// Lucide `pencil`.
pub const PENCIL: IconData = IconData::new(
    "pencil",
    &[
        Shape::path(
            "M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z",
        ),
        Shape::path("m15 5 4 4"),
    ],
);

/// Lucide `trash-2`.
pub const TRASH_2: IconData = IconData::new(
    "trash-2",
    &[
        Shape::path("M3 6h18"),
        Shape::path("M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"),
        Shape::path("M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"),
        Shape::line(10.0, 11.0, 10.0, 17.0),
        Shape::line(14.0, 11.0, 14.0, 17.0),
    ],
);

/// Lucide `copy`.
pub const COPY: IconData = IconData::new(
    "copy",
    &[
        Shape::rect(8.0, 8.0, 14.0, 14.0, 2.0),
        Shape::path("M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"),
    ],
);

/// Lucide `save`.
pub const SAVE: IconData = IconData::new(
    "save",
    &[
        Shape::path(
            "M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z",
        ),
        Shape::path("M17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7"),
        Shape::path("M7 3v4a1 1 0 0 0 1 1h7"),
    ],
);

/// Lucide `download`.
pub const DOWNLOAD: IconData = IconData::new(
    "download",
    &[
        Shape::path("M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"),
        Shape::polyline("7 10 12 15 17 10"),
        Shape::line(12.0, 15.0, 12.0, 3.0),
    ],
);

/// Lucide `upload`.
pub const UPLOAD: IconData = IconData::new(
    "upload",
    &[
        Shape::path("M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"),
        Shape::polyline("17 8 12 3 7 8"),
        Shape::line(12.0, 3.0, 12.0, 15.0),
    ],
);

/// Lucide `rotate-cw`.
pub const ROTATE_CW: IconData = IconData::new(
    "rotate-cw",
    &[
        Shape::path("M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"),
        Shape::path("M21 3v5h-5"),
    ],
);

/// Lucide `share-2`.
pub const SHARE_2: IconData = IconData::new(
    "share-2",
    &[
        Shape::circle(18.0, 5.0, 3.0),
        Shape::circle(6.0, 12.0, 3.0),
        Shape::circle(18.0, 19.0, 3.0),
        Shape::line(8.59, 13.51, 15.42, 17.49),
        Shape::line(15.41, 6.51, 8.59, 10.49),
    ],
);

/// Lucide `link`.
pub const LINK: IconData = IconData::new(
    "link",
    &[
        Shape::path("M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"),
        Shape::path("M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"),
    ],
);

/// Lucide `filter`.
pub const FILTER: IconData = IconData::new(
    "filter",
    &[Shape::polygon(
        "22 3 2 3 10 12.46 10 19 14 21 14 12.46 22 3",
    )],
);
