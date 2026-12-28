//! Application-controlled drawer geometry and input, in logical pixels.
//! The host owns visibility, capture, rendering and focus restoration.
use crate::placement::{Rect, Side};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawerEdge {
    Start,
    End,
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy)]
pub struct DrawerSpec {
    pub edge: DrawerEdge,
    pub rtl: bool,
    /// Positive fractions up to one. Unused entries may be zero.
    pub snap_points: [f32; 4],
}
impl Default for DrawerSpec {
    fn default() -> Self {
        Self {
            edge: DrawerEdge::Bottom,
            rtl: false,
            snap_points: [0.5, 1., 0., 0.],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawerEvent {
    None,
    Preview,
    Snap(usize),
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragKind {
    Start,
    Move,
    End,
    Cancel,
}

#[derive(Debug, Clone, Copy)]
struct Drag {
    pointer: u64,
    start: f32,
    from: f32,
}

#[derive(Debug, Clone)]
pub struct Drawer {
    side: Side,
    viewport: Rect,
    fractions: [f32; 4],
    count: usize,
    index: usize,
    preview: f32,
    drag: Option<Drag>,
}

const ZERO: Rect = Rect {
    x: 0.,
    y: 0.,
    width: 0.,
    height: 0.,
};
fn valid(v: Rect) -> bool {
    [v.x, v.y, v.width, v.height]
        .into_iter()
        .all(|n| n.abs() <= 1e30)
        && v.x + v.width > v.x
        && v.y + v.height > v.y
}

impl Drawer {
    /// Opens at the largest valid snap. Empty lists fall back to full extent.
    pub fn new(spec: DrawerSpec, viewport: Rect) -> Self {
        let side = match (spec.edge, spec.rtl) {
            (DrawerEdge::Start, false) | (DrawerEdge::End, true) => Side::Left,
            (DrawerEdge::Start, true) | (DrawerEdge::End, false) => Side::Right,
            (DrawerEdge::Top, _) => Side::Top,
            (DrawerEdge::Bottom, _) => Side::Bottom,
        };
        let mut fractions = [0.; 4];
        let mut count = 0;
        for value in spec.snap_points {
            if value > 0. && value <= 1. && !fractions[..count].contains(&value) {
                fractions[count] = value;
                count += 1;
            }
        }
        if count == 0 {
            fractions[0] = 1.;
            count = 1;
        }
        fractions[..count].sort_unstable_by(f32::total_cmp);
        let mut drawer = Self {
            side,
            viewport: ZERO,
            fractions,
            count,
            index: count - 1,
            preview: 0.,
            drag: None,
        };
        drawer.resize(viewport);
        drawer
    }
    fn extent(&self) -> f32 {
        match self.side {
            Side::Left | Side::Right => self.viewport.width,
            Side::Top | Side::Bottom => self.viewport.height,
        }
    }
    pub fn snap_count(&self) -> usize {
        self.count
    }
    pub fn snap(&self) -> usize {
        self.index
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub fn pointer(&self) -> Option<u64> {
        self.drag.map(|d| d.pointer)
    }
    pub fn size(&self) -> f32 {
        self.preview
    }
    pub fn snap_point(&self, index: usize) -> f32 {
        if index < self.count {
            self.fractions[index] * self.extent()
        } else {
            0.
        }
    }
    fn rect_for(&self, size: f32) -> Rect {
        let v = self.viewport;
        match self.side {
            Side::Left => Rect { width: size, ..v },
            Side::Right => Rect {
                x: v.x + v.width - size,
                width: size,
                ..v
            },
            Side::Top => Rect { height: size, ..v },
            Side::Bottom => Rect {
                y: v.y + v.height - size,
                height: size,
                ..v
            },
        }
    }
    pub fn snap_bounds(&self, index: usize) -> Rect {
        if index < self.count {
            self.rect_for(self.snap_point(index))
        } else {
            ZERO
        }
    }
    pub fn bounds(&self) -> Rect {
        self.rect_for(self.preview)
    }

    /// Only a changed, valid viewport interrupts a drag.
    pub fn resize(&mut self, viewport: Rect) -> bool {
        if viewport == self.viewport || !valid(viewport) {
            return false;
        }
        self.viewport = viewport;
        self.drag = None;
        self.preview = self.snap_point(self.index);
        true
    }
    pub fn snap_to(&mut self, index: usize) -> DrawerEvent {
        if index >= self.count {
            return DrawerEvent::None;
        }
        let active = self.drag.take().is_some();
        let before = self.preview;
        self.preview = self.snap_point(index);
        if self.index != index {
            self.index = index;
            DrawerEvent::Snap(index)
        } else if active || before != self.preview {
            DrawerEvent::Preview
        } else {
            DrawerEvent::None
        }
    }
    pub fn cancel(&mut self) -> DrawerEvent {
        self.drag = None;
        self.snap_to(self.index)
    }
    fn commit(&mut self, before: f32) -> DrawerEvent {
        self.drag = None;
        if self.preview < self.snap_point(0) * 0.5 {
            self.preview = self.snap_point(self.index);
            return DrawerEvent::Close;
        }
        // Strict comparison gives an exact tie to the smaller snap.
        let distance = |i| (self.preview - self.snap_point(i)).abs();
        let mut best = 0;
        for i in 1..self.count {
            if distance(i) < distance(best) {
                best = i;
            }
        }
        self.preview = before;
        self.snap_to(best)
    }

    /// Only the capturing pointer can move or release the drawer. Restarting
    /// that pointer rebases motion on the current preview.
    pub fn drag(&mut self, kind: DragKind, pointer: u64, x: f32, y: f32) -> DrawerEvent {
        if self.pointer().is_some_and(|id| id != pointer) {
            return DrawerEvent::None;
        }
        let axis = match self.side {
            Side::Left => x,
            Side::Right => -x,
            Side::Top => y,
            Side::Bottom => -y,
        };
        let finite = x.is_finite() && y.is_finite();
        if kind == DragKind::Start {
            if finite && self.extent() > 0. {
                self.drag = Some(Drag {
                    pointer,
                    start: axis,
                    from: self.preview,
                });
            }
            return DrawerEvent::None;
        }
        let Some(active) = self.drag else {
            return DrawerEvent::None;
        };
        if kind == DragKind::Cancel || !finite {
            return self.cancel();
        }
        let before = self.preview;
        self.preview = (active.from + (axis - active.start)).clamp(0., self.extent());
        if kind == DragKind::End {
            self.commit(before)
        } else if self.preview != before {
            DrawerEvent::Preview
        } else {
            DrawerEvent::None
        }
    }

    /// GPUI key names. Pass the keystroke's modifiers.modified() flag.
    pub fn key(&mut self, key: &str, modified: bool) -> DrawerEvent {
        if modified || self.dragging() {
            return DrawerEvent::None;
        }
        let target = match (key, self.side) {
            ("escape", _) => return DrawerEvent::Close,
            ("home", _) => 0,
            ("end", _) => self.count - 1,
            ("left", Side::Right)
            | ("right", Side::Left)
            | ("up", Side::Bottom)
            | ("down", Side::Top) => self.index + 1,
            ("left", Side::Left)
            | ("right", Side::Right)
            | ("up", Side::Top)
            | ("down", Side::Bottom) => self.index.saturating_sub(1),
            _ => return DrawerEvent::None,
        };
        self.snap_to(target)
    }
}

impl crate::Plasma {
    /// Full-viewport barrier for the active modal plane. Mount the panel inside it.
    pub fn drawer_scrim(self) -> gpui::Div {
        use gpui::prelude::*;
        gpui::div()
            .absolute()
            .inset_0()
            .occlude()
            .bg(gpui::rgba(crate::layer::scrim_alpha(
                self.palette().background,
            )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use DragKind::*;
    use DrawerEvent::{Close, None, Preview, Snap};
    const VP: Rect = Rect {
        x: 10.,
        y: 20.,
        width: 400.,
        height: 300.,
    };
    #[test]
    fn sorted_unique_snaps_and_fallback() {
        let d = Drawer::new(
            DrawerSpec {
                snap_points: [0.75, 0.25, 0.5, 0.25],
                ..Default::default()
            },
            VP,
        );
        assert_eq!((d.snap_count(), d.snap(), d.size()), (3, 2, 225.));
        assert_eq!(
            d.snap_bounds(0),
            Rect {
                y: 245.,
                height: 75.,
                ..VP
            }
        );
        assert_eq!(d.snap_bounds(3), ZERO);
        assert_eq!(d.snap_point(usize::MAX), 0.);
        let mut d = Drawer::new(
            DrawerSpec {
                snap_points: [f32::NAN, -1., 1.1, f32::INFINITY],
                ..Default::default()
            },
            ZERO,
        );
        d.drag(Start, 1, 0., 0.);
        assert!(!d.dragging());
        assert_eq!(d.bounds(), ZERO);
        assert!(d.resize(VP));
        assert_eq!(d.snap_count(), 1);
        assert_eq!(d.bounds(), VP);
    }
    #[test]
    fn arrows_and_drags_follow_the_physical_edge() {
        use DrawerEdge::*;
        for rtl in [true, false] {
            for (edge, outward, inward, x, y) in [
                (if rtl { End } else { Start }, "left", "right", 200., -900.),
                (if rtl { Start } else { End }, "right", "left", -200., 900.),
                (Top, "up", "down", 900., 150.),
                (Bottom, "down", "up", -900., -150.),
            ] {
                let mut d = Drawer::new(
                    DrawerSpec {
                        edge,
                        rtl,
                        ..Default::default()
                    },
                    VP,
                );
                assert_eq!(d.key(outward, true), None);
                assert_eq!(d.key(outward, false), Snap(0));
                assert_eq!(d.key(inward, false), Snap(1));
                assert_eq!(d.key("home", false), Snap(0));
                d.drag(DragKind::Start, 1, 0., 0.);
                assert_eq!(d.drag(DragKind::End, 1, x, y), Snap(1));
                assert_eq!(d.bounds(), VP);
                assert_eq!(d.key("end", false), None);
                assert_eq!(d.key("escape", false), Close);
            }
        }
    }
    #[test]
    fn capture_restart_abort_and_resize() {
        let mut d = Drawer::new(Default::default(), VP);
        d.drag(Start, 7, 0., 0.);
        assert_eq!(d.drag(Move, 7, 0., 40.), Preview);
        d.drag(Start, 7, 0., 90.);
        d.drag(Move, 7, 0., 100.);
        assert_eq!(d.size(), 250.);
        assert_eq!(d.key("escape", false), None);
        assert_eq!(d.drag(End, 8, 0., 300.), None);
        assert!(!d.resize(ZERO));
        assert!(!d.resize(VP));
        assert_eq!(d.pointer(), Some(7));
        assert_eq!(d.drag(Move, 7, f32::NAN, 0.), Preview);
        assert_eq!(d.size(), 300.);
        d.drag(Start, 1, 0., 0.);
        d.drag(Move, 1, 0., 200.);
        assert!(d.resize(Rect { height: 600., ..VP }));
        assert!(!d.dragging());
        assert_eq!(d.size(), 600.);
    }
    #[test]
    fn tie_and_strict_close_threshold_preserve_committed_snap() {
        let mut d = Drawer::new(Default::default(), VP);
        d.drag(Start, 0, 0., 0.);
        assert_eq!(d.drag(End, 0, 0., 75.), Snap(0));
        d.drag(Start, 0, 0., 0.);
        assert_eq!(d.drag(Move, 0, 0., 75.), Preview);
        assert_eq!(d.drag(End, 0, 0., 75.), Preview);
        d.drag(Start, 0, 0., 0.);
        assert_eq!(d.drag(End, 0, 0., 76.), Close);
        assert_eq!((d.snap(), d.size()), (0, 150.));
    }
}
