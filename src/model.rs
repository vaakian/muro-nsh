//! Media, walls, placements and settings, and the JSON store they are saved
//! in. Plain Rust: nothing here knows NSH, so `cargo test` covers it.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::arrange::Rect;

/// What a media file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Kind {
    #[default]
    Image,
    Video,
    /// An animated GIF: a picture that moves, without sound.
    Animated,
}

impl Kind {
    /// Whether it plays.
    pub fn moves(self) -> bool {
        matches!(self, Kind::Video | Kind::Animated)
    }
}

/// One file of the library.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Media {
    pub id: String,
    pub path: String,
    pub name: String,
    pub kind: Kind,
    pub size: u64,
    /// Seconds since the epoch.
    pub mtime: u64,
    #[serde(default)]
    pub w: u32,
    #[serde(default)]
    pub h: u32,
    /// Seconds; 0 while unknown or for pictures.
    #[serde(default)]
    pub duration: f32,
    /// The library folder it was found in.
    pub root: String,
}

impl Media {
    /// The width over the height, kept between 0.2 and 5; a guess while unknown.
    pub fn aspect(&self) -> f32 {
        if self.w == 0 || self.h == 0 {
            return if self.kind == Kind::Video {
                16.0 / 9.0
            } else {
                1.0
            };
        }
        (self.w as f32 / self.h as f32).clamp(0.2, 5.0)
    }

    /// The file's URL for image and video elements.
    pub fn url(&self) -> String {
        file_url(Path::new(&self.path))
    }
}

/// A `file:` URL of `path`, with what needs escaping escaped.
pub fn file_url(path: &Path) -> String {
    let mut out = String::from("file://");
    for b in path.to_string_lossy().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// The path of a `file:` URL.
pub fn url_path(url: &str) -> Option<PathBuf> {
    let rest = url.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let bytes = rest.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(b) = u8::from_str_radix(hex, 16) {
                out.push(b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    Some(PathBuf::from(String::from_utf8_lossy(&out).into_owned()))
}

/// Names a file by its path.
pub fn media_id(path: &str) -> String {
    let digest = sha1_smol::Sha1::from(path).digest().bytes();
    digest[..8].iter().map(|b| format!("{b:02x}")).collect()
}

/// How an item on a wall is framed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Frame {
    #[default]
    Plain,
    Rounded,
    Polaroid,
    Circle,
    Float,
}

impl Frame {
    /// The frames, in menu order.
    pub const ALL: [Frame; 5] = [
        Frame::Plain,
        Frame::Rounded,
        Frame::Polaroid,
        Frame::Circle,
        Frame::Float,
    ];

    /// Its name in English, the key of its translations.
    pub fn english(self) -> &'static str {
        match self {
            Frame::Plain => "Plain",
            Frame::Rounded => "Rounded",
            Frame::Polaroid => "Polaroid",
            Frame::Circle => "Circle",
            Frame::Float => "Floating",
        }
    }

    /// Its name in the app's language.
    pub fn name(self) -> String {
        crate::i18n::tr(self.english())
    }
}

/// The polaroid's margin at the sides and top, and its strip at the bottom,
/// as fractions of the item's width.
pub const POLAROID_PAD: f32 = 0.05;
pub const POLAROID_BOTTOM: f32 = 0.17;

/// Whether an item that moves plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Playback {
    /// As the settings say.
    #[default]
    Default,
    On,
    Off,
}

/// Where a wall's item sits, in canvas units: its box before it turns about
/// its center by `rot` degrees clockwise.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Placement {
    /// Tells apart the items of a wall, the same media perhaps twice.
    pub uid: String,
    pub media_id: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub z: i32,
    #[serde(default)]
    pub rot: f32,
    #[serde(default)]
    pub flip: bool,
    #[serde(default)]
    pub frame: Frame,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub play: Playback,
}

