//! Arranging items in one click: pure functions over boxes, as Muro's
//! `arrange.go`. Each tool keeps the group where it was.

/// An item's box on the canvas, before it turns by `rot` degrees about its
/// center.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub rot: f32,
}

impl Rect {
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// Whether the point is inside the box, its turn undone.
    pub fn contains(&self, px: f32, py: f32) -> bool {
        let (cx, cy) = self.center();
        let (s, c) = (-self.rot.to_radians()).sin_cos();
        let (dx, dy) = (px - cx, py - cy);
        let (lx, ly) = (dx * c - dy * s, dx * s + dy * c);
        lx.abs() <= self.w / 2.0 && ly.abs() <= self.h / 2.0
    }

    /// The box around the turned box.
    pub fn bounds(&self) -> Rect {
        let (cx, cy) = self.center();
        let (s, c) = self.rot.to_radians().sin_cos();
        let hw = (self.w * c.abs() + self.h * s.abs()) / 2.0;
        let hh = (self.w * s.abs() + self.h * c.abs()) / 2.0;
        Rect {
            x: cx - hw,
            y: cy - hh,
            w: hw * 2.0,
            h: hh * 2.0,
            rot: 0.0,
        }
    }

    pub fn intersects(&self, o: &Rect) -> bool {
        self.x < o.x + o.w && o.x < self.x + self.w && self.y < o.y + o.h && o.y < self.y + self.h
    }

    pub fn union(rects: impl IntoIterator<Item = Rect>) -> Option<Rect> {
        let mut it = rects.into_iter();
        let first = it.next()?;
        let (mut x0, mut y0, mut x1, mut y1) =
            (first.x, first.y, first.x + first.w, first.y + first.h);
        for r in it {
            x0 = x0.min(r.x);
            y0 = y0.min(r.y);
            x1 = x1.max(r.x + r.w);
            y1 = y1.max(r.y + r.h);
        }
        Some(Rect {
            x: x0,
            y: y0,
            w: x1 - x0,
            h: y1 - y0,
            rot: 0.0,
        })
    }
}

/// A box to arrange, with how its height follows its width:
/// `h = w / aspect + w * extra`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Item {
    pub r: Rect,
    pub aspect: f32,
    pub extra: f32,
}

impl Item {
    fn cx(&self) -> f32 {
        self.r.x + self.r.w / 2.0
    }
    fn cy(&self) -> f32 {
        self.r.y + self.r.h / 2.0
    }
    fn with_width(mut self, w: f32) -> Self {
        self.r.w = w;
        self.r.h = w / self.aspect + w * self.extra;
        self
    }
    fn with_height(self, h: f32) -> Self {
        self.with_width(h / (1.0 / self.aspect + self.extra))
    }
}

/// What arranging does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tool {
    Grid,
    Masonry,
    Rows,
    Line,
    Column,
    Circle,
    Fan,
    Pile,
    Scatter,
    SpreadApart,
    AlignLeft,
    AlignCenter,
    AlignRight,
    AlignTop,
    AlignMiddle,
    AlignBottom,
    DistributeH,
    DistributeV,
    SameWidth,
    SameHeight,
    Straighten,
    Tilt,
    Smaller,
    Larger,
}

impl Tool {
    pub const LAYOUTS: [Tool; 9] = [
        Tool::Grid,
        Tool::Masonry,
        Tool::Rows,
        Tool::Line,
        Tool::Column,
        Tool::Circle,
        Tool::Fan,
        Tool::Pile,
        Tool::Scatter,
    ];
    pub const TIDY: [Tool; 7] = [
        Tool::SpreadApart,
        Tool::Straighten,
        Tool::Tilt,
        Tool::SameWidth,
        Tool::SameHeight,
        Tool::Smaller,
        Tool::Larger,
    ];
    pub const ALIGN: [Tool; 8] = [
        Tool::AlignLeft,
        Tool::AlignCenter,
        Tool::AlignRight,
        Tool::AlignTop,
        Tool::AlignMiddle,
        Tool::AlignBottom,
        Tool::DistributeH,
        Tool::DistributeV,
    ];

