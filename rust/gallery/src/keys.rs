use super::*;
use plasma_ui::{
    keyboard::Movement,
    keys::{GroupButton, Key, Platform, readable_chord},
};

pub(super) struct Demo {
    platform: Platform,
    handles: [FocusHandle; 3],
    cursor: usize,
    count: usize,
}

impl Demo {
    pub(super) fn new(cx: &mut Context<Gallery>) -> Self {
        Self {
            platform: Platform::native(),
            handles: std::array::from_fn(|_| cx.focus_handle()),
            cursor: 0,
            count: 0,
        }
    }
}

impl Gallery {
    pub(super) fn kbd_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let platform = self.keys.platform;
        let mut picker = ui.row().flex_wrap();
        for (i, (name, target)) in [
            ("Linux", Platform::Linux),
            ("Windows", Platform::Windows),
            ("macOS", Platform::Mac),
        ]
        .into_iter()
        .enumerate()
        {
            picker = picker.child(
                ui.toggle(("kbd-platform", i), name, platform == target, true)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.keys.platform = target;
                        cx.notify();
                    })),
            );
        }
        let mut page = ui.column().child(picker);
        for (id, chord) in [
            ("kbd-search", &[Key::Primary, Key::Text("K")][..]),
            ("kbd-switch", &[Key::Alt, Key::Tab][..]),
            ("kbd-move", &[Key::System, Key::Shift, Key::Right][..]),
        ] {
            page = page.child(
                ui.row()
                    .flex_wrap()
                    .child(ui.kbd(id, platform, chord))
                    .child(ui.label(readable_chord(platform, chord))),
            );
        }
        page
    }

    pub(super) fn button_group_demo(&self, ui: Plasma, cx: &mut Context<Self>) -> Div {
        let state = &self.keys;
        let buttons = [0, 1, 2].map(|i| GroupButton {
            label: ["Add", "Remove", "Reset"][i],
            handle: &state.handles[i],
            enabled: i != 1 || state.count > 0,
        });
        ui.column()
            .child(ui.row().child(ui.button_group(
                "keys-counter",
                "Item count",
                &buttons,
                state.cursor,
                cx.listener(|this, event: &Movement<usize>, window, cx| {
                    let state = &mut this.keys;
                    state.cursor = event.target;
                    if event.activate {
                        state.count = match event.target {
                            0 => state.count.saturating_add(1),
                            1 => state.count.saturating_sub(1),
                            _ => 0,
                        };
                        if event.target == 1 && state.count == 0 {
                            state.cursor = 0;
                            state.handles[0].focus(window, cx);
                        }
                    }
                    cx.notify();
                }),
            )))
            .child(ui.label(format!("Items: {}", state.count)))
            .child(ui.label(
                "Use Left, Right, Home or End to move. Press Enter or Space to run an action.",
            ))
    }
}
