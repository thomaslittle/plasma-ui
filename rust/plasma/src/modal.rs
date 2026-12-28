//! Root-owned dialogs. The window retains the handles and scroll state.
mod alert;
use crate::{
    Action, Plasma,
    dismissal::{Reason, Request},
    focus::{FocusTarget, Recovery},
    layer::scrim_alpha,
    popup::Portal,
    root::{Entry, RootView, Scope},
};
pub use alert::*;
use gpui::{
    App, Div, FocusHandle, FontWeight, Role, ScrollHandle, Window, base::FocusTrapElement, div,
    prelude::*, px, rgb, rgba,
};
use std::rc::Rc;
type Root = RootView<usize>;
type Target = FocusTarget<usize>;

pub struct ModalMount<'a> {
    pub root: &'a Root,
    pub portal: Portal,
    pub host: u64,
    pub declared: &'a [u64],
    pub key: u64,
    pub viewport: (f32, f32),
    pub trap: &'a FocusHandle,
    pub scroll: &'a ScrollHandle,
}
impl ModalMount<'_> {
    fn valid(&self) -> bool {
        self.portal
            .accepts(self.root, self.host, self.declared, self.key, true)
    }
    fn frame(&self, ui: Plasma, size: (f32, f32)) -> Div {
        let p = ui.palette();
        ui.column()
            .w(px(size.0))
            .max_h(px(size.1))
            .min_h_0()
            .gap(px(ui.metrics().panel_gap))
            .p(px(ui.space.panel - 1.))
            .rounded(px(ui.corners.dialog))
            .border_1()
            .border_color(rgb(p.outline))
            .bg(rgb(p.surface))
            .overflow_hidden()
            .occlude()
    }
    fn host(
        &self,
        ui: Plasma,
        panel: Div,
        title: &str,
        description: &str,
        alert: bool,
        send: impl Fn(Reason, &mut Window, &mut App) + 'static,
    ) -> Div {
        let send = Rc::new(send);
        let outside = send.clone();
        let scrim = div()
            .id(("barrier", self.key))
            .absolute()
            .inset_0()
            .occlude()
            .bg(rgba(scrim_alpha(ui.palette().background)))
            .on_mouse_down(gpui::MouseButton::Left, |_, w, cx| {
                w.prevent_default();
                cx.stop_propagation();
            })
            .on_click(move |_, w, cx| {
                if !alert {
                    outside(Reason::Outside, w, cx);
                }
            });
        let surface = panel
            .id(("dialog", self.key))
            .role(if alert {
                Role::AlertDialog
            } else {
                Role::Dialog
            })
            .aria_label(title.to_owned())
            .when(!description.is_empty(), |d| {
                d.aria_description(description.to_owned())
            })
            .a11y_synthetic_children(|b| b.parent_node().set_modal())
            .track_focus(self.trap)
            .on_key_down(move |e, w, cx| {
                if e.keystroke.key == "escape" && !e.keystroke.modifiers.modified() {
                    w.prevent_default();
                    cx.stop_propagation();
                    if !e.is_held {
                        send(Reason::Escape, w, cx);
                    }
                }
            });
        div()
            .absolute()
            .inset_0()
            .flex()
            .justify_center()
            .items_center()
            .child(scrim)
            .child(surface.focus_trap(("modal", self.key), self.trap))
    }
}
fn limit(preferred: f32, fallback: f32, available: f32, minimum: f32) -> f32 {
    let size = if preferred.is_finite() && preferred > 0. {
        preferred
    } else {
        fallback
    };
    available.max(1.).min(size.max(minimum))
}
#[derive(Clone, Copy)]
pub struct DialogSpec<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub close: &'a str,
    pub width: f32,
    pub max_height: f32,
    pub outside: bool,
    pub escape: bool,
}
impl<'a> DialogSpec<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            description: "",
            close: "Close",
            width: 368.,
            max_height: 0.,
            outside: true,
            escape: true,
        }
    }
    pub fn limits(self, ui: Plasma, (w, h): (f32, f32)) -> (f32, f32) {
        let m = 2. * ui.space.group;
        (
            limit(self.width, 368., w - m, 216.),
            limit(self.max_height, h - m, h - m, 144.),
        )
    }
    pub fn dismiss(
        self,
        root: &mut Root,
        r: Request,
        parent: &[Target],
    ) -> Option<Recovery<usize>> {
        if root.depth() == 0
            || (r.reason == Reason::Outside && !self.outside)
            || (r.reason == Reason::Escape && !self.escape)
        {
            return None;
        }
        root.dismiss_layer(r, parent)
    }
    /// Supply enabled actions in declaration order with their direct body row
    /// indices. Close is prepended automatically and returns the scroll to zero.
    pub fn render(
        self,
        m: ModalMount<'_>,
        ui: Plasma,
        close: &FocusHandle,
        actions: &[(usize, FocusHandle)],
        rows: impl IntoIterator<Item = Div>,
        send: impl Fn(&Request, &mut Window, &mut App) + 'static,
    ) -> Option<Div> {
        if !m.valid() || self.title.is_empty() {
            return None;
        }
        let layer = m.root.top_layer()?;
        let p = ui.palette();
        let send = Rc::new(send);
        let click = send.clone();
        let mut order = vec![(None, close.clone())];
        let rows: Vec<_> = rows.into_iter().collect();
        order.extend(
            actions
                .iter()
                .filter(|(i, _)| *i < rows.len())
                .map(|(i, h)| (Some(*i), h.clone())),
        );
        let scroll = m.scroll.clone();
        let body = ui
            .column()
            .id(("dialog-body", m.key))
            .min_h_0()
            .w_full()
            .gap(px(ui.metrics().panel_gap))
            .p(px(3.))
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(rows.into_iter().map(|r| r.flex_none()));
        let panel = m
            .frame(ui, self.limits(ui, m.viewport))
            .child(
                ui.row()
                    .flex_none()
                    .child(heading(ui, self.title).flex_1())
                    .child(
                        ui.button("close", self.close.to_owned(), Action::Secondary, true)
                            .track_focus(close)
                            .focus(move |s| s.bg(rgb(p.hover)).border_color(rgb(p.focus)))
                            .on_click(move |_, w, cx| {
                                click(
                                    &Request {
                                        layer,
                                        reason: Reason::Close,
                                    },
                                    w,
                                    cx,
                                )
                            }),
                    ),
            )
            .when(!self.description.is_empty(), |d| {
                d.child(hint(ui, self.description).flex_none())
            })
            .child(body)
            .capture_key_down(move |e, w, cx| {
                let mods = e.keystroke.modifiers;
                if mods.control || mods.alt || mods.platform || w.default_prevented() {
                    return;
                }
                match e.keystroke.key.as_str() {
                    "tab" => {
                        let current = order.iter().position(|(_, h)| h.is_focused(w));
                        let n = order.len();
                        let next = if mods.shift {
                            (current.unwrap_or(0) + n - 1) % n
                        } else {
                            (current.unwrap_or(n - 1) + 1) % n
                        };
                        let (row, h) = &order[next];
                        reveal(&scroll, *row);
                        h.focus(w, cx);
                    }
                    key @ ("pageup" | "pagedown") if !mods.shift => {
                        page(&scroll, key == "pageup");
                        w.refresh();
                    }
                    _ => return,
                }
                w.prevent_default();
                cx.stop_propagation();
            });
        Some(m.host(
            ui,
            panel,
            self.title,
            self.description,
            false,
            move |reason, w, cx| send(&Request { layer, reason }, w, cx),
        ))
    }
}
fn page(scroll: &ScrollHandle, up: bool) {
    let mut offset = scroll.offset();
    let height = scroll.bounds().size.height;
    offset.y = (offset.y + if up { height } else { -height }).clamp(-scroll.max_offset().y, px(0.));
    scroll.set_offset(offset);
}
/// Call on focus entry or resize. Ordinary redraws preserve wheel position.
pub fn reveal(scroll: &ScrollHandle, row: Option<usize>) {
    if let Some(i) = row {
        // GPUI applies a queued scroll_to_item during prepaint, after reading
        // the current offset. Reveal already measured rows on this keypress.
        let Some(item) = scroll.bounds_for_item(i) else {
            scroll.scroll_to_item(i);
            return;
        };
        let viewport = scroll.bounds();
        let mut offset = scroll.offset();
        // Blood dialog_scroll keeps three pixels around the focus outline.
        let pad = px(3.).min(((viewport.size.height - item.size.height) * 0.5).max(px(0.)));
        if item.top() + offset.y < viewport.top() + pad || item.size.height > viewport.size.height {
            offset.y = viewport.top() + pad - item.top();
        } else if item.bottom() + offset.y > viewport.bottom() - pad {
            offset.y = viewport.bottom() - pad - item.bottom();
        }
        offset.y = offset.y.clamp(-scroll.max_offset().y, px(0.));
        scroll.set_offset(offset);
    } else {
        scroll.set_offset(Default::default());
    }
}
fn heading(ui: Plasma, title: &str) -> Div {
    ui.label(title.to_owned())
        .text_size(px(ui.scale.heading))
        .line_height(px(22.))
        .font_weight(FontWeight::SEMIBOLD)
}
fn hint(ui: Plasma, description: &str) -> Div {
    ui.label(description.to_owned())
        .text_color(rgb(ui.palette().muted))
        .line_height(px(ui.scale.body + 5.))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dimensions_follow_blood_clamps() {
        for v in [0., -1., f32::NAN, f32::INFINITY] {
            assert_eq!(limit(v, 368., 400., 216.), 368.);
        }
        assert_eq!(limit(90., 368., 500., 216.), 216.);
        assert_eq!(limit(424., 368., 314., 216.), 314.);
        assert_eq!(limit(334., 300., -1., 144.), 1.);
    }
    #[test]
    fn current_policy_vetoes_implicit_dismissal() {
        let mut r = Root::new(1);
        let p = [Target {
            id: 5,
            disabled: false,
        }];
        r.enter(
            r.current(),
            Entry {
                key: 2,
                opener: 5,
                initial: None,
            },
            &p,
            &p,
        )
        .unwrap();
        let spec = DialogSpec {
            outside: false,
            escape: false,
            ..DialogSpec::new("Options")
        };
        let layer = r.top_layer().unwrap();
        for reason in [Reason::Outside, Reason::Escape] {
            assert_eq!(spec.dismiss(&mut r, Request { layer, reason }, &p), None);
        }
        let close = Request {
            layer,
            reason: Reason::Close,
        };
        assert_eq!(spec.dismiss(&mut r, close, &p), Some(Recovery::Focus(5)));
        assert_eq!(spec.dismiss(&mut r, close, &p), None);
    }
}
