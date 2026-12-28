//! Blood tooltip and hover card controllers. Keep one state per mounted trigger.
//! Schedule the returned wake once. Stale wakes cannot reopen a dismissed surface.
use crate::{
    Plasma,
    placement::{Edge, Insets, Placed, PlacementSpec, Rect},
};
use gpui::{Div, ElementId, IntoElement, Role, SharedString, Stateful, div, prelude::*, px};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewKind {
    Tooltip,
    HoverCard,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewEvent {
    Trigger(bool),
    Content(bool),
    Focus(bool),
    Escape,
    Activate,
    Corridor(bool),
    Reset,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wake {
    revision: u64,
    pub delay: Duration,
    open: bool,
}
#[derive(Default)]
pub struct Preview {
    hovered: bool,
    corridor: bool,
    hover_ready: bool,
    inside: bool,
    focused: bool,
    dismissed: bool,
    visible: bool,
    revision: u64,
}
impl Preview {
    pub fn visible(&self) -> bool {
        self.visible
    }
    pub fn in_corridor(trigger: Rect, panel: Rect, x: f32, y: f32) -> bool {
        for r in [trigger, panel] {
            if r.width <= 0.
                || r.height <= 0.
                || ![r.x, r.y, r.width, r.height, r.x + r.width, r.y + r.height]
                    .iter()
                    .all(|f| f.is_finite())
            {
                return false;
            }
        }
        let left = trigger.x.max(panel.x);
        let right = (trigger.x + trigger.width).min(panel.x + panel.width);
        let top = trigger.y.max(panel.y);
        let bottom = (trigger.y + trigger.height).min(panel.y + panel.height);
        (x >= left && x < right && y >= bottom && y < top)
            || (y >= top && y < bottom && x >= right && x < left)
    }
    pub fn update(&mut self, kind: PreviewKind, event: PreviewEvent) -> Option<Wake> {
        self.revision = self.revision.wrapping_add(1);
        match event {
            PreviewEvent::Trigger(on) => {
                self.hovered = on;
                if !on {
                    self.hover_ready = false;
                }
            }
            PreviewEvent::Corridor(on) => {
                self.corridor = on && self.visible && kind == PreviewKind::HoverCard
            }
            PreviewEvent::Activate if kind == PreviewKind::HoverCard && !self.visible => {
                self.visible = true;
                self.dismissed = false;
                return None;
            }
            PreviewEvent::Content(on) => self.inside = on && self.visible,
            PreviewEvent::Focus(on) => self.focused = on,
            PreviewEvent::Escape | PreviewEvent::Activate => {
                self.corridor = false;
                self.hover_ready = false;
                self.visible = false;
                self.inside = false;
                self.dismissed = self.focused || self.hovered;
                return None;
            }
            PreviewEvent::Reset => {
                *self = Self {
                    revision: self.revision,
                    ..Self::default()
                };
                return None;
            }
        }
        if !self.focused && !self.hovered && !self.inside && !self.corridor {
            self.dismissed = false;
        }
        if self.dismissed {
            return None;
        }
        if self.focused {
            self.visible = true;
            return None;
        }
        if kind == PreviewKind::Tooltip {
            self.visible = self.hovered && self.hover_ready;
            if !self.hovered || self.visible {
                return None;
            }
        }
        let open = self.hovered || self.inside;
        if open == self.visible {
            return None;
        }
        let ms = match (open, kind) {
            (false, _) if self.corridor => 500,
            (false, _) => 180,
            (true, PreviewKind::Tooltip) => 500,
            (true, PreviewKind::HoverCard) => 300,
        };
        Some(Wake {
            revision: self.revision,
            delay: Duration::from_millis(ms),
            open,
        })
    }
    pub fn wake(&mut self, wake: Wake) -> bool {
        if wake.revision != self.revision {
            return false;
        }
        self.revision = self.revision.wrapping_add(1);
        self.visible = wake.open;
        self.hover_ready = wake.open && self.hovered;
        if !wake.open {
            self.inside = false;
            self.corridor = false;
        }
        true
    }
    /// Only the panel takes input. The corridor is evaluated from pointer coordinates.
    pub fn bridge(&self, id: impl Into<ElementId>, placed: Placed, _gap: f32) -> Stateful<Div> {
        let r = placed.rect;
        div()
            .id(id)
            .absolute()
            .occlude()
            .left(px(r.x))
            .top(px(r.y))
            .w(px(r.width))
            .h(px(r.height))
    }
    pub fn offer(&self, kind: PreviewKind, anchor: Rect, view: Rect, scale: f32) -> Option<Placed> {
        if !self.visible {
            return None;
        }
        let (edge, gap, size) = match kind {
            PreviewKind::Tooltip => (Edge::Above, 6., (190., 32.)),
            PreviewKind::HoverCard => (Edge::Below, 8., (240., 116.)),
        };
        PlacementSpec {
            edge,
            gap,
            align: crate::placement::Align::End,
            inset: Insets::all(8.),
            scale,
            ..Default::default()
        }
        .place(anchor, view, size)
    }
    pub fn placement(
        &self,
        anchor: Rect,
        viewport: Rect,
        size: (f32, f32),
        gap: f32,
        scale: f32,
    ) -> Option<Placed> {
        if !self.visible {
            return None;
        }
        PlacementSpec {
            gap,
            inset: Insets::all(4.),
            scale,
            ..Default::default()
        }
        .place(anchor, viewport, size)
    }
}
impl Plasma {
    /// Forward focus changes from the trigger and panel controls.
    pub fn hover_card(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        body: impl IntoElement,
    ) -> Stateful<Div> {
        self.panel()
            .p(px(self.space.block))
            .gap(px(self.metrics().gap))
            .border_color(gpui::rgb(self.palette().outline))
            .id(id)
            .role(Role::Group)
            .aria_label(label)
            .child(body)
    }
}
#[cfg(test)]
mod tests {
    use super::{PreviewEvent::*, PreviewKind::*, *};
    #[test]
    fn gap_is_bounded_and_does_not_intercept_neighbors() {
        let a = Rect {
            x: 100.,
            y: 20.,
            width: 60.,
            height: 30.,
        };
        let panel = Rect {
            x: 30.,
            y: 58.,
            width: 130.,
            height: 70.,
        };
        assert!(Preview::in_corridor(a, panel, 110., 54.));
        assert!(!Preview::in_corridor(a, panel, 40., 54.));
        assert!(!Preview::in_corridor(a, panel, 110., 40.));
        let mut p = Preview::default();
        p.update(HoverCard, Activate);
        let t = p.update(HoverCard, Corridor(true)).unwrap();
        assert_eq!(t.delay.as_millis(), 500);
        assert!(p.wake(t));
        assert!(!p.visible());
    }
    #[test]
    fn tooltip_withdraws_without_close_delay() {
        let mut p = Preview::default();
        p.update(Tooltip, Focus(true));
        p.update(Tooltip, Trigger(true));
        let t = p.update(Tooltip, Focus(false)).unwrap();
        assert!(!p.visible());
        assert!(p.wake(t));
        assert!(p.visible());
        assert!(p.update(Tooltip, Trigger(false)).is_none());
        assert!(!p.visible());
    }
    #[test]
    fn leave_and_unmount_cancel_delayed_opens() {
        let mut p = Preview::default();
        let t = p.update(Tooltip, Trigger(true)).unwrap();
        assert_eq!(t.delay.as_millis(), 500);
        p.update(Tooltip, Trigger(false));
        assert!(!p.wake(t));
        let t = p.update(HoverCard, Trigger(true)).unwrap();
        p.update(HoverCard, Reset);
        assert!(!p.wake(t));
        assert!(!p.visible());
    }
    #[test]
    fn keyboard_is_immediate_and_escape_latches_until_exit() {
        let mut p = Preview::default();
        p.update(Tooltip, Focus(true));
        assert!(p.visible());
        p.update(Tooltip, Escape);
        assert_eq!(p.update(Tooltip, Trigger(true)), None);
        p.update(Tooltip, Focus(false));
        assert!(!p.visible());
        p.update(Tooltip, Trigger(false));
        p.update(Tooltip, Focus(true));
        assert!(p.visible());
    }
    #[test]
    fn crossing_gap_cancels_close_and_reuses_collision_solver() {
        let mut p = Preview::default();
        let open = p.update(HoverCard, Trigger(true)).unwrap();
        assert!(p.wake(open));
        let close = p.update(HoverCard, Trigger(false)).unwrap();
        p.update(HoverCard, Content(true));
        assert!(!p.wake(close));
        let view = Rect {
            x: 0.,
            y: 0.,
            width: 320.,
            height: 200.,
        };
        let a = Rect {
            x: 260.,
            y: 160.,
            width: 42.,
            height: 28.,
        };
        let b = p.placement(a, view, (220., 90.), 6., 1.).unwrap();
        assert!(b.flipped && b.rect.x + b.rect.width <= 316.);
        let close = p.update(HoverCard, Content(false)).unwrap();
        assert!(p.wake(close));
        assert!(!p.visible());
    }
}
