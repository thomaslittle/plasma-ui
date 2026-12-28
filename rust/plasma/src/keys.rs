//! Display-only shortcut hints and a horizontal group of independent actions.
use crate::{
    Action, Plasma,
    focus::FocusTarget,
    keyboard::{KeyGroup, Movement, RovingFocus},
    tokens::Interaction,
};
use gpui::{App, Div, FocusHandle, Role, SharedString, Window, div, prelude::*, px, rgb};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Mac,
    Windows,
    Linux,
}

impl Platform {
    pub const fn native() -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Linux
        }
    }
}

/// Supply keys in display order. Primary maps to the platform command modifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key<'a> {
    Primary,
    Control,
    Alt,
    Shift,
    System,
    Enter,
    Escape,
    Space,
    Tab,
    Left,
    Right,
    Up,
    Down,
    Text(&'a str),
}

impl<'a> Key<'a> {
    fn names(self, platform: Platform) -> (&'a str, &'a str) {
        use Key::*;
        match (self, platform) {
            (Primary | System, Platform::Mac) => ("⌘", "Command"),
            (Control, Platform::Mac) => ("⌃", "Control"),
            (Primary | Control, _) => ("Ctrl", "Control"),
            (System, Platform::Windows) => ("Win", "Windows"),
            (System, Platform::Linux) => ("Super", "Super"),
            (Alt, Platform::Mac) => ("⌥", "Option"),
            (Alt, _) => ("Alt", "Alt"),
            (Shift, Platform::Mac) => ("⇧", "Shift"),
            (Shift, _) => ("Shift", "Shift"),
            (Enter, Platform::Mac) => ("↩", "Return"),
            (Enter, _) => ("Enter", "Enter"),
            (Escape, _) => ("Esc", "Escape"),
            (Space, _) => ("Space", "Space"),
            (Tab, _) => ("Tab", "Tab"),
            (Left, _) => ("←", "Left arrow"),
            (Right, _) => ("→", "Right arrow"),
            (Up, _) => ("↑", "Up arrow"),
            (Down, _) => ("↓", "Down arrow"),
            (Text(s), _) => (s, s),
        }
    }
}

pub fn readable_chord(platform: Platform, keys: &[Key<'_>]) -> String {
    let mut label = String::new();
    for key in keys {
        if !label.is_empty() {
            label.push_str(" + ");
        }
        label.push_str(key.names(platform).1);
    }
    label
}

pub struct GroupButton<'a> {
    pub label: &'a str,
    pub handle: &'a FocusHandle,
    pub enabled: bool,
}

fn tab_stop(order: &[FocusTarget<usize>], cursor: usize) -> Option<usize> {
    let mut focus = RovingFocus::default();
    focus.activate(order, cursor);
    focus.stop(order)
}

fn movement(order: &[FocusTarget<usize>], from: usize, key: &str) -> Option<Movement<usize>> {
    RovingFocus::default().navigate(KeyGroup::default(), order, from, key)
}

