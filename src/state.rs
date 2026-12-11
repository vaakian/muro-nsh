//! The app's state: one `Copy` store of signals, made once in the root and
//! given to the views through context. Views read it in bindings and change
//! it only through its methods.

use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{Arc, OnceLock},
    time::Duration,
};

use nsh_core::{file_dialog::OpenDialog, prelude::*};

use crate::{
    arrange::{self, Item, Rect, Tool},
    library,
    model::{Board, Camera, Frame, Kind, Media, NameMode, Placement, Playback, Store, file_url},
    thumbs::{self, Rgb},
};

/// The sidebar's and the drawer's widths.
pub const SIDEBAR_W: f32 = 232.0;
pub const DRAWER_W: f32 = 300.0;

/// Folders named on the command line, added at launch.
static LAUNCH_FOLDERS: OnceLock<Vec<String>> = OnceLock::new();

/// Sets the folders to add at launch (`muro ~/Pictures`).
pub fn set_launch_folders(folders: Vec<String>) {
    let _ = LAUNCH_FOLDERS.set(folders);
}

/// The scanned library: the files, and where each id is.
#[derive(Clone, Default)]
pub struct Library {
    pub list: Arc<Vec<Media>>,
    by_id: Arc<HashMap<String, usize>>,
}

impl PartialEq for Library {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.list, &other.list)
    }
}

impl Library {
    pub fn new(list: Vec<Media>) -> Self {
        let by_id = list
            .iter()
            .enumerate()
            .map(|(i, m)| (m.id.clone(), i))
            .collect();
        Self {
            list: Arc::new(list),
            by_id: Arc::new(by_id),
        }
    }

    pub fn get(&self, id: &str) -> Option<&Media> {
        self.by_id.get(id).and_then(|&i| self.list.get(i))
    }
}

/// What the library drawer browses.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Source {
    #[default]
    All,
    Photos,
    Videos,
    Favorites,
    Folder(String),
}

/// How the drawer orders the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sort {
    #[default]
    Newest,
    Oldest,
    Name,
    Largest,
}

impl Sort {
    pub const ALL: [Sort; 4] = [Sort::Newest, Sort::Oldest, Sort::Name, Sort::Largest];

    /// Its name in English, the key of its translations.
    pub fn english(self) -> &'static str {
        match self {
            Sort::Newest => "Newest First",
            Sort::Oldest => "Oldest First",
            Sort::Name => "Name",
            Sort::Largest => "Largest First",
        }
    }

    /// Its name in the app's language.
    pub fn name(self) -> String {
        crate::i18n::tr(self.english())
    }
}

/// The order a layout puts items in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Order {
    #[default]
    AsPlaced,
    Name,
    Date,
    Kind,
    Size,
    Color,
    Shuffle,
}

impl Order {
    pub const ALL: [Order; 7] = [
        Order::AsPlaced,
        Order::Name,
        Order::Date,
        Order::Kind,
        Order::Size,
        Order::Color,
        Order::Shuffle,
    ];

    /// Its name in English, the key of its translations.
    pub fn english(self) -> &'static str {
        match self {
            Order::AsPlaced => "As Placed",
            Order::Name => "Name",
            Order::Date => "Date",
            Order::Kind => "Kind",
            Order::Size => "Size",
            Order::Color => "Color",
            Order::Shuffle => "Random",
        }
    }

    /// Its name in the app's language.
    pub fn name(self) -> String {
        crate::i18n::tr(self.english())
    }
}

/// The full-screen viewer: the media it goes through, and where it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Viewer {
    pub ids: Vec<String>,
    pub index: usize,
    pub slideshow: bool,
    /// Whether the info panel shows beside the picture.
    pub info: bool,
}

/// Media carried from the drawer toward the wall, where the pointer is.
#[derive(Debug, Clone, PartialEq)]
pub struct Carry {
    pub media_id: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Default)]
struct History {
    undo: Vec<Vec<Placement>>,
    redo: Vec<Vec<Placement>>,
}

#[derive(Clone)]
struct Paths {
    store: PathBuf,
    index: PathBuf,
    thumbs: PathBuf,
}

/// The app's state. `Copy`: closures capture it as they do a signal.
#[derive(Clone, Copy)]
pub struct App {
    pub store: Signal<Store>,
    pub library: Signal<Library>,
    pub scanning: Signal<bool>,
    /// Thumbnails made (their URL) and average colors, by media id.
    pub thumbs: Signal<HashMap<String, (String, Rgb)>>,
    /// Which pictures have a high dynamic range, by media id, as far as
    /// they were looked at (in the viewer).
    pub hdr: Signal<HashMap<String, bool>>,
    /// The current wall's items.
    pub items: Memo<Vec<Placement>>,
    /// The selected items' uids.
    pub selection: Signal<Vec<String>>,
    /// The current wall's camera (written into the wall when it is saved).
    pub cam: Signal<Camera>,
    /// The wall's size on screen.
    pub view_size: Signal<(f32, f32)>,
    /// Where the wall's top left corner is in the window.
    pub origin: Signal<(f32, f32)>,
    pub source: Signal<Source>,
    pub query: Signal<String>,
    pub sort: Signal<Sort>,
    pub viewer: Signal<Option<Viewer>>,
    pub carry: Signal<Option<Carry>>,
    /// The marquee, in the wall's screen coordinates.
    pub marquee: Signal<Option<Rect>>,
    pub hover: Signal<Option<String>>,
    /// A text field has the keyboard focus.
    pub typing: Signal<bool>,
    pub arrange_order: Signal<Order>,
    /// The snapping guides shown while an item is dragged, in canvas units.
    pub guides: Signal<Vec<arrange::Guide>>,
    /// Space is held: drags pan the wall.
    pub space_held: Signal<bool>,
    /// The viewer's zoom (1 fits the picture in the window) and pan, in points.
    pub viewer_zoom: Signal<f32>,
    pub viewer_pan: Signal<(f32, f32)>,
    /// Items and the camera glide to where a discrete edit put them
    /// (arranging, undo, fitting), never after a drag.
    pub animating: Signal<bool>,
    animation_gen: Stored<u64>,
    /// The command palette is open.
    pub palette: Signal<bool>,
    /// The Settings sheet is open.
    pub prefs: Signal<bool>,
    /// The wall, given the keyboard focus when pressed, so Space's press
    /// and release reach the window's root.
    pub wall_ref: ElementRef,
    /// The wall was panned while Space was held, so its release is no tap.
    pub space_panned: Stored<bool>,
    /// Items playing right now, by uid, toggled by hovering or K.
    pub toggled: Signal<HashSet<String>>,
    clipboard: Stored<Vec<Placement>>,
    history: Stored<HashMap<String, History>>,
    paths: Stored<Option<Paths>>,
    seed: Stored<u64>,
    owner: Owner,
}

