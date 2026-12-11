//! The library: folder scans, probing sizes and durations, the index cached
//! between runs, and video posters. Blocking work: callers run it on
//! `blocking` threads and hand the results back to the engine thread.

use std::{
    collections::HashMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
    time::UNIX_EPOCH,
};

use crate::model::{Kind, Media, media_id};

const IMAGES: &[&str] = &[
    "jpg", "jpeg", "png", "webp", "heic", "heif", "avif", "bmp", "tif", "tiff",
];
const VIDEOS: &[&str] = &["mp4", "mov", "m4v", "mkv", "webm", "avi"];

/// What a file is by its name, if it is media at all.
pub fn kind_of(path: &Path) -> Option<Kind> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    if ext == "gif" {
        Some(Kind::Animated)
    } else if IMAGES.contains(&ext.as_str()) {
        Some(Kind::Image)
    } else if VIDEOS.contains(&ext.as_str()) {
        Some(Kind::Video)
    } else {
        None
    }
}

/// The index of files already probed, by path.
pub type Index = HashMap<String, Media>;

pub fn load_index(path: &Path) -> Index {
    fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice::<Vec<Media>>(&b).ok())
        .map(|v| v.into_iter().map(|m| (m.path.clone(), m)).collect())
        .unwrap_or_default()
}

pub fn save_index(path: &Path, media: &[Media]) {
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(bytes) = serde_json::to_vec(media) {
        let _ = fs::write(path, bytes);
    }
}

/// Every media file under the roots, probed or taken from the index when it
/// has not changed since.
pub fn scan(roots: &[String], index: &Index) -> Vec<Media> {
    let mut out = Vec::new();
    for root in roots {
        walk(Path::new(root), root, index, &mut out);
    }
    out
}

fn walk(dir: &Path, root: &str, index: &Index, out: &mut Vec<Media>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with('.'))
        {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            if path
                .extension()
                .is_some_and(|e| e == "app" || e == "photoslibrary")
            {
                continue;
            }
            walk(&path, root, index, out);
            continue;
        }
        let Some(kind) = kind_of(&path) else { continue };
        let path_str = path.to_string_lossy().into_owned();
        let mtime = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_secs());
        if let Some(known) = index.get(&path_str)
            && known.mtime == mtime
            && known.size == meta.len()
        {
            out.push(Media {
                root: root.to_owned(),
                ..known.clone()
            });
            continue;
        }
        let mut m = Media {
            id: media_id(&path_str),
            name: path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            path: path_str,
            kind,
            size: meta.len(),
            mtime,
            root: root.to_owned(),
            ..Media::default()
        };
        probe(&mut m);
        out.push(m);
    }
}

/// Finds the size (as shown, its EXIF turn applied) and a video's duration.
pub fn probe(m: &mut Media) {
    let path = Path::new(&m.path);
    match m.kind {
        Kind::Image | Kind::Animated => {
            if let Ok(size) = imagesize::size(path) {
                (m.w, m.h) = (size.width as u32, size.height as u32);
                if jpeg_orientation(path).is_some_and(|o| (5..=8).contains(&o)) {
                    (m.w, m.h) = (m.h, m.w);
                }
            }
        }
        Kind::Video => {
            if let Some((w, h, d)) = ffprobe(path) {
                (m.w, m.h, m.duration) = (w, h, d);
            }
        }
    }
}

/// A JPEG's EXIF orientation (1 to 8).
fn jpeg_orientation(path: &Path) -> Option<u16> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    if ext != "jpg" && ext != "jpeg" {
        return None;
    }
    let mut head = vec![0u8; 64 * 1024];
    let n = fs::File::open(path).ok()?.read(&mut head).ok()?;
    let b = &head[..n];
    let mut i = 2;
    while i + 4 <= b.len() && b[i] == 0xFF {
        let marker = b[i + 1];
        let len = u16::from_be_bytes([b[i + 2], b[i + 3]]) as usize;
        if marker == 0xE1 && b.get(i + 4..i + 10) == Some(b"Exif\0\0") {
            let t = &b[i + 10..(i + 2 + len).min(b.len())];
            let le = t.get(..2)? == b"II";
            let u16_at = |o: usize| {
                t.get(o..o + 2).map(|s| {
                    if le {
                        u16::from_le_bytes([s[0], s[1]])
                    } else {
                        u16::from_be_bytes([s[0], s[1]])
                    }
                })
            };
            let u32_at = |o: usize| {
                t.get(o..o + 4).map(|s| {
                    let a = [s[0], s[1], s[2], s[3]];
                    if le {
                        u32::from_le_bytes(a)
                    } else {
                        u32::from_be_bytes(a)
                    }
                })
            };
            let ifd = u32_at(4)? as usize;
            let count = u16_at(ifd)? as usize;
            for k in 0..count {
                let e = ifd + 2 + k * 12;
                if u16_at(e)? == 0x0112 {
                    return u16_at(e + 8);
                }
            }
            return None;
        }
        if marker == 0xDA {
            break;
        }
        i += 2 + len;
    }
    None
}