    /// Its name in English, the key of its translations.
    pub fn english(self) -> &'static str {
        match self {
            Tool::Grid => "Grid",
            Tool::Masonry => "Masonry",
            Tool::Rows => "Rows",
            Tool::Line => "Line",
            Tool::Column => "Column",
            Tool::Circle => "Circle",
            Tool::Fan => "Fan",
            Tool::Pile => "Pile",
            Tool::Scatter => "Scatter",
            Tool::SpreadApart => "Spread Apart",
            Tool::AlignLeft => "Align Left",
            Tool::AlignCenter => "Align Centers",
            Tool::AlignRight => "Align Right",
            Tool::AlignTop => "Align Top",
            Tool::AlignMiddle => "Align Middles",
            Tool::AlignBottom => "Align Bottom",
            Tool::DistributeH => "Distribute Horizontally",
            Tool::DistributeV => "Distribute Vertically",
            Tool::SameWidth => "Same Width",
            Tool::SameHeight => "Same Height",
            Tool::Straighten => "Straighten",
            Tool::Tilt => "Tilt",
            Tool::Smaller => "Smaller",
            Tool::Larger => "Larger",
        }
    }

    /// Its name in the app's language.
    pub fn name(self) -> String {
        crate::i18n::tr(self.english())
    }

    /// Whether it lays the items out anew (and so takes an order).
    pub fn is_layout(self) -> bool {
        Tool::LAYOUTS.contains(&self)
    }
}

/// A small seeded generator (SplitMix64), so arranging is repeatable.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// In [0, 1).
    pub fn f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// A standard normal draw.
    pub fn normal(&mut self) -> f32 {
        let u = self.f32().max(1e-7);
        let v = self.f32();
        (-2.0 * u.ln()).sqrt() * (std::f32::consts::TAU * v).cos()
    }
}

fn bounds(items: &[Item]) -> (f32, f32, f32, f32) {
    let r = Rect::union(items.iter().map(|i| i.r)).unwrap_or_default();
    (r.x, r.y, r.x + r.w, r.y + r.h)
}

fn median(mut v: Vec<f32>) -> f32 {
    v.sort_by(f32::total_cmp);
    v[v.len() / 2]
}

/// Rows of items at height `h`, each row stretched to `width`: the boxes,
/// in order, with their y.
pub fn justified(aspects: &[f32], width: f32, h: f32, gap: f32) -> Vec<Rect> {
    let mut out = Vec::with_capacity(aspects.len());
    let mut y = 0.0;
    let mut start = 0;
    while start < aspects.len() {
        let mut end = start;
        let mut sum = 0.0;
        while end < aspects.len() {
            sum += aspects[end];
            end += 1;
            if sum * h + gap * (end - start - 1) as f32 >= width {
                break;
            }
        }
        let gaps = gap * (end - start - 1) as f32;
        // The last row keeps its height unless it overfills.
        let row_h = if end == aspects.len() && sum * h + gaps < width {
            h
        } else {
            (width - gaps) / sum
        };
        let mut x = 0.0;
        for a in &aspects[start..end] {
            out.push(Rect {
                x,
                y,
                w: a * row_h,
                h: row_h,
                rot: 0.0,
            });
            x += a * row_h + gap;
        }
        y += row_h + gap;
        start = end;
    }
    out
}

fn overlap(a: &Rect, b: &Rect) -> f32 {
    let w = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
    let h = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
    if w <= 0.0 || h <= 0.0 { 0.0 } else { w * h }
}

/// Pushes overlapping items apart, as little as it takes.
fn spread_apart(bs: &mut [Item], gap: f32) {
    for _ in 0..200 {
        let mut moved = false;
        for i in 0..bs.len() {
            for j in i + 1..bs.len() {
                let (a, b) = (bs[i].r, bs[j].r);
                let ox = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x) + gap;
                let oy = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y) + gap;
                if ox <= 0.0 || oy <= 0.0 {
                    continue;
                }
                moved = true;
                if ox < oy {
                    let d = if bs[i].cx() < bs[j].cx() {
                        ox / 2.0
                    } else {
                        -ox / 2.0
                    };
                    bs[i].r.x -= d;
                    bs[j].r.x += d;
                } else {
                    let d = if bs[i].cy() < bs[j].cy() {
                        oy / 2.0
                    } else {
                        -oy / 2.0
                    };
                    bs[i].r.y -= d;
                    bs[j].r.y += d;
                }
            }
        }
        if !moved {
            break;
        }
    }
}

