use super::*;
use gpui::base::FocusTrapElement;
use plasma_ui::{
    drawer::{DragKind, Drawer, DrawerEvent, DrawerSpec},
    focus::{FocusTarget, Recovery},
    placement::Rect,
    root::{Entry, Scope},
};

const ACTIVITY: usize = 0;
const CLOSE: usize = 1;
const RESIZE: usize = 2;
const PANEL: u64 = 804;
fn target(id: usize) -> FocusTarget<usize> {
    FocusTarget {
        id,
        disabled: false,
    }
}
fn viewport(w: &Window) -> Rect {
    let size = w.viewport_size();
    Rect {
        x: 0.,
        y: 0.,
        width: size.width.into(),
        height: size.height.into(),
    }
}

pub(super) struct Demo {
    controller: Drawer,
    handles: [FocusHandle; 3],
    trap: FocusHandle,
    scroll: ScrollHandle,
    press: Option<Point<Pixels>>,
}
impl Demo {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Gallery>) -> Self {
        cx.observe_window_bounds(w, |this, w, cx| {
            let d = &mut this.drawer;
            if d.controller.resize(viewport(w)) {
                d.press = None;
                if this.layers.root.current().key() == PANEL {
                    cx.notify();
                }
            }
        })
        .detach();
        Self {
            controller: Drawer::new(
                DrawerSpec {
                    snap_points: [0.44, 0.65, 0.88, 0.],
                    ..Default::default()
                },
                viewport(w),
            ),
            handles: std::array::from_fn(|_| cx.focus_handle()),
            trap: cx.focus_handle(),
            scroll: Default::default(),
            press: None,
        }
    }

    fn cycle(&mut self) {
        let next = (self.controller.snap() + 1) % self.controller.snap_count();
        self.controller.snap_to(next);
    }

    // Keep a tap distinct from a drag even when the button moves under the pointer.
    fn motion(&mut self, pos: Point<Pixels>, end: bool) -> DrawerEvent {
        if let Some(start) = self.press {
            if (start.y - pos.y).abs() < px(3.) && (start.x - pos.x).abs() < px(3.) {
                if end {
                    self.press = None;
                    self.controller.cancel();
                    self.cycle();
                    return DrawerEvent::Snap(self.controller.snap());
                }
                return DrawerEvent::None;
            }
            self.press = None;
        }
        self.controller.drag(
            if end { DragKind::End } else { DragKind::Move },
            0,
            pos.x.into(),
            pos.y.into(),
        )
    }
}

