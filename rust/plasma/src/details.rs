//! Labelled groups and responsive, read-only details. Neither container adds
//! a tab stop. The application owns focus, state and handlers on its controls.
use crate::Plasma;
use gpui::{Div, ElementId, IntoElement, Role, SharedString, Stateful, div, prelude::*, px, rgb};

fn nonempty(text: SharedString, fallback: &'static str) -> SharedString {
    if text.trim().is_empty() {
        fallback.into()
    } else {
        text
    }
}

impl Plasma {
    /// Enclose related controls with a visible legend and the same accessible name.
    /// Supply a descriptive legend and a body containing individually named controls.
    pub fn group_box(
        self,
        id: impl Into<ElementId>,
        legend: impl Into<SharedString>,
        body: impl IntoElement,
    ) -> Stateful<Div> {
        let legend = nonempty(legend.into(), "Controls");
        self.panel()
            .w_full()
            .min_w_0()
            .id(id)
            .role(Role::Group)
            .aria_label(legend.clone())
            .child(self.label(legend).text_size(px(self.scale.label)))
            .child(body)
    }

    /// Render ordered pairs, preserving duplicate terms. Each pair wraps as a
    /// unit of reading order, even when the parent is narrower than the window.
    pub fn description_list<T, V>(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        entries: impl IntoIterator<Item = (T, V)>,
    ) -> Stateful<Div>
    where
        T: Into<SharedString>,
        V: Into<SharedString>,
    {
        let mut list = self
            .column()
            .w_full()
            .min_w_0()
            .gap(px(0.))
            .id(id)
            .role(Role::DescriptionList)
            .aria_label(nonempty(name.into(), "Details"));
        for (i, (term, value)) in entries.into_iter().enumerate() {
            let term = nonempty(term.into(), "Field");
            let value = nonempty(value.into(), "None");
            // Fixed bases keep all term columns aligned. Flex wrapping stacks
            // the value below the term when both bases no longer fit.
            let row = div()
                .flex()
                .flex_row()
                .flex_wrap()
                .w_full()
                .min_w_0()
                .gap_x(px(self.metrics().gap))
                .gap_y(px(self.space.mini))
                .py(px(self.metrics().gap))
                .when(i > 0, |row| {
                    row.border_t_1().border_color(rgb(self.palette().border))
                })
                .child(
                    self.label(term.clone())
                        .text_color(rgb(self.palette().muted))
                        .min_w_0()
                        .flex_basis(px(self.scale.body * 10.))
                        .id(("term", i))
                        .role(Role::Term)
                        .aria_label(term),
                )
                .child(
                    self.label(value.clone())
                        .min_w_0()
                        .flex_basis(px(self.scale.body * 16.))
                        .flex_grow(1.)
                        .id(("definition", i))
                        .role(Role::Definition)
                        .aria_label(value),
                );
            list = list.child(row);
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_legend_has_a_name_even_for_blank_input() {
        assert_eq!(&*nonempty(" \t".into(), "Controls"), "Controls");
        assert_eq!(&*nonempty("Audio".into(), "Controls"), "Audio");
        let ui = Plasma::default();
        let _group = ui.group_box("audio", "Audio", ui.column());
    }

    #[test]
    fn details_accept_empty_and_repeated_terms_in_both_densities() {
        for compact in [false, true] {
            let ui = Plasma {
                compact,
                ..Default::default()
            };
            let _empty =
                ui.description_list("empty", "Devices", std::iter::empty::<(&str, &str)>());
            let mut rows = [("Input", "Mic"), ("Input", ""), ("Output", "Monitor")].into_iter();
            let _list = ui.description_list("audio", "Devices", &mut rows);
            assert_eq!(rows.len(), 0);
        }
        assert_eq!(&*nonempty("".into(), "None"), "None");
    }
}