/// Moves the items as `tool` says, around where they are, in their order,
/// with `gap` between them.
pub fn arrange(tool: Tool, input: &[Item], gap: f32, seed: u64) -> Vec<Item> {
    let mut bs = input.to_vec();
    let n = bs.len();
    if n == 0 {
        return bs;
    }
    let (x0, y0, x1, y1) = bounds(&bs);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let straight = |bs: &mut Vec<Item>| bs.iter_mut().for_each(|b| b.r.rot = 0.0);
    let recenter = |bs: &mut Vec<Item>| {
        let (a, b, c, d) = bounds(bs);
        let (dx, dy) = (cx - (a + c) / 2.0, cy - (b + d) / 2.0);
        for item in bs.iter_mut() {
            item.r.x += dx;
            item.r.y += dy;
        }
    };
    let widths = || median(bs.iter().map(|b| b.r.w).collect());
    let heights = || median(bs.iter().map(|b| b.r.h).collect());
    match tool {
        Tool::Grid => {
            let cell = widths();
            straight(&mut bs);
            let cols = ((n as f32 * 1.3).sqrt().ceil() as usize).max(1);
            for (i, b) in bs.iter_mut().enumerate() {
                *b = if b.aspect >= 1.0 {
                    b.with_width(cell)
                } else {
                    b.with_height(cell)
                };
                let (r, c) = (i / cols, i % cols);
                b.r.x = c as f32 * (cell + gap) + (cell - b.r.w) / 2.0;
                b.r.y = r as f32 * (cell + gap) + (cell - b.r.h) / 2.0;
            }
            recenter(&mut bs);
        }
        Tool::Masonry => {
            let w = widths();
            straight(&mut bs);
            let cols = ((n as f32 * 0.8).sqrt().round() as usize).max(1);
            let mut hs = vec![0.0_f32; cols];
            for b in bs.iter_mut() {
                let c = (0..cols)
                    .min_by(|&a, &z| hs[a].total_cmp(&hs[z]))
                    .unwrap_or(0);
                *b = b.with_width(w);
                b.r.x = c as f32 * (w + gap);
                b.r.y = hs[c];
                hs[c] += b.r.h + gap;
            }
            recenter(&mut bs);
        }
        Tool::Rows => {
            let h = heights();
            straight(&mut bs);
            let area: f32 = bs.iter().map(|b| b.r.w * b.r.h).sum();
            let aspects: Vec<f32> = bs.iter().map(|b| b.r.w / b.r.h.max(1e-3)).collect();
            let rows = justified(&aspects, area.sqrt() * 1.5, h, gap);
            for (b, r) in bs.iter_mut().zip(rows) {
                *b = b.with_height(r.h);
                b.r.x = r.x + (r.w - b.r.w) / 2.0;
                b.r.y = r.y;
            }
            recenter(&mut bs);
        }
        Tool::Line => {
            let h = heights();
            straight(&mut bs);
            let mut x = 0.0;
            for b in bs.iter_mut() {
                *b = b.with_height(h);
                b.r.x = x;
                b.r.y = 0.0;
                x += b.r.w + gap;
            }
            recenter(&mut bs);
        }
        Tool::Column => {
            let w = widths();
            straight(&mut bs);
            let mut y = 0.0;
            for b in bs.iter_mut() {
                *b = b.with_width(w);
                b.r.x = 0.0;
                b.r.y = y;
                y += b.r.h + gap;
            }
            recenter(&mut bs);
        }
        Tool::Circle => {
            let w = widths();
            let radius = (n as f32 * (w + gap) / std::f32::consts::TAU).max(w);
            for (i, b) in bs.iter_mut().enumerate() {
                *b = b.with_width(w);
                b.r.rot = 0.0;
                if n == 1 {
                    b.r.x = cx - b.r.w / 2.0;
                    b.r.y = cy - b.r.h / 2.0;
                    continue;
                }
                let a = std::f32::consts::TAU * i as f32 / n as f32 - std::f32::consts::FRAC_PI_2;
                b.r.x = cx + radius * a.cos() - b.r.w / 2.0;
                b.r.y = cy + radius * a.sin() - b.r.h / 2.0;
            }
        }
        Tool::Fan => {
            let w = widths();
            let spread = ((n as f32 - 1.0) * 9.0).min(70.0);
            for (i, b) in bs.iter_mut().enumerate() {
                *b = b.with_width(w);
                let t = if n > 1 {
                    i as f32 / (n - 1) as f32
                } else {
                    0.5
                };
                let a = (t - 0.5) * spread;
                let pr = w * 2.2;
                b.r.x = cx + pr * a.to_radians().sin() - b.r.w / 2.0;
                b.r.y = cy - pr * a.to_radians().cos() + pr - b.r.h / 2.0;
                b.r.rot = a;
            }
        }
        Tool::Pile => {
            let w = widths();
            let mut rng = Rng::new(seed.wrapping_add(11));
            for b in bs.iter_mut() {
                *b = b.with_width(w);
                b.r.x = cx - b.r.w / 2.0 + rng.normal() * 6.0;
                b.r.y = cy - b.r.h / 2.0 + rng.normal() * 6.0;
                b.r.rot = rng.f32() * 16.0 - 8.0;
            }
        }
        Tool::Scatter => {
            let mut rng = Rng::new(seed.wrapping_add(13));
            let area: f32 = bs.iter().map(|b| (b.r.w + gap) * (b.r.h + gap)).sum();
            let side = area.sqrt() * 1.35;
            let mut placed: Vec<Rect> = Vec::new();
            for b in bs.iter_mut() {
                let mut best = b.r;
                let mut best_over = f32::MAX;
                for _ in 0..24 {
                    let mut c = b.r;
                    c.x = cx - side / 2.0 + rng.f32() * (side - b.r.w).max(0.0);
                    c.y = cy - side / 2.0 + rng.f32() * (side - b.r.h).max(0.0);
                    let over: f32 = placed.iter().map(|p| overlap(&c, p)).sum();
                    if over < best_over {
                        best = c;
                        best_over = over;
                    }
                    if over == 0.0 {
                        break;
                    }
                }
                best.rot = rng.f32() * 10.0 - 5.0;
                placed.push(best);
                b.r = best;
            }
        }
        Tool::SpreadApart => spread_apart(&mut bs, gap),
        Tool::AlignLeft => bs.iter_mut().for_each(|b| b.r.x = x0),
        Tool::AlignCenter => bs.iter_mut().for_each(|b| b.r.x = cx - b.r.w / 2.0),
        Tool::AlignRight => bs.iter_mut().for_each(|b| b.r.x = x1 - b.r.w),
        Tool::AlignTop => bs.iter_mut().for_each(|b| b.r.y = y0),
        Tool::AlignMiddle => bs.iter_mut().for_each(|b| b.r.y = cy - b.r.h / 2.0),
        Tool::AlignBottom => bs.iter_mut().for_each(|b| b.r.y = y1 - b.r.h),
        Tool::DistributeH | Tool::DistributeV if n >= 3 => {
            let horizontal = tool == Tool::DistributeH;
            let mut idx: Vec<usize> = (0..n).collect();
            idx.sort_by(|&a, &b| {
                if horizontal {
                    bs[a].cx().total_cmp(&bs[b].cx())
                } else {
                    bs[a].cy().total_cmp(&bs[b].cy())
                }
            });
            let total: f32 = bs
                .iter()
                .map(|b| if horizontal { b.r.w } else { b.r.h })
                .sum();
            let span = if horizontal { x1 - x0 } else { y1 - y0 };
            let space = (span - total) / (n - 1) as f32;
            let mut pos = if horizontal { x0 } else { y0 };
            for i in idx {
                if horizontal {
                    bs[i].r.x = pos;
                    pos += bs[i].r.w + space;
                } else {
                    bs[i].r.y = pos;
                    pos += bs[i].r.h + space;
                }
            }
        }
        Tool::DistributeH | Tool::DistributeV => {}
        Tool::SameWidth | Tool::SameHeight => {
            let size = if tool == Tool::SameWidth {
                widths()
            } else {
                heights()
            };
            for b in bs.iter_mut() {
                let (c, m) = (b.cx(), b.cy());
                *b = if tool == Tool::SameWidth {
                    b.with_width(size)
                } else {
                    b.with_height(size)
                };
                b.r.x = c - b.r.w / 2.0;
                b.r.y = m - b.r.h / 2.0;
            }
        }
        Tool::Straighten => straight(&mut bs),
        Tool::Tilt => {
            let mut rng = Rng::new(seed.wrapping_add(17));
            bs.iter_mut().for_each(|b| b.r.rot = rng.f32() * 8.0 - 4.0);
        }
        Tool::Smaller | Tool::Larger => {
            let f = if tool == Tool::Larger { 1.25 } else { 0.8 };
            for b in bs.iter_mut() {
                let (c, m) = (b.cx(), b.cy());
                *b = b.with_width(b.r.w * f);
                b.r.x = cx + (c - cx) * f - b.r.w / 2.0;
                b.r.y = cy + (m - cy) * f - b.r.h / 2.0;
            }
        }
    }
    bs
}

