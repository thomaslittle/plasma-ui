use super::*;
use plasma_ui::{choices::Choice, disclosure::Accordion};

pub(super) struct Demo {
    details: Choice,
    expanded: bool,
    timestamps: bool,
    sections: [Choice; 4],
    open: Accordion,
}

impl Demo {
    pub(super) fn new(cx: &mut Context<Gallery>) -> Self {
        let choice = |id, label: &'static str, enabled| Choice {
            id,
            label: label.into(),
            enabled,
            handle: cx.focus_handle(),
        };
        Self {
            details: choice(0, "Recording options", true),
            expanded: false,
            timestamps: true,
            sections: [
                choice(0, "Keyboard", true),
                choice(1, "Controller disconnected", false),
                choice(2, "Mouse", true),
                choice(3, "Microphone", true),
            ],
            open: Accordion::Single(Some(0)),
        }
    }
}

impl Gallery {
    pub(super) fn collapsible_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let demo = &self.disclosure;
        let toggle = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.disclosure.timestamps = !this.disclosure.timestamps;
            cx.notify();
        });
        ui.column()
            .w_full()
            .child(ui.collapsible(
                "recording-options",
                &demo.details,
                demo.expanded,
                || {
                    ui.checkbox(
                        "recording-timestamps",
                        "Include timestamps",
                        if demo.timestamps {
                            CheckState::Checked
                        } else {
                            CheckState::Unchecked
                        },
                        true,
                    )
                    .on_click(toggle)
                },
                cx.listener(|this, expanded: &bool, _, cx| {
                    this.disclosure.expanded = *expanded;
                    cx.notify();
                }),
            ))
            .child(ui.label(if demo.timestamps {
                "Timestamps included"
            } else {
                "Timestamps hidden"
            }))
    }

    pub(super) fn accordion_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let demo = &self.disclosure;
        let multiple = matches!(demo.open, Accordion::Multiple(_));
        ui.column()
            .w_full()
            .child(
                ui.row().child(
                    ui.toggle("multiple-sections", "Allow multiple open", multiple, true)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let demo = &mut this.disclosure;
                            demo.open = match &demo.open {
                                Accordion::Single(open) => {
                                    Accordion::Multiple(open.iter().copied().collect())
                                }
                                Accordion::Multiple(_) => Accordion::Single(
                                    demo.sections
                                        .iter()
                                        .find(|item| demo.open.expanded(item.id))
                                        .map(|item| item.id),
                                ),
                            };
                            cx.notify();
                        })),
                ),
            )
            .child(ui.accordion(
                "input-sections",
                "Input sources",
                &demo.sections,
                &demo.open,
                |id| {
                    ui.label(match id {
                        0 => "Show shortcut keys during recording.",
                        1 => "Connect a controller to see its buttons.",
                        2 => "Highlight clicks and scroll direction.",
                        _ => "Display a level meter while the microphone is active.",
                    })
                },
                cx.listener(|this, id: &usize, _, cx| {
                    this.disclosure.open.toggle(*id);
                    cx.notify();
                }),
            ))
            .child(ui.label("Use ↑ and ↓ to move between sources. Press Enter or Space to toggle."))
    }
}
