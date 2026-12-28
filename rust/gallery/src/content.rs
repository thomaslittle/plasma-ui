use super::*;
use plasma_ui::content::{Empty, Item};

const PROFILES: [(&str, &str, Icon); 3] = [
    ("Studio", "Microphone and mixer", Icon::Activity),
    ("Desktop", "Keyboard and display", Icon::Keyboard),
    ("Travel", "Offline · selection unavailable", Icon::Device),
];

pub(super) struct Demo {
    selected: [bool; PROFILES.len()],
    pinned: [bool; PROFILES.len()],
    created: bool,
    profile_action: FocusHandle,
}

impl Demo {
    pub(super) fn new(_w: &mut Window, cx: &mut Context<Gallery>) -> Self {
        Self {
            selected: [true, false, false],
            pinned: [false; PROFILES.len()],
            created: false,
            profile_action: cx.focus_handle(),
        }
    }
}

impl Gallery {
    pub(super) fn item_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let mut list = ui.column();
        for (i, (name, detail, icon)) in PROFILES.into_iter().enumerate() {
            let pinned = self.content.pinned[i];
            let pin = ui
                .toggle(("pin-profile", i), "Pin", pinned, true)
                .accessibility_label(format!("Pin {name}"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.content.pinned[i] = !this.content.pinned[i];
                    cx.notify();
                }));
            list = list.child(
                ui.selectable_item(
                    ("profile", i),
                    Item::new(name).media(icon).detail(detail),
                    self.content.selected[i],
                    i != 2,
                    cx.listener(move |this, selected: &bool, _, cx| {
                        this.content.selected[i] = *selected;
                        cx.notify();
                    }),
                )
                .child(pin),
            );
        }
        let selected = self.content.selected.iter().filter(|&&v| v).count();
        let pinned = self.content.pinned.iter().filter(|&&v| v).count();
        list.child(ui.separator())
            .child(ui.label(format!("{selected} selected · {pinned} pinned")))
    }

    pub(super) fn empty_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let created = self.content.created;
        let (label, kind) = if created {
            ("Remove profile", Action::Secondary)
        } else {
            ("Create profile", Action::Primary)
        };
        // Reuse one handle across both branches so keyboard users can reverse the action.
        let action = ui
            .button("profile-action", label, kind, true)
            .track_focus(&self.content.profile_action)
            .on_click(cx.listener(|this, _, w, cx| {
                this.content.created = !this.content.created;
                this.content.profile_action.focus(w, cx);
                cx.notify();
            }));
        let body = if created {
            ui.item(
                "current-profile",
                Item::new("Studio")
                    .media(Icon::Activity)
                    .detail("Microphone and mixer"),
            )
            .child(action)
        } else {
            ui.empty(
                "no-profiles",
                Empty::new(
                    "No profiles yet",
                    "Create a profile to save your device settings.",
                )
                .media(Icon::Device),
            )
            .child(action)
        };
        ui.column().child(body)
    }
}
