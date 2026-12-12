//! The user's flows on the real engine, headless.

use std::time::Duration;

use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_testing::Headless;

fn media_dir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("muro-flows-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // A 4 × 3 and a 3 × 4 PNG, the smallest that decode.
    for (name, w, h) in [("wide.png", 4u32, 3u32), ("tall.png", 3, 4)] {
        let path = dir.join(name);
        if !path.exists() {
            std::fs::write(&path, png(w, h)).unwrap();
        }
    }
    dir
}

/// A gray PNG of `w` × `h` pixels.
fn png(w: u32, h: u32) -> Vec<u8> {
    fn crc(data: &[u8]) -> u32 {
        let mut c = 0xffff_ffffu32;
        for &b in data {
            c ^= b as u32;
            for _ in 0..8 {
                c = if c & 1 != 0 {
                    0xedb8_8320 ^ (c >> 1)
                } else {
                    c >> 1
                };
            }
        }
        !c
    }
    fn chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
        out.extend((data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend(data);
        out.extend(&body);
        out.extend(crc(&body).to_be_bytes());
    }
    let mut raw = Vec::new();
    for _ in 0..h {
        raw.push(0);
        raw.extend(std::iter::repeat_n(128u8, w as usize));
    }
    // Stored (uncompressed) deflate block inside a zlib stream.
    let mut z = vec![0x78, 0x01, 1];
    z.extend((raw.len() as u16).to_le_bytes());
    z.extend((!(raw.len() as u16)).to_le_bytes());
    z.extend(&raw);
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend(((b << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend(w.to_be_bytes());
    ihdr.extend(h.to_be_bytes());
    ihdr.extend([8, 0, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}

fn start() -> Headless {
    nsh_app_muro::set_launch_folders(vec![media_dir().to_string_lossy().into_owned()]);
    Headless::start(EngineConfig {
        viewport: Size::new(Points(1320.0), Points(860.0)),
        ..EngineConfig::new(Root::of::<nsh_app_muro::App>())
    })
    .unwrap()
}

#[test]
fn a_new_wall_is_empty_and_the_library_scans_the_folder() -> Result<(), String> {
    let mut app = start();
    app.wait_for("My Wall")?;
    app.wait_for("This wall is empty")?;
    // The folder named at launch is scanned into the library.
    app.wait_for_within("label:wide", Duration::from_secs(10))?;
    app.wait_for("label:tall")?;
    assert!(app.screen().shows("0 items") || app.screen().shows("This wall is empty"));
    Ok(())
}

#[test]
fn new_walls_are_listed_and_chosen() -> Result<(), String> {
    let mut app = start();
    app.wait_for("My Wall")?;
    app.press("label:New Wall")?;
    app.wait_for("Wall 2")?;
    app.press("My Wall")?;
    app.wait_for("This wall is empty")?;
    Ok(())
}

#[test]
fn a_double_click_puts_a_picture_on_the_wall_and_undo_takes_it_back() -> Result<(), String> {
    let mut app = start();
    app.wait_for_within("label:wide", Duration::from_secs(10))?;
    app.press("label:wide")?;
    app.press("label:wide")?;
    app.wait_for("1 of 1 selected")?;
    app.press("label:Undo")?;
    app.wait_for("This wall is empty")?;
    app.press("label:Redo")?;
    app.wait_for("1 item")?;
    // Placing selects; Delete removes the selection.
    app.press("label:tall")?;
    app.press("label:tall")?;
    app.wait_for("1 of 2 selected")?;
    app.press_key("backspace")?;
    app.wait_for("1 item")?;
    Ok(())
}

#[test]
fn removing_from_the_selection_bar() -> Result<(), String> {
    let mut app = start();
    app.wait_for_within("label:wide", Duration::from_secs(10))?;
    app.press("label:wide")?;
    app.press("label:wide")?;
    app.wait_for("1 of 1 selected")?;
    app.press("label:Remove from Wall")?;
    app.wait_for("This wall is empty")?;
    Ok(())
}

#[test]
fn arranging_and_the_selection_bar() -> Result<(), String> {
    let mut app = start();
    app.wait_for_within("label:wide", Duration::from_secs(10))?;
    for name in ["label:wide", "label:tall"] {
        app.press(name)?;
        app.press(name)?;
    }
    app.wait_for("1 of 2 selected")?;
    app.press("label:Duplicate")?;
    app.wait_for("1 of 3 selected")?;
    app.press_key("escape")?;
    app.wait_for("3 items")?;
    app.press("label:Arrange")?;
    app.wait_for("All 3 items")?;
    app.press("Grid")?;
    app.wait_for("3 items")?;
    // The panel stays open for another try; Escape closes it. Undo takes
    // the arrangement back.
    app.press_key("escape")?;
    app.wait_for_gone("Order by", Duration::from_secs(2))?;
    app.press("label:Undo")?;
    app.wait_for("3 items")?;
    Ok(())
}

#[test]
fn the_viewer_opens_steps_and_closes() -> Result<(), String> {
    let mut app = start();
    app.wait_for_within("label:wide", Duration::from_secs(10))?;
    for name in ["label:wide", "label:tall"] {
        app.press(name)?;
        app.press(name)?;
    }
    // The last placed is selected; Enter shows it, among the wall's items.
    app.press_key("enter")?;
    app.wait_for("label:Next")?;
    let first = if app.screen().shows("1 of 2") {
        "1 of 2"
    } else {
        "2 of 2"
    };
    let second = if first == "1 of 2" {
        "2 of 2"
    } else {
        "1 of 2"
    };
    app.press_key("right")?;
    app.wait_for(second)?;
    // The filmstrip goes straight to an item.
    let target = if second == "1 of 2" {
        "label:Show item 2"
    } else {
        "label:Show item 1"
    };
    app.press(target)?;
    app.wait_for(first)?;
    // Zoom in, then out: Zoom Out is only on while zoomed.
    app.press("label:Zoom In")?;
    app.press("label:Zoom Out")?;
    // The info panel tells about the item, and goes as it came.
    app.press("label:Info")?;
    app.wait_for("DIMENSIONS")?;
    app.wait_for("Copy Path")?;
    app.press_key("i")?;
    app.wait_for_gone("DIMENSIONS", Duration::from_secs(2))?;
    app.press("label:Close")?;
    app.wait_for_gone("label:Next", Duration::from_secs(2))?;
    Ok(())
}

#[test]
fn settings_open_change_and_close() -> Result<(), String> {
    let mut app = start();
    app.wait_for("My Wall")?;
    app.press("label:Settings")?;
    // Off the desktops the Settings window shows in the app's surface.
    app.wait_for("Appearance")?;
    app.press("id:pane-Wall")?;
    app.wait_for("Snap to other items")?;
    app.press("id:pane-Library")?;
    app.wait_for("Library folders")?;
    app.wait_for("Video tools")?;
    app.press("id:pane-About")?;
    app.wait_for("A native wall for your photos and videos.")?;
    app.wait_for("Version 0.2.0")?;
    Ok(())
}

#[test]
fn the_sidebar_folds_to_a_rail_and_back() -> Result<(), String> {
    let mut app = start();
    app.wait_for("My Wall")?;
    app.press("label:Hide Sidebar")?;
    app.wait_for("label:Show Sidebar")?;
    app.press("label:Show Sidebar")?;
    app.wait_for("label:Hide Sidebar")?;
    Ok(())
}

#[test]
fn the_palette_finds_and_runs_a_command() -> Result<(), String> {
    let mut app = start();
    app.wait_for("My Wall")?;
    app.press("label:Commands")?;
    app.wait_for("label:Command")?;
    app.type_text("label:Command", "new wall")?;
    app.wait_for("label:New Wall >> nth=1")?;
    app.press_key("enter")?;
    app.wait_for("Wall 2")?;
    app.wait_for_gone("label:Command", Duration::from_secs(2))?;
    Ok(())
}

#[test]
fn the_language_switches_live() -> Result<(), String> {
    let mut app = start();
    app.wait_for("My Wall")?;
    app.press("label:Commands")?;
    app.type_text("label:Command", "简体")?;
    app.press_key("enter")?;
    // The whole window speaks Chinese at once.
    app.wait_for("全部媒体")?;
    app.wait_for("label:新建墙")?;
    app.press("label:命令")?;
    app.type_text("label:命令", "English")?;
    app.press_key("enter")?;
    app.wait_for("All Media")?;
    Ok(())
}

#[test]
fn the_library_drawer_scrolls() -> Result<(), String> {
    let dir = std::env::temp_dir().join(format!("muro-scroll-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for i in 0..40 {
        std::fs::write(dir.join(format!("p{i:02}.png")), png(4, 3)).unwrap();
    }
    nsh_app_muro::set_launch_folders(vec![dir.to_string_lossy().into_owned()]);
    let mut app = Headless::start(EngineConfig {
        viewport: Size::new(Points(1320.0), Points(860.0)),
        ..EngineConfig::new(Root::of::<nsh_app_muro::App>())
    })
    .unwrap();
    app.wait_for_within("label:p00", Duration::from_secs(10))?;
    // The last row is not made until the list scrolls near it.
    assert!(!app.screen().shows("label:p39"));
    app.wheel(
        "label:p01",
        nsh_core::geometry::Point::new(Points(0.0), Points(3000.0)),
    )?;
    app.wait_for_within("label:p39", Duration::from_secs(2))?;
    Ok(())
}
