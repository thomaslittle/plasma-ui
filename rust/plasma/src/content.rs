//! Content rows and empty states. Hosts own selection and action callbacks.
use crate::{Icon, Plasma, mix, tokens::Interaction};
use gpui::{
    App, Div, ElementId, FontWeight, Role, SharedString, Stateful, Toggled, Window, base::Button,
    prelude::*, px, rgb,
};

fn title_or(title: SharedString, fallback: &'static str) -> SharedString {
    if title.trim().is_empty() {
        fallback.into()
    } else {
        title
    }
}

/// The optional icon is decorative. Include any essential meaning in the text.
pub struct Item {
    title: SharedString,
    detail: Option<SharedString>,
    media: Option<Icon>,
}

impl Item {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title_or(title.into(), "Item"),
            detail: None,
            media: None,
        }
    }

    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        self.detail = (!text.trim().is_empty()).then_some(text);
        self
    }

    pub fn media(mut self, icon: Icon) -> Self {
        self.media = Some(icon);
        self
    }

    fn body(self, ui: Plasma, enabled: bool, selected: bool) -> Div {
        let p = ui.palette();
        let m = ui.metrics();
        let ink = if enabled { p.text } else { p.muted };
        let mut copy = ui.column().flex_1().min_w_0().gap(px(ui.space.seam)).child(
            ui.label(self.title)
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(ui.scale.label))
                .text_color(rgb(ink)),
        );
        if let Some(detail) = self.detail {
            copy = copy.child(ui.label(detail).text_color(rgb(p.muted)));
        }
        let mut body = ui
            .row()
            .w_full()
            .min_w_0()
            .px(px(m.inset))
            .py(px(m.row_pad));
        if let Some(icon) = self.media {
            body = body.child(ui.icon(icon, ink));
        }
        body.child(copy).when(selected, |row| {
            row.child(ui.icon(Icon::Status, if enabled { p.accent } else { p.muted }))
        })
    }
}

/// A title and guidance with an optional decorative icon.
pub struct Empty {
    title: SharedString,
    guidance: SharedString,
    media: Option<Icon>,
}

impl Empty {
    pub fn new(title: impl Into<SharedString>, guidance: impl Into<SharedString>) -> Self {
        Self {
            title: title_or(title.into(), "No items"),
            guidance: guidance.into(),
            media: None,
        }
    }

    pub fn media(mut self, icon: Icon) -> Self {
        self.media = Some(icon);
        self
    }
}

fn selection_request(selected: bool, enabled: bool) -> Option<bool> {
    enabled.then_some(!selected)
}

impl Plasma {
    /// A passive row. Append independent trailing actions with `.child(button)`.
    pub fn item(self, id: impl Into<ElementId>, item: Item) -> Stateful<Div> {
        self.row()
            .w_full()
            .min_w_0()
            .id(id)
            .role(Role::Group)
            .aria_label(item.title.clone())
            .child(item.body(self, true, false).flex_1())
    }

    /// The leading content is one toggle. Append trailing actions to the returned
    /// group so each remains independently operable even when selection is disabled.
    pub fn selectable_item(
        self,
        id: impl Into<ElementId>,
        item: Item,
        selected: bool,
        enabled: bool,
        on_select: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        let p = self.palette();
        let fill = if selected {
            mix(p.surface, p.accent, Interaction::default().selected_mix)
        } else {
            p.surface
        };
        let mut button = Button::new("select")
            .accessibility_label(item.title.clone())
            .disabled(!enabled)
            .tab_stop(enabled)
            .selected(selected)
            .aria_toggled(if selected {
                Toggled::True
            } else {
                Toggled::False
            })
            .flex_1()
            .min_w_0()
            .min_h(px(self.metrics().control))
            .rounded(px(self.corners.control))
            .bg(rgb(fill))
            .border_1()
            .border_color(rgb(if selected && enabled {
                p.accent
            } else {
                p.border
            }));
        if let Some(detail) = item.detail.clone() {
            button = button.aria_description(detail);
        }
        if let Some(next) = selection_request(selected, enabled) {
            button = button
                .hover(move |s| s.bg(rgb(p.hover)))
                .focus_visible(move |s| s.border_color(rgb(p.focus)))
                .on_click(move |_, window, cx| on_select(&next, window, cx));
        }
        self.row()
            .w_full()
            .min_w_0()
            .id(id)
            .role(Role::Group)
            .aria_label(item.title.clone())
            .child(button.child(item.body(self, enabled, selected)))
    }

    /// Append an optional action with `.child(button)`. The panel itself is
    /// passive and adds no tab stop.
    pub fn empty(self, id: impl Into<ElementId>, empty: Empty) -> Stateful<Div> {
        let p = self.palette();
        let mut panel = self
            .panel()
            .w_full()
            .min_w_0()
            .items_center()
            .id(id)
            .role(Role::Group)
            .aria_label(empty.title.clone());
        if let Some(icon) = empty.media {
            panel = panel.child(self.icon(icon, p.accent));
        }
        panel = panel.child(
            self.label(empty.title)
                .text_size(px(self.scale.title))
                .font_weight(FontWeight::MEDIUM),
        );
        if !empty.guidance.trim().is_empty() {
            panel = panel.child(self.label(empty.guidance).text_color(rgb(p.muted)));
        }
        panel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_enabled_selection_requests_a_change() {
        assert_eq!(selection_request(false, true), Some(true));
        assert_eq!(selection_request(true, true), Some(false));
        for selected in [false, true] {
            assert_eq!(selection_request(selected, false), None);
        }
    }

    #[test]
    fn blank_detail_clears_previous_description_without_losing_media() {
        let item = Item::new("Studio")
            .media(Icon::Device)
            .detail("Online")
            .detail(" \n");
        assert!(item.detail.is_none());
        assert_eq!(item.media, Some(Icon::Device));
        assert_eq!(item.title.as_ref(), "Studio");
    }

    #[test]
    fn blank_titles_keep_groups_named_and_preserve_guidance() {
        assert_eq!(Item::new(" ").title.as_ref(), "Item");
        let empty = Empty::new("\t", "Connect a device").media(Icon::Device);
        assert_eq!(empty.title.as_ref(), "No items");
        assert_eq!(empty.guidance.as_ref(), "Connect a device");
        assert_eq!(empty.media, Some(Icon::Device));
    }
}
