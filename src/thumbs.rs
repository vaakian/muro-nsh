//! Thumbnails on disk: a JPEG at most `SIZE` points on its long side and the
//! picture's average color, made by the system's tools (`sips` reads what
//! ImageIO reads: HEIC, WebP, RAW…; `qlmanage` makes posters of videos when
//! FFmpeg is not installed).

use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use crate::{
    library,
    model::{Kind, Media},
};

/// The long side of a thumbnail, in pixels.
pub const SIZE: u32 = 512;

/// A thumbnail made: where it is, and the picture's average color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    /// Hue (0–360), saturation and lightness (0–1).
    pub fn hsl(self) -> (f32, f32, f32) {
        let (r, g, b) = (
            self.0 as f32 / 255.0,
            self.1 as f32 / 255.0,
            self.2 as f32 / 255.0,
        );
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        let d = max - min;
        if d < 1e-6 {
            return (0.0, 0.0, l);
        }
        let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-6);
        let h = if max == r {
            60.0 * ((g - b) / d).rem_euclid(6.0)
        } else if max == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        (h, s.min(1.0), l)
    }

    /// A key that orders colors as a rainbow, grays last from light to dark.
    pub fn order_key(self) -> (u8, i32, i32) {
        let (h, s, l) = self.hsl();
        if s < 0.12 {
            (1, (-l * 1000.0) as i32, 0)
        } else {
            (0, (h * 10.0) as i32, (-l * 1000.0) as i32)
        }
    }
}

/// The thumbnail of `m` in `dir`, made if missing or older than the file.
pub fn make(m: &Media, dir: &Path) -> Option<(PathBuf, Rgb)> {
    let out = dir.join(format!("{}.jpg", m.id));
    let color_file = dir.join(format!("{}.rgb", m.id));
    if fresh(&out, m.mtime)
        && let Some(c) = read_color(&color_file)
    {
        return Some((out, c));
    }
    fs::create_dir_all(dir).ok()?;
    let src = Path::new(&m.path);
    let tmp = dir.join(format!("{}.tmp.jpg", m.id));
    let made = match m.kind {
        Kind::Video => video_frame(src, dir, &m.id).and_then(|f| shrink(&f, &tmp)),
        _ => shrink(src, &tmp),
    };
    made?;
    fs::rename(&tmp, &out).ok()?;
    let color = average(&out, dir, &m.id).unwrap_or_default();
    let _ = fs::write(&color_file, [color.0, color.1, color.2]);
    Some((out, color))
}

/// Whether `path` exists and was written after `mtime` (seconds).
fn fresh(path: &Path, mtime: u64) -> bool {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .is_some_and(|t| t.as_secs() >= mtime)
}

fn read_color(path: &Path) -> Option<Rgb> {
    let b = fs::read(path).ok()?;
    (b.len() == 3).then(|| Rgb(b[0], b[1], b[2]))
}

/// Writes `src` as a JPEG of at most `SIZE` pixels to `out`.
fn shrink(src: &Path, out: &Path) -> Option<()> {
    let ok = Command::new("/usr/bin/sips")
        .args([
            "-Z",
            &SIZE.to_string(),
            "-s",
            "format",
            "jpeg",
            "-s",
            "formatOptions",
            "80",
        ])
        .arg(src)
        .arg("--out")
        .arg(out)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()?
        .success();
    (ok && out.exists()).then_some(())
}

/// A frame of a video: FFmpeg's poster, or Quick Look's.
fn video_frame(src: &Path, dir: &Path, id: &str) -> Option<PathBuf> {
    if let Some(p) = library::make_poster(src, &dir.join("posters"), id) {
        return Some(p);
    }
    let tmp = dir.join(format!("{id}.ql"));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).ok()?;
    Command::new("/usr/bin/qlmanage")
        .args(["-t", "-s", &SIZE.to_string(), "-o"])
        .arg(&tmp)
        .arg(src)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()?;
    let made = fs::read_dir(&tmp)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|e| e == "png"))?;
    let keep = dir.join(format!("{id}.ql.png"));
    fs::rename(&made, &keep).ok()?;
    let _ = fs::remove_dir_all(&tmp);
    Some(keep)
}

/// The average color of a picture: `sips` scales it to one pixel of a BMP.
fn average(src: &Path, dir: &Path, id: &str) -> Option<Rgb> {
    let bmp = dir.join(format!("{id}.px.bmp"));
    Command::new("/usr/bin/sips")
        .args(["-z", "1", "1", "-s", "format", "bmp"])
        .arg(src)
        .arg("--out")
        .arg(&bmp)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .ok()?;
    let data = fs::read(&bmp).ok();
    let _ = fs::remove_file(&bmp);
    bmp_pixel(&data?)
}

/// The first pixel of a BMP (BGR or BGRA).
fn bmp_pixel(data: &[u8]) -> Option<Rgb> {
    if data.get(..2)? != b"BM" {
        return None;
    }
    let at = u32::from_le_bytes(data.get(10..14)?.try_into().ok()?) as usize;
    let px = data.get(at..at + 3)?;
    Some(Rgb(px[2], px[1], px[0]))
}

/// Removes every thumbnail, for Settings' “Clear Cache”. Returns the bytes freed.
pub fn clear(dir: &Path) -> u64 {
    let freed = size_of(dir);
    let _ = fs::remove_dir_all(dir);
    freed
}

/// The bytes the files under `dir` take.
pub fn size_of(dir: &Path) -> u64 {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| match e.metadata() {
                    Ok(m) if m.is_dir() => size_of(&e.path()),
                    Ok(m) => m.len(),
                    Err(_) => 0,
                })
                .sum()
        })
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hues_order_as_a_rainbow_and_grays_go_last() {
        let mut colors = vec![
            Rgb(128, 128, 128),
            Rgb(0, 0, 255),
            Rgb(255, 0, 0),
            Rgb(0, 255, 0),
        ];
        colors.sort_by_key(|c| c.order_key());
        assert_eq!(
            colors,
            vec![
                Rgb(255, 0, 0),
                Rgb(0, 255, 0),
                Rgb(0, 0, 255),
                Rgb(128, 128, 128)
            ]
        );
    }

    #[test]
    fn reads_a_bmp_pixel() {
        let mut bmp = vec![0u8; 58];
        bmp[..2].copy_from_slice(b"BM");
        bmp[10..14].copy_from_slice(&54u32.to_le_bytes());
        bmp[54..57].copy_from_slice(&[10, 20, 30]);
        assert_eq!(bmp_pixel(&bmp), Some(Rgb(30, 20, 10)));
    }

    #[test]
    fn makes_a_thumbnail_and_a_color_with_sips() {
        let dir = std::env::temp_dir().join(format!("muro-thumbs-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        // A red PPM: sips reads it.
        let src = dir.join("red.ppm");
        let mut ppm = b"P6 64 48 255\n".to_vec();
        ppm.extend(std::iter::repeat_n([220u8, 30, 30], 64 * 48).flatten());
        fs::write(&src, ppm).unwrap();
        let m = Media {
            id: "red".into(),
            path: src.to_string_lossy().into(),
            kind: Kind::Image,
            ..Media::default()
        };
        let (out, c) = make(&m, &dir.join("t")).expect("sips makes a thumbnail");
        assert!(out.exists());
        assert!(c.0 > 180 && c.1 < 80 && c.2 < 80, "{c:?}");
        // Made once: the second call reuses it.
        assert_eq!(make(&m, &dir.join("t")).map(|t| t.1), Some(c));
        let _ = fs::remove_dir_all(dir);
    }
}
