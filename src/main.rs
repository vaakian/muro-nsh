//! Runs Muro on the machine's native backend: `muro [folder…]` adds the
//! folders named to the library.

#[cfg(target_os = "macos")]
fn main() -> impl std::process::Termination {
    env_logger::init();
    let folders = std::env::args()
        .skip(1)
        .filter(|a| std::path::Path::new(a).is_dir())
        .collect();
    nsh_app_muro::set_launch_folders(folders);
    // Muro's own native views: HDR photos.
    nsh_platform_macos::set_components(nsh_app_muro::hdr::register);
    nsh_platform_macos::run_app(
        // The id names the app's data and cache folders.
        nsh_platform_macos::AppSource::Rust(
            nsh_platform_macos::Root::of::<nsh_app_muro::App>().app_id("dev.muro.nsh"),
        ),
        nsh_platform_macos::AppOptions {
            title: "Muro".to_owned(),
            app_id: "dev.muro.nsh".to_owned(),
            size: (1320, 860),
            ..Default::default()
        },
    )
}

#[cfg(not(target_os = "macos"))]
compile_error!("This port runs on macOS.");
