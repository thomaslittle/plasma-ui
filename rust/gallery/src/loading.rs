use super::*;
use plasma_ui::loading::{Motion, Skeleton, Spinner};

pub(super) struct Demo {
    spinning: bool,
    pending: bool,
    reduced: bool,
}

impl Demo {
    pub(super) fn new(_w: &mut Window, _cx: &mut Context<Gallery>) -> Self {
        Self {
            spinning: true,
            pending: true,
            reduced: false,
        }
    }

    fn motion(&self) -> Motion {
        if self.reduced {
            Motion::Reduced
        } else {
            Motion::System
        }
    }
}

impl Gallery {
    fn loading_controls(
        &self,
        ui: Plasma,
        loading: bool,
        select: fn(&mut Demo) -> &mut bool,
        cx: &mut Context<Self>,
    ) -> Div {
        ui.row()
            .flex_wrap()
            .child(
                ui.toggle("loading-active", "Loading", loading, true)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let active = select(&mut this.loading);
                        *active = !*active;
                        cx.notify();
                    })),
            )
            .child(
                ui.toggle(
                    "loading-motion",
                    "Reduce motion",
                    self.loading.reduced,
                    true,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.loading.reduced = !this.loading.reduced;
                    cx.notify();
                })),
            )
    }

    pub(super) fn spinner_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let active = self.loading.spinning;
        let status = if active {
            ui.spinner(
                "sync",
                "Syncing devices",
                Spinner {
                    motion: self.loading.motion(),
                },
            )
        } else {
            ui.loading_status(
                "sync",
                "Devices synced",
                false,
                ui.row()
                    .child(ui.icon(Icon::Device, ui.palette().success))
                    .child(ui.label("Devices synced")),
            )
        };
        ui.column()
            .child(self.loading_controls(ui, active, |demo| &mut demo.spinning, cx))
            .child(ui.panel().child(status))
    }

    pub(super) fn skeleton_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let active = self.loading.pending;
        let side = px(ui.metrics().detail);
        let status = if active {
            let shapes = ui.row().child(ui.skeleton(Skeleton::Circle)).child(
                ui.column()
                    .flex_1()
                    .child(ui.skeleton(Skeleton::Line(0.72)))
                    .child(ui.skeleton(Skeleton::Line(0.44))),
            );
            ui.skeleton_group(
                "device-summary",
                "Loading device",
                self.loading.motion(),
                shapes,
            )
        } else {
            let device = ui
                .row()
                .child(
                    div()
                        .size(side)
                        .rounded_full()
                        .bg(rgb(ui.palette().control))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(ui.icon(Icon::Device, ui.palette().accent)),
                )
                .child(
                    ui.column()
                        .child(ui.label("Studio microphone"))
                        .child(ui.label("Connected")),
                );
            ui.loading_status(
                "device-summary",
                "Studio microphone, connected",
                false,
                device,
            )
        };
        ui.column()
            .child(self.loading_controls(ui, active, |demo| &mut demo.pending, cx))
            .child(ui.panel().max_w(px(320.)).child(status))
    }
}