/// A line items line up on while one is dragged: vertical at `x = at`
/// (horizontal at `y = at`), from `from` to `to` along it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Guide {
    pub vertical: bool,
    pub at: f32,
    pub from: f32,
    pub to: f32,
}

/// How far to move `moving` so its edges or center meet those of `others`
/// within `threshold`, and the guides to show where they meet.
pub fn snap(moving: Rect, others: &[Rect], threshold: f32) -> (f32, f32, Vec<Guide>) {
    let xs = |r: &Rect| [r.x, r.x + r.w / 2.0, r.x + r.w];
    let ys = |r: &Rect| [r.y, r.y + r.h / 2.0, r.y + r.h];
    let best = |mine: [f32; 3], theirs: &dyn Fn(&Rect) -> [f32; 3]| {
        let mut best: Option<f32> = None;
        for o in others {
            for t in theirs(o) {
                for m in mine {
                    let d = t - m;
                    if d.abs() <= threshold && best.is_none_or(|b| d.abs() < b.abs()) {
                        best = Some(d);
                    }
                }
            }
        }
        best
    };
    let dx = best(xs(&moving), &xs).unwrap_or(0.0);
    let dy = best(ys(&moving), &ys).unwrap_or(0.0);
    let moved = Rect {
        x: moving.x + dx,
        y: moving.y + dy,
        ..moving
    };
    let mut guides = Vec::new();
    let near = |a: f32, b: f32| (a - b).abs() < 0.5;
    for line in xs(&moved) {
        let matching: Vec<&Rect> = others
            .iter()
            .filter(|o| xs(o).iter().any(|&t| near(t, line)))
            .collect();
        if !matching.is_empty() {
            let from = matching.iter().map(|o| o.y).fold(moved.y, f32::min);
            let to = matching
                .iter()
                .map(|o| o.y + o.h)
                .fold(moved.y + moved.h, f32::max);
            guides.push(Guide {
                vertical: true,
                at: line,
                from,
                to,
            });
        }
    }
    for line in ys(&moved) {
        let matching: Vec<&Rect> = others
            .iter()
            .filter(|o| ys(o).iter().any(|&t| near(t, line)))
            .collect();
        if !matching.is_empty() {
            let from = matching.iter().map(|o| o.x).fold(moved.x, f32::min);
            let to = matching
                .iter()
                .map(|o| o.x + o.w)
                .fold(moved.x + moved.w, f32::max);
            guides.push(Guide {
                vertical: false,
                at: line,
                from,
                to,
            });
        }
    }
    (dx, dy, guides)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<Item> {
        (0..7)
            .map(|i| {
                let aspect = [1.5, 0.75, 1.0, 1.33][i % 4];
                let w = 200.0 + 20.0 * i as f32;
                Item {
                    r: Rect {
                        x: i as f32 * 37.0,
                        y: i as f32 * 11.0,
                        w,
                        h: w / aspect,
                        rot: 3.0,
                    },
                    aspect,
                    extra: 0.0,
                }
            })
            .collect()
    }

    fn center(bs: &[Item]) -> (f32, f32) {
        let (a, b, c, d) = bounds(bs);
        ((a + c) / 2.0, (b + d) / 2.0)
    }

    #[test]
    fn layouts_keep_the_center_and_the_aspect() {
        let input = items();
        for tool in [
            Tool::Grid,
            Tool::Masonry,
            Tool::Rows,
            Tool::Line,
            Tool::Column,
        ] {
            let out = arrange(tool, &input, 16.0, 1);
            let (a, b) = (center(&input), center(&out));
            assert!(
                (a.0 - b.0).abs() < 0.5 && (a.1 - b.1).abs() < 0.5,
                "{tool:?} moved the group"
            );
            for (i, o) in input.iter().zip(&out) {
                assert!(
                    (o.r.w / o.r.h - i.aspect).abs() < 0.01,
                    "{tool:?} changed an aspect"
                );
                assert_eq!(o.r.rot, 0.0, "{tool:?} left an item turned");
            }
        }
    }

    #[test]
    fn grid_and_spread_apart_leave_no_overlap() {
        for tool in [Tool::Grid, Tool::Masonry, Tool::SpreadApart, Tool::Line] {
            let out = arrange(tool, &items(), 8.0, 1);
            for i in 0..out.len() {
                for j in i + 1..out.len() {
                    assert!(
                        overlap(&out[i].r, &out[j].r) < 1.0,
                        "{tool:?}: {i} and {j} overlap"
                    );
                }
            }
        }
    }

    #[test]
    fn align_and_distribute() {
        let out = arrange(Tool::AlignLeft, &items(), 0.0, 0);
        assert!(out.iter().all(|b| b.r.x == out[0].r.x));
        // Apart, so the order by left edge is the order by center.
        let apart: Vec<Item> = items()
            .into_iter()
            .enumerate()
            .map(|(i, mut b)| {
                b.r.x = i as f32 * 400.0 + (i % 3) as f32 * 50.0;
                b
            })
            .collect();
        let out = arrange(Tool::DistributeH, &apart, 0.0, 0);
        let mut xs: Vec<_> = out.iter().map(|b| (b.r.x, b.r.x + b.r.w)).collect();
        xs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let gaps: Vec<f32> = xs.windows(2).map(|w| w[1].0 - w[0].1).collect();
        assert!(gaps.iter().all(|g| (g - gaps[0]).abs() < 0.01), "{gaps:?}");
    }

    #[test]
    fn snapping_meets_the_nearest_edge_and_shows_guides() {
        let other = Rect {
            x: 100.0,
            y: 0.0,
            w: 50.0,
            h: 50.0,
            rot: 0.0,
        };
        // The left edge 3 short of the other's right edge, tops 2 apart.
        let moving = Rect {
            x: 147.0,
            y: 2.0,
            w: 40.0,
            h: 40.0,
            rot: 0.0,
        };
        let (dx, dy, guides) = snap(moving, &[other], 6.0);
        assert_eq!((dx, dy), (3.0, -2.0));
        assert!(guides.iter().any(|g| g.vertical && g.at == 150.0));
        assert!(guides.iter().any(|g| !g.vertical && g.at == 0.0));
        // Too far: nothing moves.
        let (dx, dy, guides) = snap(
            Rect {
                x: 300.0,
                y: 300.0,
                ..moving
            },
            &[other],
            6.0,
        );
        assert_eq!((dx, dy, guides.len()), (0.0, 0.0, 0));
    }

    #[test]
    fn scatter_is_repeatable() {
        assert_eq!(
            arrange(Tool::Scatter, &items(), 8.0, 42),
            arrange(Tool::Scatter, &items(), 8.0, 42)
        );
    }

    #[test]
    fn turned_boxes_contain_their_center_and_not_their_corner() {
        let r = Rect {
            x: 0.0,
            y: 0.0,
            w: 100.0,
            h: 20.0,
            rot: 45.0,
        };
        assert!(r.contains(50.0, 10.0));
        assert!(!r.contains(1.0, 1.0));
    }
}