/// The app's state, from the root's context.
pub fn app() -> App {
    use_context::<App>().expect("the root provides the app state")
}

impl App {
    /// Makes the state, loading what was saved, and provides it.
    pub fn provide() -> App {
        let paths = data_dir()
            .zip(nsh_core::cache_dir())
            .map(|(data, cache)| Paths {
                store: data.join("store.json"),
                index: cache.join("index.json"),
                thumbs: cache.join("thumbs"),
            });
        let mut loaded = paths
            .as_ref()
            .map(|p| Store::load(&p.store))
            .unwrap_or_default();
        // The language, before any text is made; the first wall's name in it.
        crate::i18n::set(loaded.settings.language.resolve(locale().as_str()));
        if loaded.boards.len() == 1
            && loaded.boards[0].items.is_empty()
            && loaded.boards[0].name == "My Wall"
        {
            loaded.boards[0].name = crate::i18n::tr("My Wall");
        }
        let cam = loaded.board().map(|b| b.camera).unwrap_or_default();
        let store = signal(loaded);
        let items = computed(move || {
            store.with(|s| s.board().map(|b| b.items.clone()).unwrap_or_default())
        });
        let app = App {
            store,
            library: signal(Library::default()),
            scanning: signal(false),
            thumbs: signal(HashMap::new()),
            hdr: signal(HashMap::new()),
            items,
            selection: signal(Vec::new()),
            cam: signal(cam),
            view_size: signal((0.0, 0.0)),
            origin: signal((0.0, 0.0)),
            source: signal(Source::All),
            query: signal(String::new()),
            sort: signal(Sort::Newest),
            viewer: signal(None),
            carry: signal(None),
            marquee: signal(None),
            hover: signal(None),
            typing: signal(false),
            arrange_order: signal(Order::AsPlaced),
            toggled: signal(HashSet::new()),
            guides: signal(Vec::new()),
            space_held: signal(false),
            wall_ref: element_ref(),
            prefs: signal(false),
            palette: signal(false),
            animating: signal(false),
            animation_gen: stored(0),
            viewer_zoom: signal(1.0),
            viewer_pan: signal((0.0, 0.0)),
            space_panned: stored(false),
            clipboard: stored(Vec::new()),
            history: stored(HashMap::new()),
            paths: stored(paths),
            seed: stored(1),
            owner: Owner::current(),
        };
        provide_context(app);
        app.persist();
        if let Some(folders) = LAUNCH_FOLDERS.get().filter(|f| !f.is_empty()) {
            app.add_roots(folders.iter().map(PathBuf::from).collect());
        } else {
            app.rescan();
        }
        app
    }

    /// Saves the store a moment after it (or the camera) last changed.
    fn persist(self) {
        effect(move || {
            let mut snapshot = self.store.get();
            let cam = self.cam.get();
            if let Some(b) = snapshot.board_mut() {
                b.camera = cam;
            }
            let Some(path) = self.paths.with(|p| p.as_ref().map(|p| p.store.clone())) else {
                return;
            };
            spawn(async move {
                timer(Duration::from_millis(400)).await;
                let _ = blocking(move || snapshot.save(&path)).await;
            });
        });
    }

    /// Lets the next changes glide into place, for a moment.
    pub fn animate(self) {
        let generation = self.animation_gen.with(|g| {
            *g += 1;
            *g
        });
        self.animating.set(true);
        // Positions and sizes are layout, which `transition` leaves alone:
        // the next commit's frames glide instead (new items appear at once).
        if !reduce_motion() {
            nsh_core::element::animate_layout(nsh_core::LayoutAnimation {
                update: Some(nsh_core::LayoutTransition::new(
                    nsh_core::LayoutCurve::EaseOut,
                    crate::ui::motion::SLOW,
                )),
                ..Default::default()
            });
        }
        self.in_root(move || {
            spawn(async move {
                timer(Duration::from_millis(450)).await;
                if self.animation_gen.get() == generation {
                    self.animating.set(false);
                }
            });
        });
    }

    /// Direct manipulation starts: nothing glides.
    pub fn stop_animating(self) {
        self.animation_gen.with(|g| *g += 1);
        if self.animating.get_untracked() {
            self.animating.set(false);
        }
    }

    /// Runs `f` under the root, so tasks it starts outlive the view that asked.
    fn in_root(self, f: impl FnOnce()) {
        self.owner.run(f);
    }

    // The library.

    pub fn media(self, id: &str) -> Option<Media> {
        self.library.with(|l| l.get(id).cloned())
    }

    /// The URL to show for a media at full size: the file, or a video's poster.
    pub fn picture_url(self, m: &Media) -> Option<String> {
        match m.kind {
            Kind::Video => self.thumb_url(m),
            _ => Some(m.url()),
        }
    }

