//! Workspace details from the Blood surfaces gallery.
use super::*;
use plasma_ui::{
    dismissal::Request,
    focus::{FocusTarget, Recovery},
    modal::{ModalMount, reveal},
    popup::Portal,
    root::Entry,
    sheet::Sheet,
};

const PANEL: u64 = 642;
const ORIGIN: usize = 20;
const CLOSE: usize = 21;
const PEAKS: usize = 22;
const PEAK_ROW: usize = 1;
const CHANNELS: [(&str, &str); 4] = [
    ("Voice", "−12 dB"),
    ("Music", "−18 dB"),
    ("Game", "−6 dB"),
    ("Monitor", "−36 dB"),
];

fn workspace() -> Sheet<'static> {
    Sheet {
        description: "Studio  /  Local workspace",
        size: 320.,
        ..Sheet::new("Workspace details")
    }
}
fn live(id: usize) -> FocusTarget<usize> {
    FocusTarget {
        id,
        disabled: false,
    }
}

pub(super) struct Demo {
    opener: FocusHandle,
    close: FocusHandle,
    peaks: FocusHandle,
    trap: FocusHandle,
    scroll: ScrollHandle,
    details: bool,
}
impl Demo {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let demo = Self {
            opener: cx.focus_handle(),
            close: cx.focus_handle(),
            peaks: cx.focus_handle(),
            trap: cx.focus_handle(),
            scroll: Default::default(),
            details: false,
        };
        // Native Tab routing and resize can bypass the sheet's key handler.
        for handle in [&demo.close, &demo.peaks] {
            cx.on_focus(handle, w, |this, w, cx| this.reveal_sheet(w, cx))
                .detach();
        }
        cx.observe_window_bounds(w, |this, w, cx| this.reveal_sheet(w, cx))
            .detach();
        demo
    }
}

impl Gallery {
    fn reveal_sheet(&self, w: &mut Window, cx: &mut Context<Self>) {
        let owner = self.layers.root.current();
        if owner.key() != PANEL {
            return;
        }
        let view = cx.entity().downgrade();
        w.on_next_frame(move |w, cx| {
            let _ = view.update(cx, |this, cx| {
                if !this.layers.root.owns(owner) {
                    return;
                }
                let s = &this.sheet;
                if s.peaks.is_focused(w) {
                    reveal(&s.scroll, Some(PEAK_ROW));
                } else if s.close.is_focused(w) {
                    reveal(&s.scroll, None);
                } else {
                    return;
                }
                cx.notify();
                w.refresh();
            });
        });
    }
    fn dismiss_sheet(&mut self, request: &Request, w: &mut Window, cx: &mut Context<Self>) {
        if let Some(target) = workspace().dismiss(&mut self.layers.root, *request, &[live(ORIGIN)])
        {
            match target {
                Recovery::Focus(_) => self.sheet.opener.focus(w, cx),
                Recovery::Clear => w.blur(cx),
                Recovery::Keep => {}
            }
            cx.notify();
        }
    }
    pub(super) fn sheet_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let p = ui.palette();
        ui.column()
            .child(ui.separator())
            .child(
                ui.row()
                    .min_h(px(if ui.compact { 58. } else { 68. }))
                    .child(
                        ui.column()
                            .flex_1()
                            .min_w_0()
                            .child(ui.label("Sheet").font_weight(FontWeight::MEDIUM))
                            .child(
                                ui.label("Open a side panel without leaving the workspace.")
                                    .text_color(rgb(p.muted)),
                            ),
                    )
                    .child(
                        ui.button("sheet-details", "Details", Action::Secondary, true)
                            .w(px(94.))
                            .track_focus(&self.sheet.opener)
                            .focus(move |s| s.border_color(rgb(p.focus)).bg(rgb(p.hover)))
                            .on_click(cx.listener(|this, _, w, cx| {
                                let r = &mut this.layers.root;
                                if r.depth() != 0 {
                                    return;
                                }
                                if r.enter(
                                    r.current(),
                                    Entry {
                                        key: PANEL,
                                        opener: ORIGIN,
                                        initial: Some(CLOSE),
                                    },
                                    &[live(ORIGIN)],
                                    &[live(CLOSE), live(PEAKS)],
                                )
                                .is_some()
                                {
                                    this.sheet.scroll = Default::default();
                                    this.sheet.close.focus(w, cx);
                                    cx.notify();
                                }
                            })),
                    ),
            )
            .child(ui.separator())
    }
    pub(super) fn sheet_host(&self, content: Div, w: &Window, cx: &mut Context<Self>) -> Div {
        let r = &self.layers.root;
        if r.current().key() != PANEL {
            return content;
        }
        let s = &self.sheet;
        r.render(
            self.ui,
            |_| content,
            |ui, owner| {
                let mount = ModalMount {
                    root: r,
                    portal: Portal {
                        host: 1,
                        origin: ORIGIN as u64,
                        owner,
                    },
                    host: 1,
                    declared: &[ORIGIN as u64],
                    key: PANEL,
                    viewport: (
                        w.viewport_size().width.into(),
                        w.viewport_size().height.into(),
                    ),
                    trap: &s.trap,
                    scroll: &s.scroll,
                };
                let setting = ui
                    .switch_row(
                        "meters",
                        "Show peak levels",
                        "Keep the highest reading visible.",
                        s.details,
                        true,
                        cx.listener(move |this, checked: &bool, _, cx| {
                            if this.layers.root.owns(owner) {
                                this.sheet.details = *checked;
                                cx.notify();
                            }
                        }),
                    )
                    .track_focus(&s.peaks);
                let mut rows = vec![
                    ui.separator(),
                    ui.row().child(setting),
                    ui.separator(),
                    ui.label("CHANNELS")
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(ui.scale.caption))
                        .text_color(rgb(ui.palette().accent)),
                ];
                for (name, value) in CHANNELS {
                    rows.push(
                        ui.row()
                            .h(px(32.))
                            .justify_between()
                            .font_weight(FontWeight::MEDIUM)
                            .child(ui.label(name))
                            .child(ui.label(if s.details { value } else { "—" })),
                    );
                }
                workspace()
                    .render(
                        mount,
                        ui,
                        &s.close,
                        &[(PEAK_ROW, s.peaks.clone())],
                        rows,
                        cx.listener(Self::dismiss_sheet),
                    )
                    .unwrap_or_else(div)
            },
        )
    }
}