impl Placement {
    /// The item's proportions in its frame: its height is `w / aspect + w * extra`.
    pub fn shape(&self, media: Option<&Media>) -> (f32, f32) {
        let a = media.map_or(1.0, Media::aspect);
        match self.frame {
            Frame::Circle => (1.0, 0.0),
            Frame::Polaroid => (
                a / (1.0 - 2.0 * POLAROID_PAD),
                POLAROID_PAD + POLAROID_BOTTOM,
            ),
            _ => (a, 0.0),
        }
    }

    pub fn height(&self, media: Option<&Media>) -> f32 {
        let (a, e) = self.shape(media);
        self.w / a + self.w * e
    }

    pub fn rect(&self, media: Option<&Media>) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.height(media),
            rot: self.rot,
        }
    }

    /// Sets the width that gives the height `h`.
    pub fn width_for_height(&self, media: Option<&Media>, h: f32) -> f32 {
        let (a, e) = self.shape(media);
        h / (1.0 / a + e)
    }
}

/// Where a wall is looked at from: a canvas point `p` shows at `p * zoom + t`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub tx: f32,
    pub ty: f32,
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            tx: 0.0,
            ty: 0.0,
            zoom: 0.5,
        }
    }
}

impl Camera {
    pub const MIN_ZOOM: f32 = 0.05;
    pub const MAX_ZOOM: f32 = 8.0;

    pub fn to_screen(&self, x: f32, y: f32) -> (f32, f32) {
        (x * self.zoom + self.tx, y * self.zoom + self.ty)
    }

    pub fn to_world(&self, x: f32, y: f32) -> (f32, f32) {
        ((x - self.tx) / self.zoom, (y - self.ty) / self.zoom)
    }

    /// Zooms by `factor` keeping the screen point `(sx, sy)` where it is.
    pub fn zoom_about(&mut self, factor: f32, sx: f32, sy: f32) {
        let (wx, wy) = self.to_world(sx, sy);
        self.zoom = (self.zoom * factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        self.tx = sx - wx * self.zoom;
        self.ty = sy - wy * self.zoom;
    }

    /// The camera that shows `bounds` whole in a `w` × `h` view with a margin.
    pub fn fit(bounds: Rect, w: f32, h: f32, margin: f32) -> Camera {
        if bounds.w <= 0.0 || bounds.h <= 0.0 || w <= 0.0 || h <= 0.0 {
            return Camera::default();
        }
        let zoom = ((w - 2.0 * margin).max(40.0) / bounds.w)
            .min((h - 2.0 * margin).max(40.0) / bounds.h)
            .clamp(Self::MIN_ZOOM, 2.0);
        let (cx, cy) = bounds.center();
        Camera {
            zoom,
            tx: w / 2.0 - cx * zoom,
            ty: h / 2.0 - cy * zoom,
        }
    }
}

/// A wall.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Board {
    pub id: String,
    pub name: String,
    pub items: Vec<Placement>,
    #[serde(default)]
    pub camera: Camera,
}

/// When names show over items.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NameMode {
    #[default]
    Off,
    Hover,
    Always,
}

impl NameMode {
    pub const ALL: [NameMode; 3] = [NameMode::Off, NameMode::Hover, NameMode::Always];

    /// Its name in English, the key of its translations.
    pub fn english(self) -> &'static str {
        match self {
            NameMode::Off => "Off",
            NameMode::Hover => "On Hover",
            NameMode::Always => "Always",
        }
    }

    /// Its name in the app's language.
    pub fn name(self) -> String {
        crate::i18n::tr(self.english())
    }
}

/// Light, dark, or the system's appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Look {
    #[default]
    System,
    Light,
    Dark,
}

impl Look {
    pub const ALL: [Look; 3] = [Look::System, Look::Light, Look::Dark];

    /// Its name in English, the key of its translations.
    pub fn english(self) -> &'static str {
        match self {
            Look::System => "System",
            Look::Light => "Light",
            Look::Dark => "Dark",
        }
    }

    /// Its name in the app's language.
    pub fn name(self) -> String {
        crate::i18n::tr(self.english())
    }
}