    /// The URL to show for a media when small: its thumbnail, else the file.
    pub fn thumb_url(self, m: &Media) -> Option<String> {
        self.thumbs
            .with(|t| t.get(&m.id).map(|t| t.0.clone()))
            .or_else(|| (m.kind != Kind::Video).then(|| m.url()))
    }

    /// The average color of a media, once its thumbnail is made.
    pub fn color(self, id: &str) -> Option<Rgb> {
        self.thumbs.with(|t| t.get(id).map(|t| t.1))
    }

    /// Where thumbnails are kept, outside tests.
    pub fn thumb_dir(self) -> Option<PathBuf> {
        self.paths.with(|p| p.as_ref().map(|p| p.thumbs.clone()))
    }

    /// Removes the thumbnails and makes them again. Returns the bytes freed.
    pub fn clear_thumbs(self) -> u64 {
        let Some(dir) = self.thumb_dir() else {
            return 0;
        };
        let freed = thumbs::clear(&dir);
        self.thumbs.set(HashMap::new());
        self.make_thumbs();
        freed
    }

    pub fn ask_for_folders(self) {
        let picked = pick_paths(OpenDialog::folders().multiple(true));
        self.in_root(move || {
            spawn(async move {
                if let Ok(Some(paths)) = picked.await {
                    self.add_roots(paths);
                }
            });
        });
    }

    pub fn add_roots(self, paths: Vec<PathBuf>) {
        let added: Vec<String> = paths
            .into_iter()
            .filter(|p| p.is_dir())
            .map(|p| p.canonicalize().unwrap_or(p).to_string_lossy().into_owned())
            .collect();
        self.store.update(|s| {
            for root in added {
                let inside = s
                    .roots
                    .iter()
                    .any(|r| root == *r || root.starts_with(&format!("{r}/")));
                if !inside {
                    s.roots.retain(|r| !r.starts_with(&format!("{root}/")));
                    s.roots.push(root);
                }
            }
        });
        self.rescan();
    }

    pub fn remove_root(self, root: &str) {
        self.store.update(|s| s.roots.retain(|r| r != root));
        if self
            .source
            .with_untracked(|s| matches!(s, Source::Folder(r) if r == root))
        {
            self.source.set(Source::All);
        }
        self.rescan();
    }

    /// Scans the folders again on a background thread.
    pub fn rescan(self) {
        self.rescan_then(|_| {});
    }

    fn rescan_then(self, then: impl FnOnce(App) + 'static) {
        let roots = self.store.with_untracked(|s| s.roots.clone());
        let index = self.paths.with(|p| p.as_ref().map(|p| p.index.clone()));
        self.in_root(move || {
            spawn(async move {
                self.scanning.set(true);
                let list = blocking(move || {
                    let known = index
                        .as_deref()
                        .map(library::load_index)
                        .unwrap_or_default();
                    let list = library::scan(&roots, &known);
                    if let Some(path) = index {
                        library::save_index(&path, &list);
                    }
                    list
                })
                .await
                .unwrap_or_default();
                self.library.set(Library::new(list));
                self.scanning.set(false);
                then(self);
                self.make_thumbs();
            });
        });
    }

    /// Makes the thumbnails the library lacks, three at a time, and hands
    /// them over a few at a time.
    fn make_thumbs(self) {
        let Some(dir) = self.thumb_dir() else { return };
        let todo: Vec<Media> = self.library.with_untracked(|l| {
            self.thumbs.with_untracked(|have| {
                let mut todo: Vec<Media> = l
                    .list
                    .iter()
                    .filter(|m| !have.contains_key(&m.id))
                    .cloned()
                    .collect();
                // Popped from the end: the newest first, as the drawer shows them.
                todo.sort_by_key(|m| m.mtime);
                todo
            })
        });
        if todo.is_empty() {
            return;
        }
        let queue = Arc::new(std::sync::Mutex::new(todo));
        let done = Arc::new(std::sync::Mutex::new(Vec::<(String, String, Rgb)>::new()));
        let workers = Arc::new(std::sync::atomic::AtomicUsize::new(3));
        self.in_root(move || {
            for _ in 0..3 {
                let (queue, done, dir, workers) =
                    (queue.clone(), done.clone(), dir.clone(), workers.clone());
                spawn(async move {
                    let _ = blocking(move || {
                        while let Some(m) = queue.lock().ok().and_then(|mut q| q.pop()) {
                            if let Some((path, color)) = thumbs::make(&m, &dir) {
                                if let Ok(mut d) = done.lock() {
                                    d.push((m.id, file_url(&path), color));
                                }
                            }
                        }
                        workers.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                    })
                    .await;
                });
            }
            spawn(async move {
                loop {
                    timer(Duration::from_millis(250)).await;
                    let batch: Vec<_> = done
                        .lock()
                        .map(|mut d| std::mem::take(&mut *d))
                        .unwrap_or_default();
                    if !batch.is_empty() {
                        self.thumbs.update(|t| {
                            for (id, url, color) in batch {
                                t.insert(id, (url, color));
                            }
                        });
                    }
                    if workers.load(std::sync::atomic::Ordering::SeqCst) == 0
                        && done.lock().map(|d| d.is_empty()).unwrap_or(true)
                    {
                        break;
                    }
                }
            });
        });
    }

    pub fn is_favorite(self, id: &str) -> bool {
        self.store.with(|s| s.favorites.iter().any(|f| f == id))
    }

    pub fn toggle_favorite(self, id: &str) {
        self.store.update(|s| {
            if let Some(at) = s.favorites.iter().position(|f| f == id) {
                s.favorites.remove(at);
            } else {
                s.favorites.push(id.to_owned());
            }
        });
    }

