//! The shipped icon set, grouped by category.
//!
//! Every icon is a constant such as [`CHECK`] or [`ARROW_RIGHT`]. [`ALL`]
//! lists the whole set for pickers and galleries, and [`by_name`] resolves a
//! Lucide name at runtime. This is a curated subset of Lucide, not the full
//! catalogue: add an icon by defining its shapes in the matching category
//! file and adding it to [`ALL`].

pub mod actions;
pub mod arrows;
pub mod interface;
pub mod status;

pub use actions::*;
pub use arrows::*;
pub use interface::*;
pub use status::*;

use crate::icon::IconData;

/// Every icon this crate ships, in category order.
pub const ALL: &[IconData] = &[
    // Arrows and chevrons.
    ARROW_RIGHT,
    ARROW_LEFT,
    ARROW_UP,
    ARROW_DOWN,
    CHEVRON_RIGHT,
    CHEVRON_LEFT,
    CHEVRON_UP,
    CHEVRON_DOWN,
    EXTERNAL_LINK,
    LOG_IN,
    LOG_OUT,
    // Actions.
    PLUS,
    MINUS,
    X,
    CHECK,
    SEARCH,
    MENU,
    SLIDERS_HORIZONTAL,
    PENCIL,
    TRASH_2,
    COPY,
    SAVE,
    DOWNLOAD,
    UPLOAD,
    ROTATE_CW,
    SHARE_2,
    LINK,
    FILTER,
    // Interface objects.
    HOME,
    USER,
    HEART,
    STAR,
    BELL,
    CALENDAR,
    CLOCK,
    EYE,
    EYE_OFF,
    SUN,
    MOON,
    MONITOR,
    SMARTPHONE,
    MAIL,
    MESSAGE_CIRCLE,
    GLOBE,
    PLAY,
    PAUSE,
    MUSIC,
    IMAGE,
    // Status, files and security.
    INFO,
    CIRCLE_ALERT,
    TRIANGLE_ALERT,
    CIRCLE_CHECK,
    FILE,
    FOLDER,
    CODE,
    TERMINAL,
    LOCK,
    SHIELD,
    ZAP,
];

/// Look an icon up by its Lucide name.
///
/// Matching is forgiving about the separators people actually type:
/// `"arrow-right"`, `"arrow_right"`, `"Arrow Right"` and `"ARROW-RIGHT"` all
/// resolve. A few pre-rename Lucide names are accepted as aliases
/// (`alert-circle`, `check-circle`, `edit`, `trash`). Anything else returns
/// `None`.
pub fn by_name(name: &str) -> Option<IconData> {
    let normalized: String = name
        .trim()
        .chars()
        .map(|ch| match ch {
            '_' | ' ' => '-',
            other => other.to_ascii_lowercase(),
        })
        .collect();
    let canonical = match normalized.as_str() {
        "alert-circle" => "circle-alert",
        "alert-triangle" => "triangle-alert",
        "check-circle" => "circle-check",
        "edit" => "pencil",
        "trash" => "trash-2",
        other => other,
    };
    ALL.iter().copied().find(|icon| icon.name() == canonical)
}