/// The app's settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub names: NameMode,
    pub frame: Frame,
    pub snap: bool,
    /// Dots on the wall, every 40 units.
    pub grid: bool,
    pub wall_videos: bool,
    pub sidebar: bool,
    pub drawer: bool,
    pub slideshow_secs: f32,
    pub look: Look,
    pub language: crate::i18n::LangPref,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            names: NameMode::Hover,
            frame: Frame::Plain,
            snap: true,
            grid: true,
            wall_videos: true,
            sidebar: true,
            drawer: true,
            slideshow_secs: 4.0,
            look: Look::System,
            language: crate::i18n::LangPref::System,
        }
    }
}

/// What is saved between runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Store {
    pub roots: Vec<String>,
    pub boards: Vec<Board>,
    pub current: String,
    pub favorites: Vec<String>,
    pub settings: Settings,
    pub next_id: u64,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            roots: Vec::new(),
            boards: vec![Board {
                id: "b1".into(),
                name: "My Wall".into(),
                ..Board::default()
            }],
            current: "b1".into(),
            favorites: Vec::new(),
            settings: Settings::default(),
            next_id: 2,
        }
    }
}

impl Store {
    /// A fresh id, with `prefix`.
    pub fn new_id(&mut self, prefix: &str) -> String {
        self.next_id += 1;
        format!("{prefix}{}", self.next_id)
    }

    pub fn board(&self) -> Option<&Board> {
        self.boards
            .iter()
            .find(|b| b.id == self.current)
            .or(self.boards.first())
    }

    pub fn board_mut(&mut self) -> Option<&mut Board> {
        let current = self.current.clone();
        let at =
            self.boards
                .iter()
                .position(|b| b.id == current)
                .or(if self.boards.is_empty() {
                    None
                } else {
                    Some(0)
                })?;
        self.boards.get_mut(at)
    }

    pub fn load(path: &Path) -> Store {
        let mut store: Store = std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        if store.boards.is_empty() {
            store.boards = Store::default().boards;
        }
        if store.board().is_some_and(|b| b.id != store.current) {
            store.current = store.boards[0].id.clone();
        }
        store
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(
            &tmp,
            serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?,
        )?;
        std::fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_urls_round_trip() {
        let p = Path::new("/Users/a/My Photos/日本 #1.jpg");
        let url = file_url(p);
        assert!(url.starts_with("file:///Users/a/My%20Photos/"));
        assert_eq!(url_path(&url).unwrap(), p);
    }

    #[test]
    fn polaroid_is_taller_than_plain() {
        let m = Media {
            w: 400,
            h: 300,
            ..Media::default()
        };
        let mut p = Placement {
            w: 400.0,
            ..Placement::default()
        };
        assert_eq!(p.height(Some(&m)), 300.0);
        p.frame = Frame::Polaroid;
        assert!(p.height(Some(&m)) > 300.0);
        let w = p.width_for_height(Some(&m), p.height(Some(&m)));
        assert!((w - 400.0).abs() < 0.01);
    }

    #[test]
    fn zoom_keeps_the_point_under_the_pointer() {
        let mut cam = Camera {
            tx: 10.0,
            ty: 20.0,
            zoom: 1.0,
        };
        let before = cam.to_world(300.0, 200.0);
        cam.zoom_about(2.0, 300.0, 200.0);
        let after = cam.to_world(300.0, 200.0);
        assert!((before.0 - after.0).abs() < 0.001 && (before.1 - after.1).abs() < 0.001);
    }

    #[test]
    fn store_round_trips() {
        let dir = std::env::temp_dir().join(format!("muro-test-{}", std::process::id()));
        let path = dir.join("store.json");
        let mut s = Store::default();
        s.roots.push("/tmp".into());
        s.save(&path).unwrap();
        assert_eq!(Store::load(&path), s);
        let _ = std::fs::remove_dir_all(dir);
    }
}
