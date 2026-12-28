//! Controlled disclosures. Hosts retain the choices, focus handles and open IDs.
use crate::{Action, Plasma, choices::Choice, focus::FocusTarget, popup::menu_target};
use gpui::{App, Div, ElementId, Role, SharedString, Window, base::Button, div, prelude::*, px};
use std::{collections::BTreeSet, rc::Rc};

/// Single mode allows closing the last open panel. IDs survive reordering.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Accordion {
    Single(Option<usize>),
    Multiple(BTreeSet<usize>),
}

impl Accordion {
    pub fn expanded(&self, id: usize) -> bool {
        match self {
            Self::Single(open) => *open == Some(id),
            Self::Multiple(open) => open.contains(&id),
        }
    }

    /// Apply an activation request after any application-specific validation.
    pub fn toggle(&mut self, id: usize) {
        match self {
            Self::Single(open) => *open = (*open != Some(id)).then_some(id),
            Self::Multiple(open) => {
                if !open.remove(&id) {
                    open.insert(id);
                }
            }
        }
    }
}

fn destination(order: &[FocusTarget<usize>], from: usize, key: &str) -> Option<usize> {
    match key {
        "up" | "down" | "home" | "end" => menu_target(order, from, key),
        _ => None,
    }
}

impl Plasma {
    fn disclosure_header(self, id: impl Into<ElementId>, item: &Choice, expanded: bool) -> Button {
        self.button(id, item.label.clone(), Action::Secondary, item.enabled)
            .track_focus(&item.handle)
            .aria_expanded(expanded)
            .w_full()
            .justify_start()
            .child(div().flex_1())
            .child(if expanded { "−" } else { "+" })
    }

    fn disclosure_row<E: IntoElement>(
        self,
        header: Button,
        key: usize,
        label: &SharedString,
        expanded: bool,
        body: impl FnOnce() -> E,
    ) -> Div {
        self.column()
            .w_full()
            .flex_none()
            .gap_0()
            .child(header)
            .when(expanded, |row| {
                row.child(
                    div()
                        .id(("disclosure-body", key))
                        .role(Role::Group)
                        .aria_label(label.clone())
                        .px(px(self.metrics().action_pad))
                        .py(px(self.metrics().row_pad))
                        .child(body()),
                )
            })
    }

    /// A click, Enter or Space requests a new value. Closed content is never
    /// built. For programmatic collapse, return focus to the choice handle
    /// before removing a focused child.
    pub fn collapsible<E: IntoElement>(
        self,
        id: &'static str,
        item: &Choice,
        expanded: bool,
        body: impl FnOnce() -> E,
        change: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Div {
        let header = self
            .disclosure_header((id, item.id), item, expanded)
            .when(item.enabled, |b| {
                b.on_click(move |_, w, cx| change(&!expanded, w, cx))
            });
        div().w_full().child(div().id(id).child(self.disclosure_row(
            header,
            item.id,
            &item.label,
            expanded,
            body,
        )))
    }

    /// Supply unique stable IDs and a separate handle per header. Each enabled
    /// header is a Tab stop. Arrows and Home/End move focus without changing
    /// expansion. Apply the requested ID using [Accordion::toggle].
    pub fn accordion<E: IntoElement>(
        self,
        id: &'static str,
        name: impl Into<SharedString>,
        items: &[Choice],
        state: &Accordion,
        body: impl Fn(usize) -> E,
        activate: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Div {
        let mut group = self
            .column()
            .id(id)
            .role(Role::Group)
            .aria_label(name)
            .w_full()
            .gap(px(self.space.seam));
        let order = Rc::new(
            items
                .iter()
                .enumerate()
                .map(|(id, item)| FocusTarget {
                    id,
                    disabled: !item.enabled,
                })
                .collect::<Vec<_>>(),
        );
        let handles = Rc::new(
            items
                .iter()
                .map(|item| item.handle.clone())
                .collect::<Vec<_>>(),
        );
        let activate = Rc::new(activate);
        for (index, item) in items.iter().enumerate() {
            let key = item.id;
            let expanded = state.expanded(key);
            let header =
                self.disclosure_header((id, key), item, expanded)
                    .when(item.enabled, |b| {
                        let order = order.clone();
                        let handles = handles.clone();
                        let activate = activate.clone();
                        b.on_click(move |_, w, cx| activate(&key, w, cx))
                            .on_key_down(move |event, w, cx| {
                                if w.default_prevented() || event.keystroke.modifiers.modified() {
                                    return;
                                }
                                if let Some(target) =
                                    destination(&order, index, &event.keystroke.key)
                                {
                                    w.prevent_default();
                                    cx.stop_propagation();
                                    handles[target].focus(w, cx);
                                }
                            })
                    });
            group =
                group.child(
                    self.disclosure_row(header, item.id, &item.label, expanded, || body(key)),
                );
        }
        div().w_full().child(group)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapsible_builds_content_only_while_expanded() {
        let ui = Plasma::default();
        let mut builds = 0;
        for (expanded, expected) in [(false, 0), (true, 1), (false, 1)] {
            let _row = ui.disclosure_row(
                Button::new("details"),
                0,
                &"Details".into(),
                expanded,
                || {
                    builds += 1;
                    div()
                },
            );
            assert_eq!(builds, expected);
        }
        assert_eq!(builds, 1);
    }

    #[test]
    fn single_replaces_then_closes() {
        let mut state = Accordion::Single(None);
        state.toggle(8);
        state.toggle(3);
        assert!(!state.expanded(8));
        assert!(state.expanded(3));
        state.toggle(3);
        assert_eq!(state, Accordion::Single(None));
    }

    #[test]
    fn multiple_closes_only_the_requested_id() {
        let mut state = Accordion::Multiple(Default::default());
        state.toggle(8);
        state.toggle(3);
        assert!(state.expanded(8) && state.expanded(3));
        state.toggle(8);
        assert!(!state.expanded(8) && state.expanded(3));
    }

    #[test]
    fn only_navigation_keys_move_between_enabled_headers() {
        let order = [0, 1, 2, 3].map(|id| FocusTarget {
            id,
            disabled: id == 0 || id == 2,
        });
        for (key, target) in [("down", 3), ("up", 3), ("end", 3)] {
            assert_eq!(destination(&order, 1, key), Some(target));
        }
        assert_eq!(destination(&order, 3, "home"), Some(1));
        for key in ["enter", "space", "tab", "left", "pagedown"] {
            assert_eq!(destination(&order, 1, key), None);
        }
    }
}
