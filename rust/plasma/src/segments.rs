//! Segmented option group from plasma/controls.blood.
use super::{Plasma, tokens::*};
use gpui::{
    App, Div, FocusHandle, FontWeight, Orientation, Role, Window, base::Button, div, prelude::*,
    px, rgb,
};
use std::rc::Rc;

fn wrap(index: usize, count: usize, forward: bool) -> Option<usize> {
    if count <= 1 || index >= count {
        return None;
    }
    Some(if forward {
        if index + 1 == count { 0 } else { index + 1 }
    } else if index == 0 {
        count - 1
    } else {
        index - 1
    })
}

fn key_target(index: usize, count: usize, rtl: bool, key: &str) -> Option<usize> {
    let forward = match key {
        "left" => rtl,
        "right" => !rtl,
        _ => return None,
    };
    wrap(index, count, forward)
}

fn strip_target(i: usize, count: usize, rtl: bool, tabs: bool, key: &str) -> Option<usize> {
    match key {
        "home" if tabs && count > 1 => Some(0),
        "end" if tabs && count > 1 => Some(count - 1),
        _ => key_target(i, count, rtl, key),
    }
}
#[test]
fn tab_endpoints_and_direction() {
    assert_eq!(strip_target(1, 3, true, true, "home"), Some(0));
    assert_eq!(strip_target(1, 3, false, true, "end"), Some(2));
    assert_eq!(strip_target(0, 3, true, true, "right"), Some(2));
    assert_eq!(strip_target(0, 1, false, true, "end"), None);
    assert_eq!(strip_target(0, 3, false, false, "end"), None);
}
/// Automatic horizontal activation matches Blood. Manual activation moves
/// focus alone until the GPUI button receives Space, Enter or a click.
#[derive(Clone, Copy, Default)]
pub struct TabOptions {
    pub vertical: bool,
    pub manual: bool,
    pub rtl: bool,
}

impl TabOptions {
    fn destination(self, i: usize, count: usize, key: &str) -> Option<usize> {
        let key = match (self.vertical, key) {
            (true, "up") => "left",
            (true, "down") => "right",
            (true, "left" | "right") => return None,
            _ => key,
        };
        strip_target(i, count, self.rtl && !self.vertical, true, key)
    }
}
#[test]
fn vertical_arrows_ignore_reading_direction() {
    let opts = TabOptions {
        vertical: true,
        rtl: true,
        manual: true,
    };
    assert_eq!(opts.destination(0, 3, "up"), Some(2));
    assert_eq!(opts.destination(2, 3, "down"), Some(0));
    assert_eq!(opts.destination(1, 3, "left"), None);
    assert_eq!(opts.destination(0, 3, "end"), Some(2));
}