/// Whether FFmpeg is installed, for posters and sizes of videos.
pub fn has_ffmpeg() -> bool {
    tool("ffmpeg").is_some()
}

fn tool(name: &str) -> Option<PathBuf> {
    ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"]
        .iter()
        .map(|d| Path::new(d).join(name))
        .find(|p| p.exists())
}

/// A video's width, height (turned as it shows) and duration, from ffprobe.
fn ffprobe(path: &Path) -> Option<(u32, u32, f32)> {
    let out = Command::new(tool("ffprobe")?)
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height:stream_side_data=rotation:format=duration",
            "-of",
            "json",
        ])
        .arg(path)
        .output()
        .ok()?;
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).ok()?;
    let s = v.get("streams")?.get(0)?;
    let (mut w, mut h) = (
        s.get("width")?.as_u64()? as u32,
        s.get("height")?.as_u64()? as u32,
    );
    let turned = s
        .get("side_data_list")
        .and_then(|l| l.as_array())
        .into_iter()
        .flatten()
        .filter_map(|d| d.get("rotation").and_then(|r| r.as_f64()))
        .any(|r| (r.abs() - 90.0).abs() < 1.0);
    if turned {
        (w, h) = (h, w);
    }
    let d = v
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|d| d.as_str())
        .and_then(|d| d.parse().ok())
        .unwrap_or(0.0);
    Some((w, h, d))
}

/// Makes a JPEG poster of a video in `dir`, if FFmpeg is installed, and
/// returns its path.
pub fn make_poster(video: &Path, dir: &Path, id: &str) -> Option<PathBuf> {
    let out = dir.join(format!("{id}.jpg"));
    if out.exists() {
        return Some(out);
    }
    fs::create_dir_all(dir).ok()?;
    let tmp = dir.join(format!("{id}.tmp.jpg"));
    let ok = Command::new(tool("ffmpeg")?)
        .args(["-v", "error", "-y", "-ss", "0.5", "-i"])
        .arg(video)
        .args([
            "-frames:v",
            "1",
            "-vf",
            "scale='min(640,iw)':-2",
            "-q:v",
            "4",
        ])
        .arg(&tmp)
        .status()
        .ok()?
        .success();
    if !ok || !tmp.exists() {
        // Very short clips have no frame at 0.5 s: take the first.
        let ok = Command::new(tool("ffmpeg")?)
            .args(["-v", "error", "-y", "-i"])
            .arg(video)
            .args([
                "-frames:v",
                "1",
                "-vf",
                "scale='min(640,iw)':-2",
                "-q:v",
                "4",
            ])
            .arg(&tmp)
            .status()
            .ok()?
            .success();
        if !ok {
            return None;
        }
    }
    fs::rename(&tmp, &out).ok()?;
    Some(out)
}

/// Formats seconds as `m:ss`.
pub fn duration_label(secs: f32) -> String {
    let s = secs.round() as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_by_extension() {
        assert_eq!(kind_of(Path::new("a/B.JPG")), Some(Kind::Image));
        assert_eq!(kind_of(Path::new("a/b.mov")), Some(Kind::Video));
        assert_eq!(kind_of(Path::new("a/b.gif")), Some(Kind::Animated));
        assert_eq!(kind_of(Path::new("a/b.txt")), None);
    }

    #[test]
    fn durations() {
        assert_eq!(duration_label(8.2), "0:08");
        assert_eq!(duration_label(3725.0), "1:02:05");
    }
}
