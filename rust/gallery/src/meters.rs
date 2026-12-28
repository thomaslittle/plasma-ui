use super::*;
use plasma_ui::meters::{AspectRatio, Progress};
#[derive(Default)]
pub(super) struct Demo {
    step: usize,
    square: bool,
}
impl Gallery {
    pub(super) fn progress_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let step = self.meters.step;
        let value = if step == 5 {
            Progress::default()
        } else {
            Progress::measured(step as f64, 4.)
        };
        let status = if step == 5 {
            "Waiting for total".to_string()
        } else {
            format!("{step} of 4 files")
        };
        ui.column()
            .child(
                ui.row()
                    .child(
                        ui.button(
                            "advance",
                            if step < 4 {
                                "Advance"
                            } else if step == 4 {
                                "Unknown total"
                            } else {
                                "Reset"
                            },
                            Action::Secondary,
                            true,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.meters.step = (this.meters.step + 1) % 6;
                            cx.notify();
                        })),
                    )
                    .child(ui.label(status)),
            )
            .child(ui.progress("files", "Files copied", value))
    }
    pub(super) fn aspect_ratio_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let square = self.meters.square;
        let ratio = AspectRatio::new(16., if square { 16. } else { 9. }).unwrap();
        ui.column()
            .items_start()
            .child(
                ui.toggle("square", "Square", square, true)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.meters.square = !this.meters.square;
                        cx.notify();
                    })),
            )
            .child(
                div().w_full().max_w(px(256.)).child(
                    ratio.frame(
                        ui.row()
                            .size_full()
                            .justify_center()
                            .bg(rgb(ui.palette().surface))
                            .child(ui.icon(Icon::Device, ui.palette().accent))
                            .child(ui.label(if square { "1 × 1" } else { "16 × 9" })),
                    ),
                ),
            )
    }
}