impl Plasma {
    /// Keep one handle per option on the host. Focus the picked handle
    /// when committing a change, as in Blood's segment_id callback.
    pub fn segments(
        self,
        id: &'static str,
        labels: &[(&str, &FocusHandle)],
        selected: usize,
        rtl: bool,
        pick: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Div {
        self.strip(id, labels, selected, rtl, None, pick)
    }
    /// Controlled page tabs on the caller's background. Pass an out-of-range
    /// index for no selection. The caller commits selection and moves focus.
    pub fn tabs(
        self,
        id: &'static str,
        labels: &[(&str, &FocusHandle)],
        selected: usize,
        rtl: bool,
        pick: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Div {
        self.tab_list(
            id,
            labels,
            selected,
            TabOptions {
                rtl,
                ..Default::default()
            },
            pick,
        )
    }
    pub fn tab_list(
        self,
        id: &'static str,
        labels: &[(&str, &FocusHandle)],
        selected: usize,
        opts: TabOptions,
        pick: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Div {
        self.strip(id, labels, selected, opts.rtl, Some(opts), pick)
    }
    pub fn tab_panel(
        self,
        id: &'static str,
        label: impl Into<gpui::SharedString>,
        content: impl IntoElement,
    ) -> Div {
        div().child(
            div()
                .id(id)
                .role(Role::TabPanel)
                .aria_label(label)
                .child(content),
        )
    }
    fn strip(
        self,
        id: &'static str,
        labels: &[(&str, &FocusHandle)],
        selected: usize,
        rtl: bool,
        options: Option<TabOptions>,
        pick: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Div {
        if labels.is_empty() {
            return div();
        }
        let tabs = options.is_some();
        let opts = options.unwrap_or_default();
        let handles = opts
            .manual
            .then(|| Rc::new(labels.iter().map(|(_, h)| (*h).clone()).collect::<Vec<_>>()));
        let p = self.palette();
        let m = self.metrics();
        let stroke = Interaction::default().stroke;
        // Blood includes the transparent stroke in the tab inset.
        let pad = if tabs {
            (m.action_pad - stroke).max(0.)
        } else {
            m.action_pad
        };
        let count = labels.len();
        let pick = Rc::new(pick);

        let mut rail = div()
            .flex()
            .flex_row()
            .when(rtl && !opts.vertical, |rail| rail.flex_row_reverse())
            .when(opts.vertical, |rail| rail.flex_col())
            .items_center()
            .flex_none()
            .gap(px(self.space.seam))
            .when(!tabs, |r| {
                r.px(px(self.space.mini))
                    .bg(rgb(p.control))
                    .rounded(px(self.corners.panel))
            });
        for (i, &(label, handle)) in labels.iter().enumerate() {
            let active = selected == i;
            let fill = if active { p.hover } else { p.control };
            let border = if active { p.outline } else { fill };
            let ink = if active { p.text } else { p.muted };
            let handler = pick.clone();
            let arrow = pick.clone();
            let focus = handles.clone();
            let option = Button::new((id, i))
                .track_focus(handle)
                .when(tabs, |b| {
                    b.role(Role::Tab)
                        .tab_stop(active || (selected >= count && i == 0))
                })
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.modifiers.modified() || window.default_prevented() {
                        return;
                    }
                    let Some(target) = (if tabs {
                        opts.destination(i, count, event.keystroke.key.as_str())
                    } else {
                        key_target(i, count, rtl, event.keystroke.key.as_str())
                    }) else {
                        return;
                    };
                    window.prevent_default();
                    cx.stop_propagation();
                    if let Some(focus) = &focus {
                        focus[target].focus(window, cx);
                    } else {
                        arrow(&target, window, cx);
                    }
                })
                .accessibility_label(label.to_owned())
                .aria_selected(active)
                .aria_position_in_set(i + 1)
                .aria_size_of_set(count)
                .selected(active)
                .flex_none()
                .rounded(px(self.corners.control))
                .h(px(m.control))
                .min_w(px(MIN_TARGET))
                .px(px(pad))
                .bg(if tabs {
                    gpui::transparent_black()
                } else {
                    rgb(fill).into()
                })
                .text_color(rgb(ink))
                .border(px(stroke))
                .border_color(if tabs {
                    gpui::transparent_black()
                } else {
                    rgb(border).into()
                })
                .hover(move |style| style.bg(rgb(p.hover)))
                .active(move |style| style.border_color(rgb(p.focus)))
                .focus_visible(move |style| style.bg(rgb(p.hover)).border_color(rgb(p.focus)))
                .on_click(move |_, window, cx| handler(&i, window, cx))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .line_height(px(self.scale.body + BUTTON_LEADING))
                        .text_size(px(self.scale.body))
                        .when(cfg!(target_os = "linux"), |text| {
                            text.relative().top(px(1.))
                        })
                        .child(label.to_owned()),
                );
            let option = option.when(tabs && active, |b| {
                b.relative().child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left(px(pad))
                        .right(px(pad))
                        .h(px(2.))
                        .rounded(px(self.corners.mark))
                        .bg(rgb(p.accent)),
                )
            });
            rail = rail.child(option);
        }
        if tabs {
            div().child(
                rail.id(id)
                    .role(Role::TabList)
                    .aria_orientation(if opts.vertical {
                        Orientation::Vertical
                    } else {
                        Orientation::Horizontal
                    }),
            )
        } else {
            rail
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{key_target, wrap};

    #[test]
    fn wraps_in_ltr_and_rtl() {
        for rtl in [false, true] {
            for index in 0..3 {
                let (back, forward) = if rtl {
                    ("right", "left")
                } else {
                    ("left", "right")
                };
                assert_eq!(
                    key_target(index, 3, rtl, back),
                    Some((index + 2) % 3),
                    "back rtl={rtl} index={index}"
                );
                assert_eq!(
                    key_target(index, 3, rtl, forward),
                    Some((index + 1) % 3),
                    "forward rtl={rtl} index={index}"
                );
            }
        }
        assert_eq!(key_target(0, 3, false, "left"), Some(2));
        assert_eq!(key_target(2, 3, false, "right"), Some(0));
        assert_eq!(key_target(0, 3, true, "right"), Some(2));
        assert_eq!(key_target(2, 3, true, "left"), Some(0));
    }

    #[test]
    fn ignores_other_keys_empty_single_and_out_of_range() {
        assert_eq!(wrap(0, 2, true), Some(1));
        assert_eq!(wrap(0, 2, false), Some(1));
        assert_eq!(key_target(0, 0, false, "left"), None);
        assert_eq!(key_target(0, 0, true, "right"), None);
        assert_eq!(key_target(0, 1, false, "left"), None);
        assert_eq!(key_target(0, 1, true, "right"), None);
        assert_eq!(key_target(3, 3, false, "right"), None);
        assert_eq!(key_target(usize::MAX, 3, false, "left"), None);
        assert_eq!(key_target(0, 3, false, "up"), None);
        assert_eq!(key_target(0, 3, true, "home"), None);
    }
}
