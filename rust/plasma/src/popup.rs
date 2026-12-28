//! Append detached surfaces to RootView after the base content. A Portal
//! captures its opening scope, never the scope active on a later redraw.
mod managed;
use crate::{
    Action, Plasma,
    placement::{Align, Placed, PlacementSpec, Rect, Side, place},
    root::{RootView, Scope},
};
use gpui::{
    App, Axis, Div, ElementId, FocusHandle, Orientation, Pixels, Role, SharedString, Size,
    Stateful, Window, div, prelude::*, px, rgb, transparent_black,
};
pub use managed::popover::*;
pub use managed::{ManagedPopup, PopupOpen};
#[derive(Clone, Copy)]
pub struct Portal {
    pub host: u64,
    pub origin: u64,
    pub owner: Scope,
}
impl Portal {
    /// Render the managed modal only in its owning layer. RootView handles
    /// scope entry and restoration. A stale callback never constructs a dialog.
    pub fn trap<T: Copy + Eq>(
        self,
        root: &RootView<T>,
        host: u64,
        declared: &[u64],
        id: u64,
        dialog: impl FnOnce() -> Div,
    ) -> Div {
        if self.accepts(root, host, declared, id, true) {
            dialog()
        } else {
            div()
        }
    }

    /// Append after the origin, outside its clipping subtree. The positioning
    /// surface owns its bounds. No full-window blocker is introduced here.
    pub fn render<T: Copy + Eq>(
        self,
        root: &RootView<T>,
        host: u64,
        declared: &[u64],
        id: u64,
        stack: Div,
        body: impl FnOnce() -> Div,
    ) -> Div {
        if self.accepts(root, host, declared, id, false) {
            stack.child(body())
        } else {
            stack
        }
    }

    /// The host supplies the IDs already declared in its root stack this frame.
    pub fn accepts<T: Copy + Eq>(
        self,
        root: &RootView<T>,
        host: u64,
        declared: &[u64],
        id: u64,
        modal: bool,
    ) -> bool {
        host != 0
            && self.host == host
            && self.origin != 0
            && self.origin != host
            && id != 0
            && id != host
            && root.owns(self.owner)
            && declared.contains(&self.origin)
            && !declared.contains(&id)
            && if modal {
                root.depth() > 0 && self.owner.key() == id
            } else {
                root.depth() == 0
            }
    }
}

pub struct Popup {
    pub portal: Portal,
    pub trigger: FocusHandle,
}
impl Popup {
    pub fn open(
        portal: Portal,
        trigger: &FocusHandle,
        first: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        first.focus(window, cx);
        Self {
            portal,
            trigger: trigger.clone(),
        }
    }
    /// Use the most recent GPUI layout in window coordinates and the current
    /// display scale. A stale or clipped origin cannot produce a destination.
    pub fn position<T: Copy + Eq>(
        &self,
        root: &RootView<T>,
        current: Option<&FocusHandle>,
        anchor: Option<gpui::Bounds<Pixels>>,
        mut spec: PlacementSpec,
        extent: (f32, f32),
        window: &Window,
    ) -> Option<Placed> {
        if !root.owns(self.portal.owner) || current != Some(&self.trigger) {
            return None;
        }
        let viewport = window.viewport_size();
        let area = Rect {
            x: 0.,
            y: 0.,
            width: viewport.width.into(),
            height: viewport.height.into(),
        };
        spec.scale = window.scale_factor();
        spec.at(
            anchor.map(|b| Rect {
                x: b.origin.x.into(),
                y: b.origin.y.into(),
                width: b.size.width.into(),
                height: b.size.height.into(),
            }),
            area,
            extent,
        )
    }
    /// A removed or replaced opener must not reclaim focus from its successor.
    pub fn close_if_current<T: Copy + Eq>(
        self,
        root: &RootView<T>,
        current: Option<&FocusHandle>,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        if !root.owns(self.portal.owner) || current != Some(&self.trigger) {
            return false;
        }
        self.close(window, cx);
        true
    }
    pub fn close(self, window: &mut Window, cx: &mut App) {
        self.trigger.focus(window, cx);
    }
}

