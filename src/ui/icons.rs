//! The app's icons: one family of line glyphs on a 24 × 24 grid, stroked
//! with `currentColor` so they take the text color they sit in. Drawn in the
//! style of Lucide (ISC license).

/// An icon of the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    Sidebar,
    Library,
    Plus,
    Close,
    Search,
    Wall,
    All,
    Photo,
    Film,
    Heart,
    HeartFilled,
    Folder,
    FolderPlus,
    Refresh,
    Undo,
    Redo,
    Wand,
    ZoomIn,
    ZoomOut,
    Fit,
    Front,
    Back,
    Rotate,
    Flip,
    Frame,
    Lock,
    Unlock,
    Duplicate,
    Expand,
    Trash,
    Play,
    Pause,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    Check,
    More,
    Present,
    Sort,
    Grid,
    Shuffle,
    Name,
    /// Settings in general.
    Gear,
    /// A pop-up button's mark.
    UpDown,
    /// About an item.
    Info,
    /// The app itself, as on its tile.
    Logo,
}

impl Icon {
    /// The glyph's SVG markup.
    pub fn markup(self) -> &'static str {
        macro_rules! svg {
            ($($body:literal)*) => {
                concat!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">"#,
                    $($body,)*
                    "</svg>"
                )
            };
        }
        match self {
            Icon::Sidebar => {
                svg!(r#"<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M9 4v16"/>"#)
            }
            Icon::Library => {
                svg!(r#"<rect x="3" y="4" width="18" height="16" rx="3"/><path d="M15 4v16"/>"#)
            }
            Icon::Plus => svg!(r#"<path d="M12 5v14M5 12h14"/>"#),
            Icon::Close => svg!(r#"<path d="M6 6l12 12M18 6L6 18"/>"#),
            Icon::Search => svg!(r#"<circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/>"#),
            Icon::Wall => svg!(r#"<path d="M12 3l9 5-9 5-9-5z"/><path d="M3 13l9 5 9-5"/>"#),
            Icon::All => svg!(
                r#"<rect x="8" y="8" width="13" height="13" rx="2"/><path d="M4 16V5a2 2 0 0 1 2-2h11"/>"#
            ),
            Icon::Photo => svg!(
                r#"<rect x="3" y="3" width="18" height="18" rx="3"/><circle cx="9" cy="9" r="2"/><path d="M21 15l-5-5L5 21"/>"#
            ),
            Icon::Film => svg!(
                r#"<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M7 3v18M17 3v18M3 8h4M3 16h4M17 8h4M17 16h4M3 12h18"/>"#
            ),
            Icon::Heart => svg!(
                r#"<path d="M19 14c1.5-1.5 3-3.2 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.8 0-3 .5-4.5 2-1.5-1.5-2.7-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4 3 5.5l7 7z"/>"#
            ),
            Icon::HeartFilled => svg!(
                r#"<path fill="currentColor" d="M19 14c1.5-1.5 3-3.2 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.8 0-3 .5-4.5 2-1.5-1.5-2.7-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4 3 5.5l7 7z"/>"#
            ),
            Icon::Folder => svg!(
                r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.7-.9l-.8-1.2A2 2 0 0 0 7.9 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2z"/>"#
            ),
            Icon::FolderPlus => svg!(
                r#"<path d="M12 10v6M9 13h6"/><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.7-.9l-.8-1.2A2 2 0 0 0 7.9 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2z"/>"#
            ),
            Icon::Refresh => svg!(
                r#"<path d="M21 12a9 9 0 0 1-15.5 6.2L3 16"/><path d="M3 21v-5h5"/><path d="M3 12a9 9 0 0 1 15.5-6.2L21 8"/><path d="M21 3v5h-5"/>"#
            ),
            Icon::Undo => {
                svg!(r#"<path d="M9 14L4 9l5-5"/><path d="M4 9h10.5a5.5 5.5 0 0 1 0 11H11"/>"#)
            }
            Icon::Redo => {
                svg!(r#"<path d="M15 14l5-5-5-5"/><path d="M20 9H9.5a5.5 5.5 0 0 0 0 11H13"/>"#)
            }
            Icon::Wand => svg!(
                r#"<path d="M15 4V2M15 16v-2M8 9h2M20 9h2M17.8 11.8L19 13M17.8 6.2L19 5M3 21l9-9M12.2 6.2L11 5"/>"#
            ),
            Icon::ZoomIn => {
                svg!(r#"<circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4M11 8v6M8 11h6"/>"#)
            }
            Icon::ZoomOut => {
                svg!(r#"<circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4M8 11h6"/>"#)
            }
            Icon::Fit => svg!(
                r#"<path d="M3 8V5a2 2 0 0 1 2-2h3M16 3h3a2 2 0 0 1 2 2v3M21 16v3a2 2 0 0 1-2 2h-3M8 21H5a2 2 0 0 1-2-2v-3"/><rect x="8" y="8" width="8" height="8" rx="1"/>"#
            ),
            Icon::Front => svg!(
                r#"<rect x="3" y="3" width="11" height="11" rx="2"/><path d="M14 10h5a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2h-7a2 2 0 0 1-2-2v-5" stroke-dasharray="2 2.5"/>"#
            ),
            Icon::Back => svg!(
                r#"<rect x="10" y="10" width="11" height="11" rx="2"/><path d="M14 10V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v7a2 2 0 0 0 2 2h5" stroke-dasharray="2 2.5"/>"#
            ),
            Icon::Rotate => svg!(
                r#"<path d="M21 12a9 9 0 1 1-9-9c2.5 0 4.8 1 6.5 2.7L21 8"/><path d="M21 3v5h-5"/>"#
            ),
            Icon::Flip => {
                svg!(r#"<path d="M12 3v18"/><path d="M8 7l-5 10h5z"/><path d="M16 7l5 10h-5z"/>"#)
            }
            Icon::Frame => svg!(
                r#"<rect x="3" y="3" width="18" height="18" rx="2"/><rect x="7" y="7" width="10" height="10" rx="1"/>"#
            ),
            Icon::Lock => svg!(
                r#"<rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>"#
            ),
            Icon::Unlock => svg!(
                r#"<rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 7.8-1.2"/>"#
            ),
            Icon::Duplicate => svg!(
                r#"<rect x="8" y="8" width="13" height="13" rx="2"/><path d="M4 16a2 2 0 0 1-1-1.7V5a2 2 0 0 1 2-2h9.3A2 2 0 0 1 16 4"/>"#
            ),
            Icon::Expand => svg!(r#"<path d="M15 3h6v6M9 21H3v-6M21 3l-7 7M3 21l7-7"/>"#),
            Icon::Trash => svg!(
                r#"<path d="M3 6h18M8 6V4a1 1 0 0 1 1-1h6a1 1 0 0 1 1 1v2M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/>"#
            ),
            Icon::Play => svg!(
                r#"<path fill="currentColor" d="M7 4.5v15a1 1 0 0 0 1.5.9l12-7.5a1 1 0 0 0 0-1.8l-12-7.5A1 1 0 0 0 7 4.5z"/>"#
            ),
            Icon::Pause => svg!(
                r#"<rect fill="currentColor" x="6" y="4" width="4" height="16" rx="1"/><rect fill="currentColor" x="14" y="4" width="4" height="16" rx="1"/>"#
            ),
            Icon::ChevronLeft => svg!(r#"<path d="M15 18l-6-6 6-6"/>"#),
            Icon::ChevronRight => svg!(r#"<path d="M9 18l6-6-6-6"/>"#),
            Icon::ChevronDown => svg!(r#"<path d="M6 9l6 6 6-6"/>"#),
            Icon::Check => svg!(r#"<path d="M20 6L9 17l-5-5"/>"#),
            Icon::More => svg!(
                r#"<circle fill="currentColor" cx="5" cy="12" r="1.2"/><circle fill="currentColor" cx="12" cy="12" r="1.2"/><circle fill="currentColor" cx="19" cy="12" r="1.2"/>"#
            ),
            Icon::Present => svg!(
                r#"<rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21l4-4 4 4M10 8l4 2-4 2z"/>"#
            ),
            Icon::Gear => svg!(
                r#"<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/>"#
            ),
            Icon::Info => svg!(r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>"#),
            Icon::Logo => svg!(
                r#"<rect x="3" y="3" width="8" height="11" rx="2"/><rect x="13" y="3" width="8" height="7" rx="2"/><rect x="3" y="16" width="8" height="5" rx="2"/><rect x="13" y="12" width="8" height="9" rx="2"/>"#
            ),
            Icon::UpDown => svg!(r#"<path d="M8 9l4-4 4 4M8 15l4 4 4-4"/>"#),
            Icon::Sort => svg!(r#"<path d="M3 6h18M6 12h12M10 18h4"/>"#),
            Icon::Grid => svg!(
                r#"<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>"#
            ),
            Icon::Shuffle => svg!(
                r#"<path d="M2 18h1.4c1.3 0 2.5-.6 3.3-1.7l6.1-8.6c.7-1.1 2-1.7 3.3-1.7H22"/><path d="M18 2l4 4-4 4M2 6h1.9c1.5 0 2.9.9 3.6 2.2M22 18h-5.9c-1.3 0-2.6-.7-3.3-1.8l-.5-.8M18 14l4 4-4 4"/>"#
            ),
            Icon::Name => svg!(r#"<path d="M4 7V5h16v2M9 19h6M12 5v14"/>"#),
        }
    }
}
