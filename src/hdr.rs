//! HDR photos: which pictures have a high dynamic range, and a native view
//! that shows them brighter than white where the screen can.
//!
//! NSH draws images in standard range. A photo with a gain map (Apple's or
//! ISO 21496-1's) or with HDR colors (PQ, HLG) is shown in the viewer by
//! `muro/photo` instead: an `NSImageView` that asks for high dynamic range
//! (macOS 14 and later), registered with the window's native components.

/// The native component's name, for `nsh_core::element::native`.
pub const PHOTO: &str = "muro/photo";

/// Whether the picture at `path` has a high dynamic range. Reads the file's
/// header and, without a gain map, decodes it: call it off the main thread.
#[cfg(target_os = "macos")]
#[allow(deprecated)]
pub fn photo_is_hdr(path: &str) -> bool {
    use objc2_core_foundation::{CFString, CFURL};
    use objc2_image_io::{
        CGImageSourceCopyAuxiliaryDataInfoAtIndex, CGImageSourceCreateImageAtIndex,
        CGImageSourceCreateWithURL, kCGImageAuxiliaryDataTypeHDRGainMap,
    };

    let Some(url) = CFURL::from_file_path(path) else {
        return false;
    };
    let Some(src) = (unsafe { CGImageSourceCreateWithURL(&url, None) }) else {
        return false;
    };
    let has = |kind: &CFString| unsafe {
        CGImageSourceCopyAuxiliaryDataInfoAtIndex(&src, 0, kind).is_some()
    };
    if has(unsafe { kCGImageAuxiliaryDataTypeHDRGainMap }) {
        return true;
    }
    // ISO 21496-1's gain map, known to ImageIO from macOS 15: looked up
    // when the app runs, so that it still starts on older systems.
    if let Some(iso) = iso_gain_map() {
        if has(iso) {
            return true;
        }
    }
    // Colors with an HDR transfer, as PQ or HLG AVIF and HEIC.
    let Some(image) = (unsafe { CGImageSourceCreateImageAtIndex(&src, 0, None) }) else {
        return false;
    };
    objc2_core_graphics::CGImage::color_space(Some(&image)).is_some_and(|s| s.uses_itur_2100_tf())
}

#[cfg(not(target_os = "macos"))]
pub fn photo_is_hdr(_path: &str) -> bool {
    false
}

/// `kCGImageAuxiliaryDataTypeISOGainMap`, where ImageIO has it.
#[cfg(target_os = "macos")]
fn iso_gain_map() -> Option<&'static objc2_core_foundation::CFString> {
    unsafe extern "C" {
        fn dlsym(
            handle: *mut std::ffi::c_void,
            symbol: *const std::ffi::c_char,
        ) -> *mut std::ffi::c_void;
    }
    const RTLD_DEFAULT: *mut std::ffi::c_void = -2isize as *mut _;
    let sym = unsafe {
        dlsym(
            RTLD_DEFAULT,
            c"kCGImageAuxiliaryDataTypeISOGainMap".as_ptr(),
        )
    };
    if sym.is_null() {
        return None;
    }
    // The symbol is a `CFStringRef` constant that lives as long as ImageIO.
    let string = unsafe { *(sym as *const *const objc2_core_foundation::CFString) };
    (!string.is_null()).then(|| unsafe { &*string })
}

#[cfg(target_os = "macos")]
mod view {
    use nsh_platform_macos::{ComponentContext, Components, NativeComponent};
    use objc2::{
        AllocAnyThread, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
        rc::Retained,
        runtime::{AnyObject, NSObject, Sel},
        sel,
    };
    use objc2_app_kit::{NSControl, NSImage, NSImageView, NSResponder, NSView};
    use objc2_foundation::{NSPoint, NSRect, NSString, NSURL};
    use std::rc::Rc;

    define_class!(
        /// An image view that never takes the pointer: presses, drags,
        /// scrolls and pinches go to the viewer around it.
        #[unsafe(super(NSImageView, NSControl, NSView, NSResponder, NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "MuroHDRPhotoView"]
        struct PhotoView;

        impl PhotoView {
            #[unsafe(method(hitTest:))]
            fn hit_test(&self, _point: NSPoint) -> *mut NSView {
                std::ptr::null_mut()
            }
        }
    );

    /// `muro/photo`: shows the file at its `path` prop.
    struct Photo {
        view: Retained<PhotoView>,
        path: String,
    }

    impl Photo {
        fn new(mtm: MainThreadMarker) -> Self {
            let view: Retained<PhotoView> =
                unsafe { msg_send![PhotoView::alloc(mtm), initWithFrame: NSRect::ZERO] };
            unsafe {
                // Scaled to fit both ways, centered, with no frame.
                let _: () = msg_send![&*view, setImageScaling: 3isize];
                let _: () = msg_send![&*view, setImageAlignment: 0isize];
                let _: () = msg_send![&*view, setImageFrameStyle: 0isize];
                let _: () = msg_send![&*view, setEditable: false];
                let _: () = msg_send![&*view, setAnimates: false];
                // High dynamic range (NSImageDynamicRangeHigh), from macOS 14.
                let wants: Sel = sel!(setPreferredImageDynamicRange:);
                let responds: bool = msg_send![&*view, respondsToSelector: wants];
                if responds {
                    let _: () = msg_send![&*view, setPreferredImageDynamicRange: 2isize];
                }
            }
            Photo {
                view,
                path: String::new(),
            }
        }

        fn load(&mut self, path: &str) {
            if path == self.path {
                return;
            }
            self.path = path.to_owned();
            log::debug!("HDR photo view shows {path:?}");
            let image: Option<Retained<NSImage>> = if path.is_empty() {
                None
            } else {
                let url = NSURL::fileURLWithPath(&NSString::from_str(path));
                NSImage::initWithContentsOfURL(NSImage::alloc(), &url)
            };
            let image: Option<&AnyObject> = image.as_deref().map(|i| i.as_ref());
            unsafe {
                let _: () = msg_send![&*self.view, setImage: image];
            }
        }
    }

    impl NativeComponent for Photo {
        fn view(&self) -> Retained<NSView> {
            let view: &NSView = self.view.as_ref();
            view.retain()
        }

        fn set_prop(&mut self, name: &str, value: Option<&serde_json::Value>) {
            if name == "path" {
                self.load(value.and_then(|v| v.as_str()).unwrap_or_default());
            }
        }
    }

    /// Registers `muro/photo` with the window's components.
    pub fn register(components: &Components) {
        components.register(
            super::PHOTO,
            Rc::new(|_: ComponentContext| {
                let mtm =
                    MainThreadMarker::new().expect("native components are made on the main thread");
                Box::new(Photo::new(mtm)) as Box<dyn NativeComponent>
            }),
        );
    }
}

#[cfg(target_os = "macos")]
pub use view::register;

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::photo_is_hdr;

    fn fixture(name: &str) -> String {
        format!("{}/tests/fixtures/hdr/{name}", env!("CARGO_MANIFEST_DIR"))
    }

    #[test]
    fn hdr_photos_are_told_from_standard_ones() {
        // Ramps to 4× white, made with Core Image: PQ colors, a gain map
        // over a standard picture, and the same in sRGB.
        assert!(photo_is_hdr(&fixture("pq.heic")), "PQ");
        assert!(photo_is_hdr(&fixture("gainmap.heic")), "gain map");
        assert!(!photo_is_hdr(&fixture("sdr.jpg")), "standard");
        assert!(!photo_is_hdr(&fixture("missing.jpg")), "missing");
    }
}