impl Plasma {
    /// Supply a window-relative trigger rectangle and the desired panel extent.
    pub fn popover(
        self,
        anchor: Rect,
        extent: (f32, f32),
        viewport: Size<Pixels>,
        side: Side,
        align: Align,
        rtl: bool,
    ) -> Div {
        let area = Rect {
            x: 0.,
            y: 0.,
            width: viewport.width.into(),
            height: viewport.height.into(),
        };
        let b = place(
            anchor,
            extent,
            area,
            side,
            align,
            rtl,
            self.space.tight,
            self.space.tight,
        )
        .bounds;
        self.placed_panel(b)
    }
    /// Render a resolved offer without repeating collision detection.
    pub fn placed_panel(self, b: Rect) -> Div {
        if b.width <= 0. || b.height <= 0. {
            return div().hidden();
        }
        let p = self.palette();
        self.panel()
            .absolute()
            .left(px(b.x))
            .top(px(b.y))
            .w(px(b.width))
            .h(px(b.height))
            .bg(rgb(p.control))
            .border_color(rgb(p.outline))
            .p(px(self.space.tight))
            .gap_0()
            .occlude()
            .overflow_hidden()
    }
    /// Two distinct Tab stops. Keep the menu handle to restore focus after dismissal.
    pub fn dropdown_button(
        self,
        id: &'static str,
        label: impl Into<SharedString>,
        menu_label: impl Into<SharedString>,
        enabled: bool,
        trigger: &FocusHandle,
        activate: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
        open: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Div {
        self.row()
            .gap(px(self.space.tight))
            .child(
                self.button((id, 0usize), label, Action::Primary, enabled)
                    .on_click(activate),
            )
            .child(
                self.button((id, 1usize), menu_label, Action::Secondary, enabled)
                    .track_focus(trigger)
                    .on_click(open),
            )
    }

    /// Anchor a vertical menu to the logical start of its opener.
    pub fn dropdown(
        self,
        id: impl Into<ElementId>,
        anchor: Rect,
        viewport: Size<Pixels>,
        width: f32,
        rows: usize,
        rtl: bool,
    ) -> Stateful<Div> {
        let inset = self.space.tight + 1.;
        self.popover(
            anchor,
            (width, self.metrics().control * rows as f32 + 2. * inset),
            viewport,
            Side::Bottom,
            Align::Start,
            rtl,
        )
        .id(id)
        .role(Role::Menu)
        .overflow_y_scroll()
    }
    pub fn menu_item(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        enabled: bool,
    ) -> gpui::base::Button {
        self.button(id, label, Action::Secondary, enabled)
            .role(Role::MenuItem)
            .w_full()
            .justify_start()
            .border_color(transparent_black())
    }
    pub fn tooltip(
        self,
        id: impl Into<ElementId>,
        description: impl Into<SharedString>,
    ) -> Stateful<Div> {
        let p = self.palette();
        div()
            .id(id)
            .bg(rgb(p.control))
            .border_1()
            .border_color(rgb(p.outline))
            .rounded(px(self.corners.control))
            .overflow_hidden()
            .px(px(self.space.inline_gap))
            .py(px(self.space.stack))
            .child(self.label(description).text_size(px(self.scale.caption)))
    }
    /// Decorative rules stay out of the scene tree. A meaningful rule is a
    /// non-interactive AccessKit Splitter with explicit orientation.
    pub fn rule(self, id: impl Into<ElementId>, axis: Axis, meaningful: bool) -> Stateful<Div> {
        let horizontal = axis == Axis::Horizontal;
        let line = if horizontal {
            self.separator()
        } else {
            div()
                .h_full()
                .w(px(self.space.seam))
                .flex_none()
                .bg(rgb(self.palette().border))
        };
        line.id(id).when(meaningful, |d| {
            d.role(Role::Splitter).aria_orientation(if horizontal {
                Orientation::Horizontal
            } else {
                Orientation::Vertical
            })
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn modal_destination_requires_current_instance() {
        use crate::{focus::FocusTarget, root::Entry};
        let mut root = RootView::new(1);
        let base = root.current();
        let order = [FocusTarget {
            id: 10,
            disabled: false,
        }];
        let entry = Entry {
            key: 2,
            opener: 10,
            initial: None,
        };
        assert_eq!(root.enter(base, entry, &order, &order), Some(10));
        let p = Portal {
            host: 1,
            owner: root.current(),
            origin: 10,
        };
        assert!(p.accepts(&root, 1, &[10], 2, true));
        assert!(!p.accepts(&root, 1, &[10], 3, true));
        assert!(!p.accepts(&root, 1, &[10], 2, false));
        root.leave(p.owner, &order);
        root.enter(base, entry, &order, &order);
        assert!(!p.accepts(&root, 1, &[10], 2, true));
        assert!(
            Portal {
                owner: root.current(),
                ..p
            }
            .accepts(&root, 1, &[10], 2, true)
        );
    }
    #[test]
    fn detached_content_needs_live_origin_and_owner() {
        let mut root = RootView::<usize>::new(1);
        let p = Portal {
            owner: root.current(),
            host: 1,
            origin: 2,
        };
        assert!(p.accepts(&root, 1, &[2], 3, false));
        assert!(!p.accepts(&root, 1, &[], 3, false));
        assert!(!p.accepts(&root, 1, &[2, 3], 3, false));
        assert!(!p.accepts(&root, 1, &[2], 3, true));
        assert!(!p.accepts(&RootView::<usize>::new(1), 1, &[2], 3, false));
        root.close();
        assert!(!p.accepts(&root, 1, &[2], 3, false));
    }
}

/// A menu uses one vertical roving group. Cursor movement does not commit.
pub fn menu_target<T: Copy + Eq>(
    order: &[crate::focus::FocusTarget<T>],
    from: T,
    key: &str,
) -> Option<T> {
    use crate::keyboard::{KeyGroup, RovingFocus};
    let group = KeyGroup {
        axis: Axis::Vertical,
        ..Default::default()
    };
    RovingFocus::default()
        .navigate(group, order, from, key)
        .map(|m| m.target)
}
#[cfg(test)]
mod menu_tests {
    use super::*;
    #[test]
    fn skips_disabled_targets_and_wraps() {
        let order = [0, 1, 2].map(|id| crate::focus::FocusTarget {
            id,
            disabled: id == 1,
        });
        assert_eq!(menu_target(&order, 0, "down"), Some(2));
        assert_eq!(menu_target(&order, 2, "down"), Some(0));
        assert_eq!(menu_target(&order, 0, "end"), Some(2));
        assert_eq!(menu_target(&order, 2, "home"), Some(0));
        assert_eq!(menu_target(&order, 0, "enter"), None);
    }
}