    /// The media the drawer shows: its source, searched and sorted.
    pub fn browse(self) -> Vec<Media> {
        let source = self.source.get();
        let query = self.query.get().to_lowercase();
        let sort = self.sort.get();
        let favorites: HashSet<String> = self.store.with(|s| s.favorites.iter().cloned().collect());
        let mut out: Vec<Media> = self.library.with(|l| {
            l.list
                .iter()
                .filter(|m| match &source {
                    Source::All => true,
                    Source::Photos => m.kind != Kind::Video,
                    Source::Videos => m.kind == Kind::Video,
                    Source::Favorites => favorites.contains(&m.id),
                    Source::Folder(root) => &m.root == root,
                })
                .filter(|m| query.is_empty() || m.name.to_lowercase().contains(&query))
                .cloned()
                .collect()
        });
        match sort {
            Sort::Newest => out.sort_by(|a, b| b.mtime.cmp(&a.mtime)),
            Sort::Oldest => out.sort_by_key(|a| a.mtime),
            Sort::Name => out.sort_by_key(|a| a.name.to_lowercase()),
            Sort::Largest => out.sort_by(|a, b| b.size.cmp(&a.size)),
        }
        out
    }

    /// How many files a source holds.
    pub fn count(self, source: &Source) -> usize {
        let favorites: HashSet<String> = self.store.with(|s| s.favorites.iter().cloned().collect());
        self.library.with(|l| {
            l.list
                .iter()
                .filter(|m| match source {
                    Source::All => true,
                    Source::Photos => m.kind != Kind::Video,
                    Source::Videos => m.kind == Kind::Video,
                    Source::Favorites => favorites.contains(&m.id),
                    Source::Folder(root) => &m.root == root,
                })
                .count()
        })
    }

    /// Ids of the media on the current wall.
    pub fn on_wall(self) -> HashSet<String> {
        self.items
            .with(|items| items.iter().map(|p| p.media_id.clone()).collect())
    }

    // Walls.

    pub fn board_name(self) -> String {
        self.store
            .with(|s| s.board().map(|b| b.name.clone()).unwrap_or_default())
    }

    pub fn select_board(self, id: &str) {
        if self.store.with_untracked(|s| s.current == id) {
            return;
        }
        let cam = self.cam.get_untracked();
        let mut next = Camera::default();
        self.store.update(|s| {
            if let Some(b) = s.board_mut() {
                b.camera = cam;
            }
            s.current = id.to_owned();
            next = s.board().map(|b| b.camera).unwrap_or_default();
        });
        batch(|| {
            self.cam.set(next);
            self.selection.set(Vec::new());
        });
    }

    pub fn new_board(self) {
        let mut id = String::new();
        self.store.update(|s| {
            id = s.new_id("b");
            let n = s.boards.len() + 1;
            s.boards.push(Board {
                id: id.clone(),
                name: crate::i18n::trf("Wall {n}", &[("n", &n)]),
                ..Board::default()
            });
        });
        self.select_board(&id);
    }

