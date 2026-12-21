//! Portfolio content for VJ Scut.
//!
//! Everything the page shows lives here as plain data, so the `.rsx`
//! component only renders it and the native tests can verify the links
//! and credits without a browser.

/// Canonical Spotify artist page for VJ Scut.
pub const SPOTIFY_URL: &str = "https://open.spotify.com/artist/4D6XiqkrVUXPN6aZKItmm1";
/// Spotify artist page for JaeBae.
pub const JAE_BAE_SPOTIFY_URL: &str = "https://open.spotify.com/artist/6rX19nMdg5l33dfSFK62KN";
/// YouTube channel for tspyummy.
pub const TSPYUMMY_YOUTUBE_URL: &str = "https://www.youtube.com/@tspyummy";

/// One selected-work credit card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Credit {
    /// Artist or channel name.
    pub name: &'static str,
    /// Short role line shown under the name.
    pub role: &'static str,
    /// Platform the link opens (`spotify` or `youtube`, used by the filter).
    pub platform: &'static str,
    /// Human-readable platform label.
    pub platform_label: &'static str,
    /// Outbound link.
    pub url: &'static str,
    /// Optional extra stat chip, kept exactly as supplied.
    pub stat: Option<&'static str>,
}

/// Selected work: artists VJ Scut has worked for, plus his own page.
pub const CREDITS: &[Credit] = &[
    Credit {
        name: "JaeBae",
        role: "Mixing and mastering credit",
        platform: "spotify",
        platform_label: "Spotify",
        url: JAE_BAE_SPOTIFY_URL,
        stat: Some("149~"),
    },
    Credit {
        name: "tspyummy",
        role: "Mixing and mastering credit",
        platform: "youtube",
        platform_label: "YouTube",
        url: TSPYUMMY_YOUTUBE_URL,
        stat: None,
    },
    Credit {
        name: "VJ Scut",
        role: "Own artist page",
        platform: "spotify",
        platform_label: "Spotify",
        url: SPOTIFY_URL,
        stat: None,
    },
];

/// One service card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Service {
    /// Service name.
    pub title: &'static str,
    /// One-sentence description.
    pub text: &'static str,
}

/// What VJ Scut offers now: audio engineering only, no production.
pub const SERVICES: &[Service] = &[
    Service {
        title: "Mixing",
        text: "Balance, space and punch for every stem, so the vocal sits on top and the low end hits clean.",
    },
    Service {
        title: "Mastering",
        text: "Loud, clear and streaming-ready masters that translate from phone speakers to club systems.",
    },
    Service {
        title: "Audio engineering",
        text: "A producer ear with an engineer mindset: detail, translation and a final sound that holds together everywhere.",
    },
];

/// Credits visible for a filter value (`all`, `spotify` or `youtube`).
pub fn credits_for(filter: &str) -> Vec<&'static Credit> {
    CREDITS
        .iter()
        .filter(|credit| filter == "all" || credit.platform == filter)
        .collect()
}

/// Stable anchor id for a credit, via the runtime `slugify` helper.
pub fn credit_id(credit: &Credit) -> String {
    rediv_sdk::prelude::slugify(credit.name)
}
