//! The library drawer with a library longer than the window.

use std::time::Duration;

use nsh_engine::{EngineConfig, Points, Root, Size};
use nsh_testing::Headless;

mod common;
use common::png;

#[test]
fn the_library_drawer_scrolls() -> Result<(), String> {
    let dir = std::env::temp_dir().join(format!("muro-scroll-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for i in 0..40 {
        std::fs::write(dir.join(format!("p{i:02}.png")), png(4, 3)).unwrap();
    }
    // The folders to add at launch are set once a process: this test has
    // its own, apart from the flows.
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