impl Plasma {
    /// A named, non-focusable hint. Binding the shortcut remains the host's responsibility.
    pub fn kbd(self, id: &'static str, platform: Platform, keys: &[Key<'_>]) -> Div {
        if keys.is_empty() {
            return div();
        }
        let p = self.palette();
        let mut caps = self
            .row()
            .flex_none()
            .gap(px(self.space.tight))
            .id(id)
            .role(Role::Group)
            .aria_label(readable_chord(platform, keys));
        for key in keys {
            caps = caps.child(
                div()
                    .flex_none()
                    .bg(rgb(p.control))
                    .border(px(Interaction::default().stroke))
                    .border_color(rgb(p.outline))
                    .rounded(px(self.corners.mark))
                    .px(px(self.space.inline_gap))
                    .py(px(self.space.mini))
                    .text_size(px(self.scale.body))
                    .text_color(rgb(p.text))
                    .child(key.names(platform).0.to_owned()),
            );
        }
        div().child(caps)
    }

    /// Keep one stable handle per action. Store the reported target index as
    /// the next cursor, and run the action only when `activate` is true.
    pub fn button_group(
        self,
        id: &'static str,
        name: impl Into<SharedString>,
        buttons: &[GroupButton<'_>],
        cursor: usize,
        change: impl Fn(&Movement<usize>, &mut Window, &mut App) + 'static,
    ) -> Div {
        if buttons.is_empty() {
            return div();
        }
        let order: Rc<[_]> = buttons
            .iter()
            .enumerate()
            .map(|(id, item)| FocusTarget {
                id,
                disabled: !item.enabled,
            })
            .collect();
        let stop = tab_stop(&order, cursor);
        let handles: Rc<[_]> = buttons.iter().map(|item| item.handle.clone()).collect();
        let change = Rc::new(change);
        let mut group = self
            .row()
            .gap_0()
            .flex_none()
            .id(id)
            .role(Role::Group)
            .aria_label(name);
        for (i, item) in buttons.iter().enumerate() {
            let mut button = self
                .button(
                    (id, i),
                    item.label.to_owned(),
                    Action::Secondary,
                    item.enabled,
                )
                .track_focus(item.handle)
                .tab_stop(stop == Some(i))
                .border_color(rgb(self.palette().outline))
                .when(i > 0, |b| b.rounded_l(px(0.)).border_l(px(0.)))
                .when(i + 1 < buttons.len(), |b| b.rounded_r(px(0.)));
            if item.enabled {
                let order = order.clone();
                let targets = handles.clone();
                let handle = handles[i].clone();
                let navigate = change.clone();
                let click = change.clone();
                button = button
                    .on_key_down(move |event, window, cx| {
                        if event.keystroke.modifiers.modified() || window.default_prevented() {
                            return;
                        }
                        if let Some(next) = movement(&order, i, &event.keystroke.key) {
                            window.prevent_default();
                            cx.stop_propagation();
                            targets[next.target].focus(window, cx);
                            navigate(&next, window, cx);
                        }
                    })
                    .on_click(move |_, window, cx| {
                        handle.focus(window, cx);
                        click(
                            &Movement {
                                target: i,
                                activate: true,
                            },
                            window,
                            cx,
                        );
                    });
            }
            group = group.child(button);
        }
        div().child(group)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_keep_display_order_and_expand_symbols() {
        let keys = [Key::Primary, Key::Alt, Key::Left];
        assert_eq!(
            readable_chord(Platform::Mac, &keys),
            "Command + Option + Left arrow"
        );
        assert_eq!(
            readable_chord(Platform::Windows, &keys),
            "Control + Alt + Left arrow"
        );
        assert_eq!(Key::Primary.names(Platform::Mac).0, "⌘");
        assert_eq!(Key::System.names(Platform::Windows).0, "Win");
        assert_eq!(Key::System.names(Platform::Linux).0, "Super");
        assert_eq!(readable_chord(Platform::Linux, &[]), "");
    }

    #[test]
    fn group_navigation_skips_disabled_without_activation() {
        let order = [0, 1, 2].map(|id| FocusTarget {
            id,
            disabled: id == 1,
        });
        assert_eq!(tab_stop(&order, 1), Some(0));
        assert_eq!(tab_stop(&order, 2), Some(2));
        for (from, key, target) in [
            (0, "right", 2),
            (0, "left", 2),
            (2, "right", 0),
            (2, "home", 0),
            (0, "end", 2),
        ] {
            assert_eq!(
                movement(&order, from, key),
                Some(Movement {
                    target,
                    activate: false
                })
            );
        }
        for key in ["enter", "space", "tab", "down"] {
            assert_eq!(movement(&order, 0, key), None);
        }
        assert_eq!(tab_stop(&order[1..2], 1), None);
        assert_eq!(tab_stop(&[], 0), None);
    }
}
