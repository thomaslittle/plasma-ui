use super::*;

pub(super) struct Demo {
    channels: [bool; 2],
    narrow: bool,
    device: usize,
}

impl Demo {
    pub(super) fn new(_cx: &mut Context<Gallery>) -> Self {
        Self {
            channels: [true, false],
            narrow: false,
            device: 0,
        }
    }
}

impl Gallery {
    pub(super) fn group_box_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let mut controls = ui.column().items_start();
        for (i, name) in ["Microphone", "Desktop audio"].into_iter().enumerate() {
            let state = if self.details.channels[i] {
                CheckState::Checked
            } else {
                CheckState::Unchecked
            };
            controls = controls.child(
                ui.checkbox(("record-source", i), name, state, true)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.details.channels[i] = !this.details.channels[i];
                        cx.notify();
                    })),
            );
        }
        let summary = match self.details.channels {
            [true, true] => "Both sources selected",
            [true, false] => "Microphone only",
            [false, true] => "Desktop audio only",
            [false, false] => "No sources selected",
        };
        ui.column()
            .child(ui.group_box("recording", "Recording sources", controls))
            .child(ui.label(summary))
    }

    pub(super) fn description_list_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let devices = [
            ("Desk microphone", "USB", "Mono · 48 kHz"),
            ("Studio interface", "USB", "Stereo · 96 kHz"),
            ("Headset", "Bluetooth", "Mono · 16 kHz"),
        ];
        let (name, connection, format) = devices[self.details.device];
        let count = devices.len();
        let narrow = self.details.narrow;
        let actions = ui
            .row()
            .flex_wrap()
            .child(
                ui.button("next-detail-device", "Next device", Action::Primary, true)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.details.device = (this.details.device + 1) % count;
                        cx.notify();
                    })),
            )
            .child(
                ui.button(
                    "detail-width",
                    if narrow { "Full width" } else { "Narrow width" },
                    Action::Secondary,
                    true,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.details.narrow = !this.details.narrow;
                    cx.notify();
                })),
            );
        ui.column().child(actions).child(
            ui.panel()
                .w_full()
                .min_w_0()
                .when(narrow, |panel| panel.max_w(px(ui.scale.body * 20.)))
                .child(ui.description_list(
                    "device-details",
                    "Input device",
                    [
                        ("Device", name),
                        ("Connection", connection),
                        ("Format", format),
                    ],
                )),
        )
    }
}
