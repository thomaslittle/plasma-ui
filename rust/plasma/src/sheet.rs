//! Root-owned modal sheets with a fixed header and scrollable body.
use crate::{
    Action, Plasma,
    dismissal::{Reason, Request},
    focus::{FocusTarget, Recovery},
    layer::scrim_alpha,
    modal::{DialogSpec, ModalMount, reveal},
    placement::{Edge, Rect},
    root::RootView,
};

use gpui::{
    App, Div, FocusHandle, FontWeight, Role, ScrollHandle, Window, base::FocusTrapElement, div,
    prelude::*, px, rgb, rgba,
};
use std::rc::Rc;
type Root = RootView<usize>;
type Target = FocusTarget<usize>;

/// Resolve logical inline edges against the host reading direction.
pub fn sheet_bounds(edge: Edge, rtl: bool, viewport: Rect, size: f32) -> Rect {
    let Rect {
        x,
        y,
        width,
        height,
    } = viewport;
    if !(width.is_finite() && height.is_finite() && width > 0. && height > 0.) {
        return Rect {
            x: 0.,
            y: 0.,
            width: 0.,
            height: 0.,
        };
    }
    let want = if size.is_finite() && size > 0. {
        size.max(1.)
    } else {
        360.
    };
    match edge {
        Edge::Above | Edge::Below => {
            let h = want.min(height);
            Rect {
                y: if edge == Edge::Below {
                    y + (height - h)
                } else {
                    y
                },
                height: h,
                ..viewport
            }
        }
        Edge::Start | Edge::End => {
            let w = want.min(width);
            Rect {
                x: if (edge == Edge::End) != rtl {
                    x + (width - w)
                } else {
                    x
                },
                width: w,
                ..viewport
            }
        }
    }
}

/// A controlled edge dialog. Keep focus and scrolling handles in the host.
#[derive(Clone, Copy)]
pub struct Sheet<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub close: &'a str,
    pub edge: Edge,
    pub size: f32,
    /// Host-resolved reading direction.
    pub rtl: bool,
    pub outside: bool,
    pub escape: bool,
}
impl<'a> Sheet<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            description: "",
            close: "Close",
            edge: Edge::End,
            size: 360.,
            rtl: false,
            outside: true,
            escape: true,
        }
    }
    pub fn dismiss(
        self,
        root: &mut Root,
        r: Request,
        parent: &[Target],
    ) -> Option<Recovery<usize>> {
        DialogSpec {
            outside: self.outside,
            escape: self.escape,
            ..DialogSpec::new(self.title)
        }
        .dismiss(root, r, parent)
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
        if !m.portal.accepts(m.root, m.host, m.declared, m.key, true) || self.title.is_empty() {
            return None;
        }
        let layer = m.root.top_layer()?;
        let (width, height) = m.viewport;
        let bounds = sheet_bounds(
            self.edge,
            self.rtl,
            Rect {
                x: 0.,
                y: 0.,
                width,
                height,
            },
            self.size,
        );
        if bounds.width == 0. {
            return None;
        }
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
            .id(("sheet-body", m.key))
            .flex_1()
            .min_h_0()
            .w_full()
            .gap(px(ui.metrics().panel_gap))
            .p(px(3.))
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .children(rows.into_iter().map(|r| r.flex_none()));
        let panel = ui
            .column()
            .w(px(bounds.width))
            .h(px(bounds.height))
            .flex_none()
            .gap(px(ui.metrics().panel_gap))
            .p(px(ui.space.panel - 1.))
            .rounded(px(ui.corners.dialog))
            .border_1()
            .border_color(rgb(p.outline))
            .bg(rgb(p.surface))
            .overflow_hidden()
            .occlude()
            .child(
                ui.row()
                    .when(self.rtl, |d| d.flex_row_reverse())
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
                        let next = next_action(current, order.len(), mods.shift);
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
        let outside = send.clone();
        let scrim = div()
            .id(("barrier", m.key))
            .absolute()
            .inset_0()
            .occlude()
            .bg(rgba(scrim_alpha(ui.palette().background)))
            .on_mouse_down(gpui::MouseButton::Left, |_, w, cx| {
                w.prevent_default();
                cx.stop_propagation();
            })
            .on_click(move |_, w, cx| {
                outside(
                    &Request {
                        layer,
                        reason: Reason::Outside,
                    },
                    w,
                    cx,
                );
            });
        let surface = panel
            .id(("sheet", m.key))
            .role(Role::Dialog)
            .aria_label(self.title.to_owned())
            .when(!self.description.is_empty(), |d| {
                d.aria_description(self.description.to_owned())
            })
            .a11y_synthetic_children(|b| b.parent_node().set_modal())
            .track_focus(m.trap)
            .on_key_down(move |e, w, cx| {
                if e.keystroke.key == "escape" && !e.keystroke.modifiers.modified() {
                    w.prevent_default();
                    cx.stop_propagation();
                    if !e.is_held {
                        send(
                            &Request {
                                layer,
                                reason: Reason::Escape,
                            },
                            w,
                            cx,
                        );
                    }
                }
            });
        Some(
            div()
                .absolute()
                .inset_0()
                .flex()
                .pl(px(bounds.x))
                .pt(px(bounds.y))
                .child(scrim)
                .child(surface.focus_trap(("sheet-trap", m.key), m.trap)),
        )
    }
}
// Close is always present, even when there are no body actions.
fn next_action(current: Option<usize>, count: usize, reverse: bool) -> usize {
    if reverse {
        (current.unwrap_or(0) + count - 1) % count
    } else {
        (current.unwrap_or(count - 1) + 1) % count
    }
}

