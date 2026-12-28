//! Controlled markers using the provisional Blood Plasma palette and spacing.
use crate::{Action, Plasma};
use gpui::{App, Div, ElementId, Role, SharedString, Stateful, Window, div, prelude::*, px, rgb};
use std::rc::Rc;

fn count_text(subject: &str, count: usize, limit: usize) -> (String, String) {
    let visible = if count > limit {
        format!("{limit}+")
    } else {
        count.to_string()
    };
    (visible, format!("{subject}: {count}"))
}

/// A missing selection state makes the label passive. Removal is independent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tag {
    pub selected: Option<bool>,
    pub removable: bool,
    pub disabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TagEvent {
    Select(bool),
    Remove,
}

impl Tag {
    fn selection_event(self) -> Option<TagEvent> {
        self.selected
            .filter(|_| !self.disabled)
            .map(|value| TagEvent::Select(!value))
    }

    fn removal_event(self) -> Option<TagEvent> {
        (self.removable && !self.disabled).then_some(TagEvent::Remove)
    }
}

impl Plasma {
    /// Non-focusable status. Only the visual count is capped. Use a stable ID
    /// and a subject such as "Unread messages" for the accessible name.
    pub fn badge(
        self,
        id: impl Into<ElementId>,
        subject: &str,
        count: usize,
        limit: usize,
    ) -> Stateful<Div> {
        let (visible, name) = count_text(subject, count, limit);
        let p = self.palette();
        let (fill, ink) = if count == 0 {
            (p.control, p.text)
        } else {
            (p.accent, p.active_thumb)
        };
        let size = self.scale.body + self.metrics().gap * 2.;
        div()
            .id(id)
            .role(Role::Status)
            .aria_label(name)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .h(px(size))
            .min_w(px(size))
            .px(px(self.space.related))
            .rounded(px(size / 2.))
            .bg(rgb(fill))
            .text_color(rgb(ink))
            .text_size(px(self.scale.body))
            .child(visible)
    }

    /// Keep the ID stable per item. The toggle and remove button are sibling
    /// Tab stops with native Kit activation. The host applies each request
    /// and moves focus to a surviving control after removal.
    pub fn tag(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        tag: Tag,
        on_event: impl Fn(&TagEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let label = label.into();
        let p = self.palette();
        let mut row = self
            .row()
            .id(id)
            .gap(px(self.space.mini))
            .flex_none()
            .rounded(px(self.corners.control))
            .bg(rgb(p.control));
        let handler = Rc::new(on_event);
        if let Some(selected) = tag.selected {
            let mut toggle = self
                .toggle("select", label.clone(), selected, !tag.disabled)
                .px(px(self.space.inline_gap));
            if let Some(event) = tag.selection_event() {
                let handler = handler.clone();
                toggle = toggle.on_click(move |_, w, cx| handler(&event, w, cx));
            }
            row = row.child(toggle);
        } else {
            row = row.child(
                self.label(label.clone())
                    .px(px(self.space.inline_gap))
                    .py(px(self.space.stack))
                    .text_color(rgb(if tag.disabled { p.muted } else { p.text })),
            );
        }
        if tag.removable {
            let mut remove = self
                .button("remove", "×", Action::Quiet, !tag.disabled)
                .accessibility_label(format!("Remove {label}"))
                .px(px(self.space.stack));
            if let Some(event) = tag.removal_event() {
                remove = remove.on_click(move |_, w, cx| handler(&event, w, cx));
            }
            row = row.child(remove);
        }
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_caps_only_the_visible_count() {
        for (count, visible) in [(0, "0"), (99, "99"), (100, "99+"), (usize::MAX, "99+")] {
            let (text, name) = count_text("Unread", count, 99);
            assert_eq!(text, visible);
            assert_eq!(name, format!("Unread: {count}"));
        }
    }

    #[test]
    fn selection_and_removal_are_independent() {
        for selected in [None, Some(false), Some(true)] {
            for removable in [false, true] {
                let tag = Tag {
                    selected,
                    removable,
                    disabled: false,
                };
                assert_eq!(
                    tag.selection_event(),
                    selected.map(|v| TagEvent::Select(!v))
                );
                assert_eq!(tag.removal_event(), removable.then_some(TagEvent::Remove));
                let disabled = Tag {
                    disabled: true,
                    ..tag
                };
                assert_eq!(disabled.selection_event(), None);
                assert_eq!(disabled.removal_event(), None);
            }
        }
    }
}
