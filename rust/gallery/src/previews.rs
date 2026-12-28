use super::*;
use plasma_ui::{
    placement::Rect,
    preview::{Preview, PreviewEvent::*, PreviewKind},
};
use std::{cell::Cell, rc::Rc};

pub(super) struct Previews {
    state: Preview,
    trigger: FocusHandle,
    pin: FocusHandle,
    pinned: bool,
    saved: bool,
    corridor: bool,
    owner: Option<plasma_ui::root::Scope>,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    timer: Option<Task<()>>,
}
impl Previews {
    pub fn new(w: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let trigger = cx.focus_handle();
        let pin = cx.focus_handle();
        cx.on_focus(&pin, w, |this, w, cx| {
            this.preview_event(Focus(true), w, cx)
        })
        .detach();
        cx.on_blur(&pin, w, |this, w, cx| {
            if !this.previews.trigger.is_focused(w) {
                this.preview_event(Focus(false), w, cx)
            }
        })
        .detach();
        cx.on_focus(&trigger, w, |this, w, cx| {
            this.preview_event(Focus(true), w, cx);
            // GPUI delivers focus during paint. Request the committed frame
            // without waiting for another pointer or keyboard event.
            let view = cx.entity().downgrade();
            w.on_next_frame(move |w, cx| {
                let _ = view.update(cx, |this, cx| {
                    if this.previews.trigger.is_focused(w) && this.previews.state.visible() {
                        cx.notify();
                        w.refresh();
                    }
                });
            });
        })
        .detach();
        cx.on_blur(&trigger, w, |this, w, cx| {
            if !this.previews.pin.is_focused(w) {
                this.preview_event(Focus(false), w, cx)
            }
        })
        .detach();
        cx.observe_window_activation(w, |this, w, cx| {
            if !w.is_window_active() {
                this.preview_event(Reset, w, cx)
            }
        })
        .detach();
        Self {
            state: Default::default(),
            trigger,
            pin,
            pinned: false,
            saved: false,
            corridor: false,
            owner: None,
            bounds: Default::default(),
            timer: None,
        }
    }
    pub fn reset(&mut self) {
        self.timer = None;
        self.owner = None;
        self.corridor = false;
        self.state.update(PreviewKind::Tooltip, Reset);
    }
}
const HELP: &str = "Save a local copy of the mix.";
const INFO: &str = "4 channels  ·  Local workspace";
impl Gallery {
    fn preview_kind(&self) -> Option<PreviewKind> {
        match PAGES[self.page].method {
            "fn tooltip_demo(" => Some(PreviewKind::Tooltip),
            "fn hover_card_demo(" => Some(PreviewKind::HoverCard),
            _ => None,
        }
    }
    fn preview_event(
        &mut self,
        event: plasma_ui::preview::PreviewEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(kind) = self.preview_kind() else {
            return;
        };
        let owner = self.layers.root.current();
        if self.previews.owner.is_some_and(|v| v != owner) || matches!(event, Reset) {
            self.previews.reset();
            cx.notify();
            return;
        }
        self.previews.owner = Some(owner);
        let old = self.previews.state.visible();
        self.previews.timer = self.previews.state.update(kind, event).map(|wake| {
            cx.spawn_in(w, async move |view, cx| {
                cx.background_executor().timer(wake.delay).await;
                let _ = view.update(cx, |this, cx| {
                    if this.layers.root.owns(owner) && this.previews.state.wake(wake) {
                        cx.notify();
                    }
                });
            })
        });
        if old != self.previews.state.visible() {
            cx.notify();
            w.refresh();
        }
    }
    fn preview_trigger(
        &self,
        ui: Plasma,
        label: &'static str,
        detail: &'static str,
        cx: &mut Context<Self>,
    ) -> Div {
        let bounds = self.previews.bounds.clone();
        let card = self.preview_kind() == Some(PreviewKind::HoverCard);
        let status = if card {
            if self.previews.pinned {
                "Studio pinned"
            } else {
                "Studio"
            }
        } else if self.previews.saved {
            "Copy saved"
        } else {
            "Local preview"
        };
        ui.row()
            .w_full()
            .justify_between()
            .child(ui.label(status))
            .child(
                div()
                    .relative()
                    .child(
                        ui.button("preview-trigger", label, Action::Secondary, true)
                            .w(px(94.))
                            .track_focus(&self.previews.trigger)
                            .aria_description(detail)
                            .on_hover(cx.listener(|this, on: &bool, w, cx| {
                                this.preview_event(Trigger(*on), w, cx)
                            }))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                if card {
                                    if !this.previews.state.visible() {
                                        this.preview_event(Activate, w, cx);
                                    }
                                    this.previews.pin.focus(w, cx);
                                } else {
                                    this.previews.saved = true;
                                    this.preview_event(Escape, w, cx);
                                }
                                cx.notify();
                            })),
                    )
                    .child(
                        canvas(move |b, _, _| bounds.set(b), |_, _, _, _| {})
                            .absolute()
                            .inset_0()
                            .size_full(),
                    ),
            )
    }
    pub(super) fn tooltip_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        self.preview_trigger(ui, "Save", HELP, cx)
    }
    pub(super) fn hover_card_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        self.preview_trigger(ui, "Studio", INFO, cx)
    }
    pub(super) fn preview_host(&self, content: Div, w: &Window, cx: &mut Context<Self>) -> Div {
        let Some(kind) = self.preview_kind() else {
            return content;
        };
        let root = div()
            .relative()
            .size_full()
            .child(content)
            .capture_key_down(cx.listener(|this, key: &KeyDownEvent, w, cx| {
                if key.keystroke.key == "escape"
                    && (this.previews.state.visible() || this.previews.timer.is_some())
                {
                    if this.previews.pin.is_focused(w) {
                        this.previews.trigger.focus(w, cx);
                    }
                    this.preview_event(Escape, w, cx);
                    w.prevent_default();
                    cx.stop_propagation();
                }
            }))
            .on_scroll(cx.listener(|this, _, w, cx| this.preview_event(Escape, w, cx)));
        let ui = self.ui;
        let b = self.previews.bounds.get();
        let anchor = Rect {
            x: b.left().into(),
            y: b.top().into(),
            width: b.size.width.into(),
            height: b.size.height.into(),
        };
        let v = w.viewport_size();
        let view = Rect {
            x: 0.,
            y: 0.,
            width: v.width.into(),
            height: v.height.into(),
        };
        let Some(placed) = self
            .previews
            .state
            .offer(kind, anchor, view, w.scale_factor())
        else {
            return root;
        };
        let Some(owner) = self.previews.owner else {
            return root;
        };
        let portal = plasma_ui::popup::Portal {
            host: 1,
            origin: 21,
            owner,
        };
        if !portal.accepts(&self.layers.root, 1, &[21], 22, false) {
            return root;
        }
        let r = placed.rect;
        if kind == PreviewKind::Tooltip {
            return root.child(
                ui.tooltip("hint", HELP)
                    .absolute()
                    .left(px(r.x))
                    .top(px(r.y))
                    .w(px(r.width))
                    .h(px(r.height)),
            );
        }
        let root = root.on_mouse_move(cx.listener(move |this, event: &MouseMoveEvent, w, cx| {
            let inside =
                Preview::in_corridor(anchor, r, event.position.x.into(), event.position.y.into());
            if this.previews.corridor != inside {
                this.previews.corridor = inside;
                this.preview_event(Corridor(inside), w, cx);
            }
        }));
        let card = ui.hover_card(
            "studio-card",
            "Studio",
            ui.column()
                .gap(px(ui.metrics().gap))
                .items_start()
                .child(
                    ui.label("Studio")
                        .text_size(px(ui.scale.title))
                        .font_weight(FontWeight::SEMIBOLD),
                )
                .child(ui.label(INFO).text_color(rgb(ui.palette().muted)))
                .child(
                    ui.button(
                        "pin-workspace",
                        if self.previews.pinned {
                            "Unpin workspace"
                        } else {
                            "Pin workspace"
                        },
                        Action::Secondary,
                        true,
                    )
                    .track_focus(&self.previews.pin)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.previews.pinned = !this.previews.pinned;
                        cx.notify();
                    })),
                ),
        );
        root.child(
            self.previews
                .state
                .bridge("card", placed, 8.)
                .on_hover(
                    cx.listener(|this, on: &bool, w, cx| this.preview_event(Content(*on), w, cx)),
                )
                .child(card.size_full().overflow_hidden()),
        )
    }
}
