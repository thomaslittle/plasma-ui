use super::*;
use plasma_ui::focus::{FocusTarget, repair_focus};

impl Gallery {
    pub(super) fn buttons(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let mut actions = ui.row().flex_wrap();
        for (name, kind) in [
            ("Add item", Action::Primary),
            ("Duplicate", Action::Secondary),
            ("Clear", Action::Quiet),
            ("Remove one", Action::Warning),
            ("Delete all", Action::Danger),
        ] {
            let enabled = name == "Add item" || self.count > 0;
            actions = actions.child(ui.button(name, name, kind, enabled).on_click(cx.listener(
                move |this, _, _, cx| {
                    match kind {
                        Action::Primary | Action::Secondary => this.count += 1,
                        Action::Quiet | Action::Danger => this.count = 0,
                        _ => this.count = this.count.saturating_sub(1),
                    }
                    cx.notify();
                },
            )));
        }
        ui.column()
            .child(actions)
            .child(ui.label(format!("Items: {}", self.count)))
    }

    pub(super) fn toggles(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        ui.row()
            .child(
                ui.toggle("mute", "Mute", self.muted, true)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.muted = !this.muted;
                        cx.notify();
                    })),
            )
            .child(ui.toggle("solo", "Solo", !self.muted, false))
            .child(ui.label(if self.muted { "Muted" } else { "Live" }))
    }

    pub(super) fn checkbox(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let all = match self.files {
            [true, true] => CheckState::Checked,
            [false, false] => CheckState::Unchecked,
            _ => CheckState::Mixed,
        };
        let mut list = ui
            .column()
            .gap(px(ui.space.mini))
            .child(
                ui.checkbox("all", "Select all", all, true)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.files = [this.files != [true, true]; 2];
                        cx.notify();
                    })),
            )
            .child(ui.separator());
        let labels = [
            "Hidden files",
            "Ignored files in nested folders and linked workspaces",
        ];
        for (i, label) in labels.into_iter().enumerate() {
            let state = if self.files[i] {
                CheckState::Checked
            } else {
                CheckState::Unchecked
            };
            list = list.child(
                ui.checkbox(("file", i), label, state, true)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.files[i] = !this.files[i];
                        cx.notify();
                    })),
            );
        }
        list.child(ui.checkbox("protected", "Protected files", CheckState::Unchecked, false))
    }

    pub(super) fn tab_strip(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let pages = [
            ("General", &self.versions[0]),
            ("Devices", &self.versions[1]),
            ("Accounts", &self.versions[2]),
        ];
        ui.tab_list(
            "settings",
            &pages,
            self.tab_index,
            self.tab_options,
            cx.listener(|this, index: &usize, w, cx| {
                this.tab_index = *index;
                this.versions[*index].focus(w, cx);
                cx.notify();
            }),
        )
    }

    pub(super) fn tabs_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let opts = self.tab_options;
        let (label, text) = [
            ("General", "Workspace preferences"),
            ("Devices", "Connected devices"),
            ("Accounts", "Account profiles"),
        ][self.tab_index];
        ui.column()
            .items_start()
            .child(self.tab_strip(ui, cx))
            .child(ui.tab_panel("settings-panel", label, ui.label(text)))
            .child(
                ui.row()
                    .child(
                        ui.toggle("vertical-tabs", "Vertical", opts.vertical, true)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.tab_options.vertical = !this.tab_options.vertical;
                                cx.notify();
                            })),
                    )
                    .child(
                        ui.toggle("manual-tabs", "Manual", opts.manual, true)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.tab_options.manual = !this.tab_options.manual;
                                cx.notify();
                            })),
                    )
                    .child(
                        ui.toggle("rtl-tabs", "RTL", opts.rtl, true)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.tab_options.rtl = !this.tab_options.rtl;
                                cx.notify();
                            })),
                    ),
            )
    }

    pub(super) fn segments(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let versions = [
            ("5.0.6", &self.versions[0]),
            ("5.1.0", &self.versions[1]),
            ("5.1.1–5.1.3", &self.versions[2]),
        ];
        ui.column()
            .items_start()
            .child(ui.label("Plugin version"))
            .child(ui.segments(
                "version",
                &versions,
                self.profile,
                false,
                cx.listener(|this, index: &usize, window, cx| {
                    this.versions[*index].focus(window, cx);
                    this.profile = *index;
                    cx.notify();
                }),
            ))
    }

    pub(super) fn activity(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let samples: [u64; 40] = std::array::from_fn(|i| {
            let t = (i as u64 + self.offset) % 79;
            (t * 7) % 19 + (t / 6) % 2 * 32 + 4 + (t * t * 3) % 37
        });
        ui.column()
            .gap(px(ui.space.block))
            .child(ui.activity("Input activity", "evt/s", &samples, cx))
            .child(
                ui.row().child(
                    ui.button("advance", "Next sample", Action::Secondary, true)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.offset = (this.offset + 1) % 79;
                            cx.notify();
                        })),
                ),
            )
    }

    pub(super) fn search(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        use plasma_ui::search::SelectEvent;
        ui.search_select(
            "input-source",
            "Device",
            &self.search,
            self.result,
            cx.listener(|this, event: &SelectEvent, window, cx| {
                if let Some(index) = this.search.apply(*event, window, cx) {
                    this.result = index;
                }
                cx.notify();
            }),
        )
    }

    pub(super) fn switches(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        ui.column()
            .child(ui.switch_row(
                "keyboard",
                "Keyboard",
                "Show keyboard input.",
                self.enabled,
                true,
                cx.listener(|this, checked: &bool, _, cx| {
                    this.enabled = *checked;
                    cx.notify();
                }),
            ))
            .child(ui.separator())
            .child(
                ui.row()
                    .justify_between()
                    .child(ui.label("Show shortcuts"))
                    .child(
                        ui.switch("keys", "Show shortcuts", self.show_keys, self.enabled)
                            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                                this.show_keys = *checked;
                                cx.notify();
                            })),
                    ),
            )
    }

    pub(super) fn text_field(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let name = self.name.read(cx).value();
        let note = if name.trim().is_empty() {
            FieldNote::Error("Enter a source name.")
        } else {
            FieldNote::Help("Use the same name in OBS.")
        };
        ui.field(&self.name, "Source name", note, true)
    }

    pub(super) fn status(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let options = [
            (Tone::Info, "Connecting", "Looking for a local device."),
            (Tone::Success, "Connected", "The keyboard is ready."),
            (Tone::Warning, "Paused", "Input is temporarily paused."),
            (Tone::Error, "Disconnected", "Check the device connection."),
        ];
        let mut choices = ui.row().flex_wrap();
        let mut content = ui.column().gap(px(ui.space.block));
        for (tone, label, detail) in options {
            choices = choices.child(ui.toggle(label, label, self.tone == tone, true).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.tone = tone;
                    cx.notify();
                }),
            ));
            if self.tone == tone {
                content = content
                    .child(ui.status(label, ui.tone(tone)))
                    .child(ui.notice(label, detail, tone));
            }
        }
        ui.column()
            .gap(px(ui.space.block))
            .child(choices)
            .child(content)
    }

    pub(super) fn picker(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let devices = ["Studio keyboard", "USB keypad", "Wireless keyboard"];
        ui.picker(
            "devices",
            "Keyboard",
            &devices,
            self.device,
            cx.listener(|this, index: &usize, _, cx| {
                this.device = *index;
                cx.notify();
            }),
        )
    }

    pub(super) fn icons(&self, ui: Plasma, _: &mut Context<Self>) -> Div {
        let mut grid = ui.row().flex_wrap().gap(px(ui.space.panel));
        for &icon in Icon::ALL {
            grid = grid.child(
                ui.row()
                    .w(px(160.))
                    .h(px(ui.metrics().control))
                    .child(ui.icon(icon, ui.palette().accent))
                    .child(ui.label(icon.name())),
            );
        }
        ui.column().child(grid).child(ui.separator()).child(
            ui.row()
                .child(ui.named_icon("connected", Icon::Status, ui.palette().success, "Connected"))
                .child(ui.label("Standalone image with an accessible name")),
        )
    }

    pub(super) fn confirmation(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let outcome = match self.confirmed {
            None => "No test started",
            Some(true) => "Test started",
            Some(false) => "Cancelled",
        };
        ui.row()
            .child(
                ui.button("review", "Review", Action::Primary, true)
                    .on_click(cx.listener(move |_, _, window, cx| {
                        let respond = cx.listener(|this, ok: &bool, _, cx| {
                            this.confirmed = Some(*ok);
                            cx.notify();
                        });
                        ui.confirmation(
                            Confirmation {
                                title: "Start a test session?".into(),
                                detail: "Use simulated input only. No devices are opened.".into(),
                                action: "Start test".into(),
                                kind: Action::Warning,
                                enabled: true,
                            },
                            window,
                            cx,
                            respond,
                        );
                    })),
            )
            .child(ui.label(outcome))
    }

    pub(super) fn slider(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let level = self.level.read(cx).value().start();
        ui.row()
            .child(ui.label("Volume"))
            .child(div().flex_1().child(ui.slider(&self.level, "Volume", true)))
            .child(ui.label(format!("{level:.0}%")).w(px(48.)).text_right())
    }

    pub(super) fn labels(&self, ui: Plasma, _: &mut Context<Self>) -> Div {
        ui.panel()
            .child(
                ui.row()
                    .justify_between()
                    .child(ui.label("Keyboard").font_weight(FontWeight::SEMIBOLD))
                    .child(ui.label("Connected").text_color(rgb(ui.palette().success))),
            )
            .child(ui.separator())
            .child(
                ui.column()
                    .child(ui.label("Input source"))
                    .child(ui.label("Local device").text_color(rgb(ui.palette().muted))),
            )
    }

    pub(super) fn appearance(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let mut choices = ui.row().flex_wrap();
        for (name, accent) in [
            ("Lilac", Accent::Lilac),
            ("Blue", Accent::Blue),
            ("Mint", Accent::Mint),
            ("Amber", Accent::Amber),
            ("Rose", Accent::Rose),
        ] {
            let sample = Plasma { accent, ..ui };
            choices = choices.child(sample.button(name, name, Action::Primary, true).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.ui.accent = accent;
                    this.ui.install(cx);
                    cx.notify();
                }),
            ));
        }
        let p = ui.palette();
        let mut colors = ui.row().flex_wrap();
        for (name, value) in [
            ("Accent", p.accent),
            ("Focus", p.focus),
            ("Text", p.text),
            ("Border", p.border),
            ("Surface", p.surface),
        ] {
            colors = colors.child(
                ui.column()
                    .w(px(135.))
                    .child(
                        div()
                            .h(px(24.))
                            .rounded(px(ui.corners.control))
                            .bg(rgb(value)),
                    )
                    .child(ui.label(format!("{name}  #{value:06X}"))),
            );
        }
        ui.column().child(choices).child(colors)
    }

    pub(super) fn focus(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let mut row = ui.row().flex_wrap();
        for &index in &self.order {
            let label = ["Remove Inbox", "Remove Archive", "Remove Later"][index];
            row = row.child(
                ui.button(label, label, Action::Secondary, true)
                    .track_focus(&self.handles[index])
                    .on_click(cx.listener(move |this, _, window, cx| {
                        let targets = |ids: &[usize]| {
                            ids.iter()
                                .map(|&id| FocusTarget {
                                    id: &this.handles[id],
                                    disabled: false,
                                })
                                .collect::<Vec<_>>()
                        };
                        let before = targets(&this.order);
                        this.order.retain(|&id| id != index);
                        repair_focus(&before, &targets(&this.order), window, cx);
                        cx.notify();
                    })),
            );
        }
        row.child(
            ui.button("restore", "Restore", Action::Primary, true)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.order = vec![0, 1, 2];
                    cx.notify();
                })),
        )
    }
}
