use super::*;
use plasma_ui::markers::{Tag, TagEvent};

const LABELS: [&str; 3] = ["Audio", "Video", "Input"];
const INITIAL: [Option<bool>; 3] = [Some(true), Some(false), Some(false)];

pub(super) struct Demo {
    unread: usize,
    tags: [Option<bool>; 3],
    restore: FocusHandle,
}

impl Demo {
    pub(super) fn new(cx: &mut Context<Gallery>) -> Self {
        Self {
            unread: 98,
            tags: INITIAL,
            restore: cx.focus_handle(),
        }
    }
}

impl Gallery {
    pub(super) fn badge_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let unread = self.markers.unread;
        ui.column()
            .child(
                ui.row()
                    .child(
                        ui.button("add-message", "Add message", Action::Primary, true)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.markers.unread = this.markers.unread.saturating_add(1);
                                cx.notify();
                            })),
                    )
                    .child(
                        ui.button("read-all", "Mark all read", Action::Secondary, true)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.markers.unread = 0;
                                cx.notify();
                            })),
                    )
                    .child(
                        ui.button("reset-unread", "Reset", Action::Quiet, true)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.markers.unread = 98;
                                cx.notify();
                            })),
                    ),
            )
            .child(
                ui.row()
                    .child(ui.label("Inbox"))
                    .child(ui.badge("unread", "Unread messages", unread, 99))
                    .child(ui.label(format!("{unread} unread"))),
            )
    }

    pub(super) fn tag_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let mut tags = ui.row().flex_wrap();
        for (i, label) in LABELS.into_iter().enumerate() {
            let Some(selected) = self.markers.tags[i] else {
                continue;
            };
            tags = tags.child(ui.tag(
                ("filter", i),
                label,
                Tag {
                    selected: Some(selected),
                    removable: true,
                    disabled: false,
                },
                cx.listener(move |this, event: &TagEvent, window, cx| {
                    this.markers.tags[i] = match *event {
                        TagEvent::Select(value) => Some(value),
                        TagEvent::Remove => {
                            this.markers.restore.focus(window, cx);
                            None
                        }
                    };
                    cx.notify();
                }),
            ));
        }
        let selected = self
            .markers
            .tags
            .iter()
            .filter(|v| **v == Some(true))
            .count();
        ui.column()
            .child(tags.child(ui.tag(
                "locked",
                "System",
                Tag {
                    selected: Some(false),
                    disabled: true,
                    ..Tag::default()
                },
                |_, _, _| {},
            )))
            .child(
                ui.row()
                    .child(
                        ui.button("restore-tags", "Reset filters", Action::Secondary, true)
                            .track_focus(&self.markers.restore)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.markers.tags = INITIAL;
                                cx.notify();
                            })),
                    )
                    .child(ui.label(format!("{selected} selected"))),
            )
    }
}