impl Gallery {
    pub(super) fn drawer_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let p = ui.palette();
        ui.column()
            .gap_0()
            .child(ui.separator())
            .child(
                ui.row()
                    .min_h(px(if ui.compact { 58. } else { 68. }))
                    .child(
                        ui.column()
                            .gap(px(2.))
                            .flex_1()
                            .min_w_0()
                            .child(ui.label("Drawer").font_weight(FontWeight::MEDIUM))
                            .child(
                                ui.label("Drag the handle or use the arrow keys to resize.")
                                    .text_color(rgb(p.muted)),
                            ),
                    )
                    .child(
                        ui.button("drawer-activity", "Activity", Action::Secondary, true)
                            .w(px(94.))
                            .track_focus(&self.drawer.handles[ACTIVITY])
                            .focus(move |b| b.border_color(rgb(p.focus)))
                            .on_click(cx.listener(|this, _, w, cx| {
                                let root = &mut this.layers.root;
                                if root.depth() != 0 {
                                    return;
                                }
                                if let Some(id) = root.enter(
                                    root.current(),
                                    Entry {
                                        key: PANEL,
                                        opener: ACTIVITY,
                                        initial: Some(CLOSE),
                                    },
                                    &[target(ACTIVITY)],
                                    &[target(CLOSE), target(RESIZE)],
                                ) {
                                    let d = &mut this.drawer;
                                    d.controller.resize(viewport(w));
                                    d.controller.snap_to(0);
                                    d.scroll = Default::default();
                                    d.handles[id].focus(w, cx);
                                    cx.notify();
                                }
                            })),
                    ),
            )
            .child(ui.separator())
    }

    fn close_drawer(&mut self, owner: Scope, w: &mut Window, cx: &mut Context<Self>) {
        if let Recovery::Focus(id) = self.layers.root.leave(owner, &[target(ACTIVITY)]) {
            self.drawer.controller.cancel();
            self.drawer.press = None;
            self.drawer.handles[id].focus(w, cx);
            cx.notify();
        }
    }

    fn drawer_key(
        &mut self,
        owner: Scope,
        e: &KeyDownEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.layers.root.owns(owner) || w.default_prevented() {
            return;
        }
        let d = &mut self.drawer;
        let key = e.keystroke.key.as_str();
        let mods = e.keystroke.modifiers;
        if mods.control || mods.alt || mods.platform {
            return;
        }
        if key == "tab" {
            let resize = d.handles[CLOSE].is_focused(w);
            plasma_ui::modal::reveal(&d.scroll, resize.then_some(0));
            d.handles[if resize { RESIZE } else { CLOSE }].focus(w, cx);
        } else if !mods.shift && matches!(key, "pageup" | "pagedown") {
            let mut offset = d.scroll.offset();
            let h = d.scroll.bounds().size.height;
            offset.y = (offset.y + if key == "pageup" { h } else { -h })
                .clamp(-d.scroll.max_offset().y, px(0.));
            d.scroll.set_offset(offset);
            w.refresh();
        } else {
            match d.controller.key(key, mods.modified()) {
                DrawerEvent::Close if !e.is_held => self.close_drawer(owner, w, cx),
                DrawerEvent::Snap(_) => cx.notify(),
                _ => return,
            }
        }
        w.prevent_default();
        cx.stop_propagation();
    }

    pub(super) fn drawer_host(&self, content: Div, w: &Window, cx: &mut Context<Self>) -> Div {
        let root = &self.layers.root;
        let d = &self.drawer;
        root.render(
            self.ui,
            |_| content,
            |ui, owner| {
                let p = ui.palette();
                let outside = div()
                    .flex_1()
                    .w_full()
                    .id("activity-scrim")
                    .on_mouse_down(MouseButton::Left, |_, w, cx| {
                        w.prevent_default();
                        cx.stop_propagation();
                    })
                    .on_click(cx.listener(move |this, _, w, cx| this.close_drawer(owner, w, cx)));
                let header = ui
                    .row()
                    .flex_none()
                    .child(
                        ui.label("Recent activity")
                            .flex_1()
                            .text_size(px(ui.scale.heading))
                            .line_height(px(22.))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        ui.button("activity-close", "Close", Action::Secondary, true)
                            .track_focus(&d.handles[CLOSE])
                            .focus(move |s| s.bg(rgb(p.hover)).border_color(rgb(p.focus)))
                            .on_click(
                                cx.listener(move |this, _, w, cx| this.close_drawer(owner, w, cx)),
                            ),
                    );
                let handle = ui
                    .button("activity-resize", "Resize drawer", Action::Secondary, true)
                    .w_full()
                    .track_focus(&d.handles[RESIZE])
                    .focus(move |s| s.bg(rgb(p.hover)).border_color(rgb(p.focus)))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, e: &MouseDownEvent, _, _| {
                            if !this.layers.root.owns(owner) {
                                return;
                            }
                            let d = &mut this.drawer;
                            d.press = Some(e.position);
                            d.controller.drag(
                                DragKind::Start,
                                0,
                                e.position.x.into(),
                                e.position.y.into(),
                            );
                        }),
                    )
                    .on_click(cx.listener(move |this, e: &ClickEvent, _, cx| {
                        if this.layers.root.owns(owner) && !matches!(e, ClickEvent::Mouse(_)) {
                            this.drawer.cycle();
                            cx.notify();
                        }
                    }));
                let events = [
                    "Studio opened",
                    "Mix saved",
                    "Headphones connected",
                    "Input level changed",
                    "Monitoring enabled",
                ];
                let note = |s: &'static str| ui.label(s).text_color(rgb(p.muted)).flex_none();
                let body = ui
                    .column()
                    .id("activity-body")
                    .min_h_0()
                    .flex_1()
                    .w_full()
                    .p(px(3.))
                    .gap(px(ui.metrics().panel_gap))
                    .overflow_y_scroll()
                    .track_scroll(&d.scroll)
                    .child(handle)
                    .child(note("Drag to resize, or press Up, Down, Home or End."))
                    .children(
                        events
                            .into_iter()
                            .take(1 + 2 * d.controller.snap())
                            .map(note),
                    );
                let height = d.controller.size().max(100.).min(viewport(w).height);
                let surface = ui
                    .panel()
                    .id("activity-drawer")
                    .w_full()
                    .h(px(height))
                    .flex_none()
                    .p(px(ui.space.panel - 1.))
                    .rounded(px(ui.corners.dialog))
                    .border_color(rgb(p.outline))
                    .overflow_hidden()
                    .role(Role::Dialog)
                    .aria_label("Recent activity")
                    .a11y_synthetic_children(|b| b.parent_node().set_modal())
                    .track_focus(&d.trap)
                    .capture_key_down(
                        cx.listener(move |this, e, w, cx| this.drawer_key(owner, e, w, cx)),
                    )
                    .child(header)
                    .child(body);
                // Only the outer host occludes. A second occluding hitbox on
                // the panel would hide the host from captured pointer events.
                ui.drawer_scrim()
                    .flex()
                    .flex_col()
                    .justify_end()
                    .on_mouse_move(cx.listener(move |this, e: &MouseMoveEvent, _, cx| {
                        let d = &mut this.drawer;
                        if !this.layers.root.owns(owner) || !d.controller.dragging() {
                            return;
                        }
                        if e.pressed_button == Some(MouseButton::Left) {
                            d.motion(e.position, false);
                        } else {
                            d.press = None;
                            d.controller.cancel();
                        }
                        cx.notify();
                    }))
                    .capture_any_mouse_up(cx.listener(move |this, e: &MouseUpEvent, w, cx| {
                        if e.button != MouseButton::Left
                            || !this.layers.root.owns(owner)
                            || !this.drawer.controller.dragging()
                        {
                            return;
                        }
                        if this.drawer.motion(e.position, true) == DrawerEvent::Close {
                            this.close_drawer(owner, w, cx);
                        } else {
                            cx.notify();
                        }
                    }))
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            if this.layers.root.owns(owner) && this.drawer.controller.dragging() {
                                this.drawer.press = None;
                                this.drawer.controller.cancel();
                                cx.notify();
                            }
                        }),
                    )
                    .child(outside)
                    .child(surface.focus_trap("activity-trap", &d.trap))
            },
        )
    }
}