fn page(scroll: &ScrollHandle, up: bool) {
    let mut offset = scroll.offset();
    let height = scroll.bounds().size.height;
    offset.y = (offset.y + if up { height } else { -height }).clamp(-scroll.max_offset().y, px(0.));
    scroll.set_offset(offset);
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
    use crate::root::Entry;
    const VIEW: Rect = Rect {
        x: 10.,
        y: 20.,
        width: 500.,
        height: 400.,
    };
    #[test]
    fn tab_wraps_and_enters_from_either_direction() {
        for current in [None, Some(0)] {
            assert_eq!(next_action(current, 1, false), 0);
            assert_eq!(next_action(current, 1, true), 0);
            assert_eq!(next_action(current, 3, true), 2);
        }
        assert_eq!(next_action(None, 3, false), 0);
        assert_eq!(next_action(Some(2), 3, false), 0);
        assert_eq!(next_action(Some(1), 3, true), 0);
        assert_eq!(next_action(Some(1), 3, false), 2);
    }
    #[test]
    fn logical_edges_mirror_except_vertical() {
        for rtl in [false, true] {
            for (edge, right) in [(Edge::Start, rtl), (Edge::End, !rtl)] {
                assert_eq!(
                    sheet_bounds(edge, rtl, VIEW, 120.),
                    Rect {
                        x: if right { 390. } else { 10. },
                        width: 120.,
                        ..VIEW
                    }
                );
            }
            for (edge, y) in [(Edge::Above, 20.), (Edge::Below, 330.)] {
                assert_eq!(
                    sheet_bounds(edge, rtl, VIEW, 90.),
                    Rect {
                        y,
                        height: 90.,
                        ..VIEW
                    }
                );
            }
        }
    }
    #[test]
    fn thickness_fallback_and_clamping() {
        for edge in [Edge::Start, Edge::End, Edge::Above, Edge::Below] {
            assert_eq!(sheet_bounds(edge, false, VIEW, 800.), VIEW);
            for bad in [0., -1., f32::NAN, f32::INFINITY] {
                assert_eq!(
                    sheet_bounds(edge, false, VIEW, bad),
                    sheet_bounds(edge, false, VIEW, 360.)
                );
                assert_eq!(
                    sheet_bounds(
                        edge,
                        false,
                        Rect {
                            height: bad,
                            ..VIEW
                        },
                        90.
                    )
                    .width,
                    0.
                );
            }
        }
        assert_eq!(sheet_bounds(Edge::Start, false, VIEW, 0.1).width, 1.);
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
        let spec = Sheet {
            outside: false,
            escape: false,
            ..Sheet::new("Options")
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
        assert_eq!(spec.dismiss(&mut r, close, &p), None);
        assert_eq!(r.depth(), 1);
        let layer = r.top_layer().unwrap();
        assert_eq!(
            Sheet::new("Options").dismiss(
                &mut r,
                Request {
                    layer,
                    reason: Reason::Escape
                },
                &p
            ),
            Some(Recovery::Focus(5))
        );
    }
}