    pub fn rename_board(self, id: &str, name: String) {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return;
        }
        self.store.update(|s| {
            if let Some(b) = s.boards.iter_mut().find(|b| b.id == id) {
                b.name = name;
            }
        });
    }

    pub fn delete_board(self, id: &str) {
        let current = self.store.with_untracked(|s| s.current == id);
        self.store.update(|s| {
            s.boards.retain(|b| b.id != id);
            if s.boards.is_empty() {
                s.boards = Store::default().boards;
            }
        });
        if current {
            let first = self.store.with_untracked(|s| s.boards[0].id.clone());
            self.store.update(|s| s.current = first);
            self.cam.set(
                self.store
                    .with_untracked(|s| s.board().map(|b| b.camera).unwrap_or_default()),
            );
            self.selection.set(Vec::new());
        }
    }

    // Items.

    pub fn placement(self, uid: &str) -> Option<Placement> {
        self.items
            .with(|items| items.iter().find(|p| p.uid == uid).cloned())
    }

    /// The selected items, in wall order.
    pub fn selected(self) -> Vec<Placement> {
        let sel: HashSet<String> = self.selection.with(|s| s.iter().cloned().collect());
        self.items.with(|items| {
            items
                .iter()
                .filter(|p| sel.contains(&p.uid))
                .cloned()
                .collect()
        })
    }

    pub fn is_selected(self, uid: &str) -> bool {
        self.selection.with(|s| s.iter().any(|u| u == uid))
    }

    /// The selected items, or every item when none is.
    fn targets(self) -> Vec<String> {
        let sel = self.selection.get_untracked();
        if sel.is_empty() {
            self.items
                .with_untracked(|i| i.iter().map(|p| p.uid.clone()).collect())
        } else {
            sel
        }
    }

    /// Remembers the wall's items for undo: once before every change.
    pub fn checkpoint(self) {
        let (id, items) = self.store.with_untracked(|s| {
            s.board()
                .map(|b| (b.id.clone(), b.items.clone()))
                .unwrap_or_default()
        });
        self.history.with(|h| {
            let h = h.entry(id).or_default();
            h.undo.push(items);
            if h.undo.len() > 200 {
                h.undo.remove(0);
            }
            h.redo.clear();
        });
    }

    /// Changes the current wall's items.
    pub fn edit(self, f: impl FnOnce(&mut Vec<Placement>)) {
        self.store.update(|s| {
            if let Some(b) = s.board_mut() {
                f(&mut b.items);
            }
        });
    }

    /// Changes the given items, those not locked.
    pub fn edit_each(self, uids: &[String], f: impl Fn(&mut Placement, Option<&Media>)) {
        let lib = self.library.get_untracked();
        self.edit(|items| {
            for p in items
                .iter_mut()
                .filter(|p| uids.contains(&p.uid) && !p.locked)
            {
                let m = lib.get(&p.media_id);
                f(p, m);
            }
        });
    }

    pub fn can_undo(self) -> bool {
        let id = self.store.with(|s| s.current.clone());
        self.items.with(|_| ());
        self.history
            .with(|h| h.get(&id).is_some_and(|h| !h.undo.is_empty()))
    }

    pub fn can_redo(self) -> bool {
        let id = self.store.with(|s| s.current.clone());
        self.items.with(|_| ());
        self.history
            .with(|h| h.get(&id).is_some_and(|h| !h.redo.is_empty()))
    }

    pub fn undo(self) {
        self.step_history(true);
    }

    pub fn redo(self) {
        self.step_history(false);
    }

    fn step_history(self, back: bool) {
        self.animate();
        let id = self.store.with_untracked(|s| s.current.clone());
        let now = self.items.get_untracked();
        let mut restored = None;
        self.history.with(|h| {
            let h = h.entry(id).or_default();
            let (from, to) = if back {
                (&mut h.undo, &mut h.redo)
            } else {
                (&mut h.redo, &mut h.undo)
            };
            if let Some(items) = from.pop() {
                to.push(now);
                restored = Some(items);
            }
        });
        if let Some(items) = restored {
            self.edit(|i| *i = items);
            let alive: HashSet<String> = self
                .items
                .with_untracked(|i| i.iter().map(|p| p.uid.clone()).collect());
            self.selection.update(|s| s.retain(|u| alive.contains(u)));
        }
    }

    fn top_z(self) -> i32 {
        self.items
            .with_untracked(|i| i.iter().map(|p| p.z).max().unwrap_or(0))
    }

    /// Puts media on the wall, centered at a canvas point or in view.
    pub fn place(self, ids: &[String], at: Option<(f32, f32)>) {
        let lib = self.library.get_untracked();
        let ids: Vec<&String> = ids.iter().filter(|id| lib.get(id).is_some()).collect();
        if ids.is_empty() {
            return;
        }
        let cam = self.cam.get_untracked();
        let frame = self.store.with_untracked(|s| s.settings.frame);
        let mut z = self.top_z();
        // New items at a size of their own on the wall: videos larger.
        let mut placed: Vec<Placement> = ids
            .iter()
            .map(|id| {
                let m = lib.get(id);
                z += 1;
                Placement {
                    media_id: (*id).clone(),
                    w: if m.is_some_and(|m| m.kind == Kind::Video) {
                        400.0
                    } else {
                        300.0
                    },
                    z,
                    frame,
                    ..Placement::default()
                }
            })
            .collect();
        // Several at once lie in a masonry, not on top of each other.
        let mut boxes: Vec<Item> = placed
            .iter()
            .map(|p| {
                let m = lib.get(&p.media_id);
                let (aspect, extra) = p.shape(m);
                Item {
                    r: p.rect(m),
                    aspect,
                    extra,
                }
            })
            .collect();
        if boxes.len() > 1 {
            boxes = arrange::arrange(Tool::Masonry, &boxes, 24.0, self.seed.with(|s| *s));
        }
        let Some(group) = Rect::union(boxes.iter().map(|b| b.r.bounds())) else {
            return;
        };
        // Where a drop says, else beside what the wall has, else mid-view.
        let others: Vec<Rect> = self.items.with_untracked(|items| {
            items
                .iter()
                .map(|p| p.rect(lib.get(&p.media_id)).bounds())
                .collect()
        });
        let (cx, cy) = match (at, Rect::union(others)) {
            (Some(at), _) => at,
            (None, Some(wall)) => (
                wall.x + wall.w + 80.0 + group.w / 2.0,
                wall.y + wall.h / 2.0,
            ),
            (None, None) => {
                let (x, y) = self.visible().center();
                cam.to_world(x, y)
            }
        };
        let (dx, dy) = (
            cx - (group.x + group.w / 2.0),
            cy - (group.y + group.h / 2.0),
        );
        self.checkpoint();
        self.animate();
        let mut uids = Vec::new();
        self.store.update(|s| {
            for (p, b) in placed.iter_mut().zip(&boxes) {
                p.uid = s.new_id("p");
                (p.x, p.y, p.w) = (b.r.x + dx, b.r.y + dy, b.r.w);
                uids.push(p.uid.clone());
            }
            if let Some(b) = s.board_mut() {
                b.items.extend(placed);
            }
        });
        self.selection.set(uids);
        // Out of view: the camera backs off to show the whole wall.
        let v = self.visible();
        let (x0, y0) = cam.to_screen(group.x + dx, group.y + dy);
        let (x1, y1) = cam.to_screen(group.x + group.w + dx, group.y + group.h + dy);
        if x0 < v.x || y0 < v.y || x1 > v.x + v.w || y1 > v.y + v.h {
            self.fit(false);
        }
    }

    /// Puts media on the wall at a point of the window, if the wall is there.
    pub fn drop_at(self, ids: &[String], page_x: f32, page_y: f32) -> bool {
        let (ox, oy) = self.origin.get_untracked();
        let (vw, vh) = self.view_size.get_untracked();
        let (sx, sy) = (page_x - ox, page_y - oy);
        if sx < 0.0 || sy < 0.0 || sx > vw || sy > vh {
            return false;
        }
        let at = self.cam.get_untracked().to_world(sx, sy);
        self.place(ids, Some(at));
        true
    }

    /// Adds files dropped from Finder: their folders join the library, and
    /// the files go on the wall where they were let go.
    pub fn drop_files(self, paths: Vec<PathBuf>, page_x: f32, page_y: f32) {
        let mut folders = Vec::new();
        let mut files = Vec::new();
        for p in paths {
            if p.is_dir() {
                folders.push(p);
            } else if library::kind_of(&p).is_some() {
                let p = p.canonicalize().unwrap_or(p);
                if let Some(parent) = p.parent() {
                    folders.push(parent.to_path_buf());
                }
                files.push(p.to_string_lossy().into_owned());
            }
        }
        let roots: Vec<String> = folders
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        self.store.update(|s| {
            for root in roots {
                if !s
                    .roots
                    .iter()
                    .any(|r| root == *r || root.starts_with(&format!("{r}/")))
                {
                    s.roots.push(root);
                }
            }
        });
        self.rescan_then(move |app| {
            let ids: Vec<String> = files.iter().map(|f| crate::model::media_id(f)).collect();
            if !ids.is_empty() {
                app.drop_at(&ids, page_x, page_y);
            }
        });
    }

    pub fn remove_selected(self) {
        self.animate();
        let sel = self.selection.get_untracked();
        if sel.is_empty() {
            return;
        }
        self.checkpoint();
        self.edit(|items| items.retain(|p| !sel.contains(&p.uid) || p.locked));
        self.selection.set(Vec::new());
    }

    pub fn select_all(self) {
        self.selection.set(
            self.items
                .with_untracked(|i| i.iter().map(|p| p.uid.clone()).collect()),
        );
    }

    pub fn copy(self) {
        self.clipboard.replace(self.selected_untracked());
    }

    pub fn cut(self) {
        self.copy();
        self.remove_selected();
    }

    fn selected_untracked(self) -> Vec<Placement> {
        untracked(|| self.selected())
    }

    /// Pastes what was copied (from this wall or another), offset a little.
    pub fn paste(self) {
        let items = self.clipboard.with(|c| c.clone());
        self.paste_items(items, 24.0);
    }

    pub fn duplicate(self) {
        self.paste_items(self.selected_untracked(), 24.0);
    }

    fn paste_items(self, items: Vec<Placement>, offset: f32) {
        self.animate();
        if items.is_empty() {
            return;
        }
        let zoom = self.cam.get_untracked().zoom;
        self.checkpoint();
        let mut z = self.top_z();
        let mut uids = Vec::new();
        self.store.update(|s| {
            let mut copies = Vec::new();
            for p in items {
                z += 1;
                let uid = s.new_id("p");
                uids.push(uid.clone());
                copies.push(Placement {
                    uid,
                    z,
                    x: p.x + offset / zoom,
                    y: p.y + offset / zoom,
                    locked: false,
                    ..p
                });
            }
            if let Some(b) = s.board_mut() {
                b.items.extend(copies);
            }
        });
        self.selection.set(uids);
    }

    /// Moves the selection up or down the layers: `to_end` to the front or back.
    pub fn restack(self, up: bool, to_end: bool) {
        self.animate();
        let sel = self.selection.get_untracked();
        if sel.is_empty() {
            return;
        }
        self.checkpoint();
        self.edit(|items| {
            items.sort_by_key(|p| p.z);
            let mut order: Vec<Placement> = std::mem::take(items);
            if to_end {
                let (mut picked, rest): (Vec<_>, Vec<_>) =
                    order.into_iter().partition(|p| sel.contains(&p.uid));
                order = if up {
                    rest.into_iter().chain(picked.drain(..)).collect()
                } else {
                    picked.into_iter().chain(rest).collect()
                };
            } else if up {
                for i in (0..order.len().saturating_sub(1)).rev() {
                    if sel.contains(&order[i].uid) && !sel.contains(&order[i + 1].uid) {
                        order.swap(i, i + 1);
                    }
                }
            } else {
                for i in 1..order.len() {
                    if sel.contains(&order[i].uid) && !sel.contains(&order[i - 1].uid) {
                        order.swap(i, i - 1);
                    }
                }
            }
            for (z, p) in order.iter_mut().enumerate() {
                p.z = z as i32 + 1;
            }
            *items = order;
        });
    }

    pub fn rotate_by(self, degrees: f32) {
        self.animate();
        let sel = self.selection.get_untracked();
        self.checkpoint();
        self.edit_each(&sel, |p, _| {
            p.rot = ((p.rot + degrees + 180.0).rem_euclid(360.0)) - 180.0
        });
    }

    pub fn flip(self) {
        self.animate();
        let sel = self.selection.get_untracked();
        self.checkpoint();
        self.edit_each(&sel, |p, _| p.flip = !p.flip);
    }

    pub fn set_frame(self, frame: Frame) {
        self.animate();
        let sel = self.selection.get_untracked();
        if sel.is_empty() {
            self.store.update(|s| s.settings.frame = frame);
            return;
        }
        self.checkpoint();
        // The frame changes the height: keep the center where it was.
        self.edit_each(&sel, |p, m| {
            let cy = p.y + p.height(m) / 2.0;
            p.frame = frame;
            p.y = cy - p.height(m) / 2.0;
        });
    }

    pub fn toggle_lock(self) {
        self.animate();
        let sel = self.selected_untracked();
        let lock = sel.iter().any(|p| !p.locked);
        let uids: Vec<String> = sel.into_iter().map(|p| p.uid).collect();
        self.checkpoint();
        self.edit(|items| {
            items
                .iter_mut()
                .filter(|p| uids.contains(&p.uid))
                .for_each(|p| p.locked = lock)
        });
    }

    pub fn nudge(self, dx: f32, dy: f32) {
        let sel = self.selection.get_untracked();
        if sel.is_empty() {
            return;
        }
        let zoom = self.cam.get_untracked().zoom;
        self.checkpoint();
        self.edit_each(&sel, |p, _| {
            p.x += dx / zoom;
            p.y += dy / zoom;
        });
    }

    /// Whether an item's video plays now.
    pub fn plays(self, p: &Placement) -> bool {
        let base = match p.play {
            Playback::On => true,
            Playback::Off => false,
            Playback::Default => self.store.with(|s| s.settings.wall_videos),
        };
        base != self.toggled.with(|t| t.contains(&p.uid))
    }

    /// Plays or pauses the selected videos (or the one under the pointer).
    pub fn toggle_play(self) {
        let mut uids = self.selection.get_untracked();
        if uids.is_empty()
            && let Some(h) = self.hover.get_untracked()
        {
            uids.push(h);
        }
        self.toggled.update(|t| {
            for u in uids {
                if !t.remove(&u) {
                    t.insert(u);
                }
            }
        });
    }

    /// Whether videos play on walls by default; items follow it again.
    pub fn set_wall_videos(self, on: bool) {
        self.store.update(|s| s.settings.wall_videos = on);
        self.toggled.set(Default::default());
        self.edit(|items| items.iter_mut().for_each(|p| p.play = Playback::Default));
    }

    pub fn set_names(self, mode: NameMode) {
        self.store.update(|s| s.settings.names = mode);
    }

    /// Arranges the selection, or the whole wall when nothing is selected.
    pub fn arrange(self, tool: Tool) {
        self.animate();
        let uids = self.targets();
        let lib = self.library.get_untracked();
        let mut chosen: Vec<Placement> = self.items.with_untracked(|i| {
            i.iter()
                .filter(|p| uids.contains(&p.uid) && !p.locked)
                .cloned()
                .collect()
        });
        if chosen.is_empty() {
            return;
        }
        self.seed.with(|s| *s = s.wrapping_add(1));
        let seed = self.seed.with(|s| *s);
        if tool.is_layout() {
            let order = self.arrange_order.get_untracked();
            let media = |p: &Placement| lib.get(&p.media_id).cloned().unwrap_or_default();
            match order {
                Order::AsPlaced => {
                    chosen.sort_by(|a, b| (a.y + a.x * 0.2).total_cmp(&(b.y + b.x * 0.2)))
                }
                Order::Name => chosen.sort_by_key(|p| media(p).name.to_lowercase()),
                Order::Date => chosen.sort_by_key(|p| media(p).mtime),
                Order::Kind => chosen.sort_by_key(|p| media(p).kind as u8),
                Order::Size => chosen.sort_by(|a, b| b.w.total_cmp(&a.w)),
                Order::Color => chosen.sort_by_key(|p| self.color(&p.media_id).map(Rgb::order_key)),
                Order::Shuffle => {
                    let mut rng = arrange::Rng::new(seed);
                    for i in (1..chosen.len()).rev() {
                        chosen.swap(i, (rng.next_u64() % (i as u64 + 1)) as usize);
                    }
                }
            }
        }
        let boxes: Vec<Item> = chosen
            .iter()
            .map(|p| {
                let m = lib.get(&p.media_id);
                let (aspect, extra) = p.shape(m);
                Item {
                    r: p.rect(m),
                    aspect,
                    extra,
                }
            })
            .collect();
        let gap = 24.0 / self.cam.get_untracked().zoom.max(0.25);
        let out = arrange::arrange(tool, &boxes, gap.min(40.0), seed);
        let placed: HashMap<String, Item> = chosen.iter().map(|p| p.uid.clone()).zip(out).collect();
        self.checkpoint();
        self.edit(|items| {
            for p in items.iter_mut() {
                if let Some(b) = placed.get(&p.uid) {
                    (p.x, p.y, p.w, p.rot) = (b.r.x, b.r.y, b.r.w, b.r.rot);
                }
            }
        });
    }

    // The camera.

    /// The part of the wall the floating panels leave in view, on screen.
    pub fn visible(self) -> Rect {
        let (w, h) = self.view_size.get_untracked();
        let (sidebar, drawer) = self
            .store
            .with_untracked(|s| (s.settings.sidebar, s.settings.drawer));
        let left = if sidebar {
            SIDEBAR_W + 16.0
        } else {
            crate::settings::RAIL_W + 16.0
        };
        let right = if drawer { DRAWER_W + 16.0 } else { 0.0 };
        Rect {
            x: left,
            y: 56.0,
            w: (w - left - right).max(80.0),
            h: (h - 56.0 - 64.0).max(80.0),
            rot: 0.0,
        }
    }

    /// Moves the wall by a distance on screen.
    pub fn pan(self, dx: f32, dy: f32) {
        self.cam.update(|c| {
            c.tx += dx;
            c.ty += dy;
        });
    }

    /// Snaps the items being dragged (`starts`: where they were) moved by
    /// `dx`, `dy` canvas units to the others, and shows the guides. Returns
    /// the distance to move them.
    pub fn snap_drag(
        self,
        starts: &HashMap<String, (f32, f32)>,
        dx: f32,
        dy: f32,
        free: bool,
    ) -> (f32, f32) {
        if free || !self.store.with_untracked(|s| s.settings.snap) {
            self.guides.set(Vec::new());
            return (dx, dy);
        }
        let lib = self.library.get_untracked();
        let zoom = self.cam.get_untracked().zoom;
        let (moving, others): (Vec<Rect>, Vec<Rect>) = self.items.with_untracked(|items| {
            let mut moving = Vec::new();
            let mut others = Vec::new();
            for p in items {
                let r = p.rect(lib.get(&p.media_id));
                match starts.get(&p.uid) {
                    Some(&(x, y)) => moving.push(
                        Rect {
                            x: x + dx,
                            y: y + dy,
                            ..r
                        }
                        .bounds(),
                    ),
                    None => others.push(r.bounds()),
                }
            }
            (moving, others)
        });
        let Some(group) = Rect::union(moving) else {
            return (dx, dy);
        };
        let (sx, sy, guides) = arrange::snap(group, &others, 6.0 / zoom);
        self.guides.set(guides);
        (dx + sx, dy + sy)
    }

    pub fn zoom_by(self, factor: f32) {
        self.animate();
        let (cx, cy) = self.visible().center();
        self.cam.update(|c| c.zoom_about(factor, cx, cy));
    }

    pub fn zoom_to(self, zoom: f32) {
        let z = self.cam.get_untracked().zoom;
        self.zoom_by(zoom / z);
    }

    /// Shows all the items, or the selected ones.
    pub fn fit(self, selection_only: bool) {
        self.animate();
        let lib = self.library.get_untracked();
        let sel = self.selection.get_untracked();
        let rects: Vec<Rect> = self.items.with_untracked(|i| {
            i.iter()
                .filter(|p| !selection_only || sel.contains(&p.uid))
                .map(|p| p.rect(lib.get(&p.media_id)).bounds())
                .collect()
        });
        let v = self.visible();
        if let Some(bounds) = Rect::union(rects) {
            let mut cam = Camera::fit(bounds, v.w, v.h, 40.0);
            cam.tx += v.x;
            cam.ty += v.y;
            self.cam.set(cam);
        }
    }

    // The viewer.

    /// Opens the viewer on the selected items, the wall, or a drawer list.
    pub fn open_viewer(self, ids: Vec<String>, index: usize, slideshow: bool) {
        if ids.is_empty() {
            return;
        }
        let index = index.min(ids.len() - 1);
        self.viewer.set(Some(Viewer {
            ids,
            index,
            slideshow,
            info: false,
        }));
    }

    /// Opens the viewer on the wall's items in reading order, at the first selected.
    pub fn view_wall(self, slideshow: bool) {
        let mut items = self.items.get_untracked();
        items.sort_by(|a, b| (a.y + a.x * 0.2).total_cmp(&(b.y + b.x * 0.2)));
        let first = self.selection.get_untracked().first().cloned();
        let index = first
            .and_then(|u| items.iter().position(|p| p.uid == u))
            .unwrap_or(0);
        self.open_viewer(
            items.into_iter().map(|p| p.media_id).collect(),
            index,
            slideshow,
        );
    }

    /// Zooms the viewer's picture by `factor`, about its center; back to fit
    /// at 1 or less.
    pub fn viewer_zoom_by(self, factor: f32) {
        let z = (self.viewer_zoom.get_untracked() * factor).clamp(1.0, 8.0);
        batch(|| {
            if z <= 1.0 {
                self.viewer_pan.set((0.0, 0.0));
            } else {
                let f = z / self.viewer_zoom.get_untracked();
                self.viewer_pan.update(|p| *p = (p.0 * f, p.1 * f));
            }
            self.viewer_zoom.set(z);
        });
    }

    pub fn viewer_fit(self) {
        batch(|| {
            self.viewer_zoom.set(1.0);
            self.viewer_pan.set((0.0, 0.0));
        });
    }

    pub fn viewer_step(self, by: isize) {
        self.viewer_fit();
        self.viewer.update(|v| {
            if let Some(v) = v {
                let n = v.ids.len() as isize;
                v.index = ((v.index as isize + by).rem_euclid(n)) as usize;
            }
        });
    }

    /// Shows or hides the viewer's info panel.
    pub fn toggle_viewer_info(self) {
        self.viewer.update(|v| {
            if let Some(v) = v {
                v.info = !v.info;
            }
        });
    }

    /// The names of the walls a media is on.
    pub fn walls_with(self, media_id: &str) -> Vec<String> {
        self.store.with(|s| {
            s.boards
                .iter()
                .filter(|b| b.items.iter().any(|p| p.media_id == media_id))
                .map(|b| b.name.clone())
                .collect()
        })
    }

    /// Shows the viewer's item at `index`.
    pub fn viewer_go(self, index: usize) {
        self.viewer_fit();
        self.viewer.update(|v| {
            if let Some(v) = v
                && index < v.ids.len()
            {
                v.index = index;
            }
        });
    }

    /// Whether a picture is HDR, as far as known: false until the look,
    /// which asking starts off the main thread, finds it is.
    pub fn is_hdr(self, m: &Media) -> bool {
        if m.kind != Kind::Image {
            return false;
        }
        match self.hdr.with(|h| h.get(&m.id).copied()) {
            Some(known) => known,
            None => {
                untracked(|| self.look_for_hdr(m.clone()));
                false
            }
        }
    }

    /// Looks whether a picture is HDR, once.
    fn look_for_hdr(self, m: Media) {
        if m.kind != Kind::Image || self.hdr.with_untracked(|h| h.contains_key(&m.id)) {
            return;
        }
        // Marked as looked at, so that it is looked at once.
        self.hdr.update(|h| {
            h.insert(m.id.clone(), false);
        });
        self.in_root(move || {
            spawn(async move {
                let path = m.path.clone();
                if let Ok(true) = blocking(move || crate::hdr::photo_is_hdr(&path)).await {
                    self.hdr.update(|h| {
                        h.insert(m.id, true);
                    });
                }
            });
        });
    }

    /// Looks ahead at the viewer's neighbours, so that stepping finds them known.
    pub fn look_around_viewer(self) {
        let around = self.viewer.with_untracked(|v| {
            v.as_ref()
                .map(|v| {
                    let n = v.ids.len();
                    [v.index, (v.index + 1) % n, (v.index + n - 1) % n]
                        .iter()
                        .map(|&i| v.ids[i].clone())
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        });
        for id in around {
            if let Some(m) = self.media(&id) {
                self.look_for_hdr(m);
            }
        }
    }

    pub fn close_viewer(self) {
        self.viewer_fit();
        self.viewer.set(None);
    }

    pub fn toggle_sidebar(self) {
        self.store
            .update(|s| s.settings.sidebar = !s.settings.sidebar);
    }

    pub fn toggle_drawer(self) {
        self.store
            .update(|s| s.settings.drawer = !s.settings.drawer);
    }
}
