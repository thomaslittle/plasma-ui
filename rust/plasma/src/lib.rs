//! Blood Plasma styling for GPUI Kit. Applications retain entities and callbacks.
pub mod activity;
pub mod checkbox;
pub mod choices;
pub mod content;
pub mod details;
pub mod disclosure;
pub mod dismissal;
pub mod drawer;
pub mod keyboard;
pub mod keys;
pub mod layer;
pub mod layout;
pub mod loading;
pub mod markers;
pub mod menu;
pub mod sheet;

pub mod meters;

pub mod modal;
pub mod placement;
pub mod popup;
pub mod preview;
pub mod root;
pub mod schedule;
pub mod scrolling;
pub mod search;
pub mod slot;
pub mod typography;
pub use checkbox::{CheckState, Checkbox};
pub mod confirmation;
pub mod segments;
pub use confirmation::Confirmation;
pub mod focus;
pub mod forms;
pub use forms::{FieldNote, Tone};
pub mod icons;
pub use icons::Icon;
pub mod tokens;
use gpui::base::Button;
use gpui::component::{
    Disableable,
    input::{Input, InputState},
    slider::{Slider, SliderState},
    switch::Switch,
    theme::{Theme, ThemeMode},
};
use gpui::{App, Div, ElementId, Entity, SharedString, div, prelude::*, px, rgb};
use tokens::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mode {
    #[default]
    Dark,
    Light,
    Contrast,
}
#[derive(Clone, Copy, Debug, Default)]
pub enum Accent {
    #[default]
    Lilac,
    Blue,
    Mint,
    Amber,
    Rose,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Plasma {
    pub mode: Mode,
    pub accent: Accent,
    pub compact: bool,
    pub space: Spacing,
    pub corners: Corners,
    pub scale: TypeScale,
}
#[derive(Clone, Copy, Debug)]
pub enum Action {
    Primary,
    Secondary,
    Quiet,
    Danger,
    Warning,
}

fn mix(base: u32, ink: u32, amount: f32) -> u32 {
    let channel = |shift: u32| {
        let a = ((base >> shift) & 255) as f32;
        let b = ((ink >> shift) & 255) as f32;
        ((a + (b - a) * amount).round() as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

impl Plasma {
    pub fn palette(self) -> Palette {
        let (mut p, accents) = match self.mode {
            Mode::Dark => (DARK, DARK_ACCENTS),
            Mode::Light => (LIGHT, LIGHT_ACCENTS),
            Mode::Contrast => (CONTRAST, CONTRAST_ACCENTS),
        };
        p.accent = accents[self.accent as usize];
        p
    }
    pub fn metrics(self) -> Metrics {
        metrics(self.compact, self.space)
    }

    /// Opt in at startup or on a mode change, after gpui::init. Affects all Kit windows.
    pub fn install(self, cx: &mut App) {
        let font = Theme::global(cx).font_family.clone();
        Theme::change(
            if self.mode == Mode::Light {
                ThemeMode::Light
            } else {
                ThemeMode::Dark
            },
            None,
            cx,
        );
        Theme::update(cx, |theme| {
            theme.font_family = font;
            theme.shadow = false;
            theme.radius = px(self.corners.control);
            theme.radius_lg = px(self.corners.dialog);
            self.style_controls(theme);
        });
    }

    /// Call from the host's Theme::update to keep its own mode and font policy.
    pub fn style_controls(self, theme: &mut Theme) {
        let c = &mut theme.colors;
        let interaction = Interaction::default();
        let p = self.palette();
        c.background = rgb(p.background).into();
        c.foreground = rgb(p.text).into();
        c.border = rgb(p.border).into();
        c.input = rgb(p.outline).into();
        c.ring = rgb(p.focus).into();
        c.caret = rgb(p.focus).into();
        c.primary = rgb(p.accent).into();
        c.primary_foreground = rgb(p.active_thumb).into();
        c.primary_hover = rgb(mix(p.accent, p.active_thumb, interaction.hover_mix)).into();
        c.primary_active = rgb(p.focus).into();
        c.secondary = rgb(p.control).into();
        c.secondary_foreground = rgb(p.text).into();
        c.secondary_hover = rgb(p.hover).into();
        c.secondary_active = rgb(p.outline).into();
        c.danger = rgb(p.danger_fill).into();
        c.danger_foreground = rgb(p.danger_text).into();
        c.muted = rgb(p.surface).into();
        c.muted_foreground = rgb(p.muted).into();
        c.accent = rgb(p.hover).into();
        c.accent_foreground = rgb(p.text).into();
        // Kit stores component overrides independently of semantic colors.
        c.button_primary = c.primary;
        c.button_primary_foreground = c.primary_foreground;
        c.button_primary_hover = c.primary_hover;
        c.button_primary_active = c.primary_active;
        c.button_secondary = c.secondary;
        c.button_secondary_foreground = c.secondary_foreground;
        c.button_secondary_hover = c.secondary_hover;
        c.button_secondary_active = rgb(mix(p.surface, p.accent, interaction.selected_mix)).into();
        c.button_danger = c.danger;
        c.button_danger_foreground = c.danger_foreground;
        c.button_danger_hover =
            rgb(mix(p.danger_fill, p.danger_text, interaction.hover_mix)).into();
        c.button_danger_active = c.danger;
        c.button_warning = rgb(p.warning).into();
        c.button_warning_foreground = rgb(p.warning_text).into();
        c.button_warning_hover = rgb(mix(p.warning, p.warning_text, interaction.hover_mix)).into();
        c.button_warning_active = c.button_warning;
        c.slider_bar = c.primary;
        c.slider_thumb = rgb(p.thumb).into();
        c.switch = rgb(p.track).into();
        c.switch_thumb = rgb(p.thumb).into();
    }
    pub fn row(self) -> Div {
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(self.metrics().gap))
    }
    pub fn column(self) -> Div {
        div().flex().flex_col().gap(px(self.metrics().stack))
    }
    pub fn panel(self) -> Div {
        let p = self.palette();
        self.column()
            .bg(rgb(p.surface))
            .border_1()
            .border_color(rgb(p.border))
            .rounded(px(self.corners.panel))
            .p(px(self.space.panel))
            .gap(px(self.metrics().panel_gap))
    }
    pub fn separator(self) -> Div {
        div()
            .w_full()
            .flex_none()
            .h(px(self.space.seam))
            .bg(rgb(self.palette().border))
    }
    pub fn label(self, text: impl Into<SharedString>) -> Div {
        div()
            .text_size(px(self.scale.body))
            .text_color(rgb(self.palette().text))
            .child(text.into())
    }
    pub fn button(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        kind: Action,
        enabled: bool,
    ) -> Button {
        let p = self.palette();
        let interaction = Interaction::default();
        let (fill, ink) = match kind {
            Action::Primary => (p.accent, p.active_thumb),
            Action::Secondary => (p.control, p.text),
            Action::Quiet => (p.surface, p.text),
            Action::Danger => (p.danger_fill, p.danger_text),
            Action::Warning => (p.warning, p.warning_text),
        };
        let neutral = matches!(kind, Action::Secondary | Action::Quiet);
        let hover = if neutral {
            p.hover
        } else {
            mix(fill, ink, interaction.hover_mix)
        };
        let ring = if neutral { p.focus } else { ink };
        let label = label.into();
        Button::new(id)
            .rounded(px(self.corners.control))
            .disabled(!enabled)
            .tab_stop(enabled)
            .flex_none()
            .h(px(self.metrics().control))
            .min_w(px(MIN_TARGET))
            .px(px(self.metrics().action_pad))
            .accessibility_label(label.clone())
            .bg(rgb(if enabled { fill } else { p.control }))
            .text_color(rgb(if enabled { ink } else { p.muted }))
            .border(px(interaction.stroke))
            .border_color(if enabled && matches!(kind, Action::Secondary) {
                rgb(p.border).into()
            } else {
                gpui::transparent_black()
            })
            .when(enabled, |b| {
                b.hover(move |s| s.bg(rgb(hover)))
                    .active(move |s| s.border_color(rgb(ring)))
                    .focus_visible(move |s| s.bg(rgb(hover)).border_color(rgb(ring)))
            })
            .child(
                div()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    // Match the line box used by Blood TypeScale.button_inset.
                    .line_height(px(self.scale.body + BUTTON_LEADING))
                    // Linux GPUI centers the same face one logical pixel above Blood.
                    .when(cfg!(target_os = "linux"), |label| {
                        label.relative().top(px(1.))
                    })
                    .text_size(px(self.scale.body))
                    .child(label),
            )
    }
    pub fn toggle(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        pressed: bool,
        enabled: bool,
    ) -> Button {
        let p = self.palette();
        let ink = if enabled { p.accent } else { p.muted };
        self.button(id, label, Action::Secondary, enabled)
            .border_color(gpui::transparent_black())
            .when(!enabled, |b| b.bg(rgb(p.background)))
            .when(pressed, |b| {
                let fill = if enabled {
                    mix(p.surface, p.accent, Interaction::default().selected_mix)
                } else {
                    p.background
                };
                b.bg(rgb(fill))
                    .text_color(rgb(ink))
                    .hover(move |s| s.bg(rgb(fill)))
                    .focus_visible(move |s| s.bg(rgb(fill)).border_color(rgb(p.focus)))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom(px(TOGGLE_BOTTOM - Interaction::default().stroke))
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .w(px(TOGGLE_WIDTH))
                                    .h(px(TOGGLE_HEIGHT))
                                    .rounded(px(self.corners.mark))
                                    .bg(rgb(ink)),
                            ),
                    )
            })
            .selected(pressed)
            .aria_toggled(if pressed {
                gpui::Toggled::True
            } else {
                gpui::Toggled::False
            })
    }
    /// A controlled, full-width Blood switch. Keep the ID stable across updates.
    /// The host stores the requested value and calls cx.notify() after changes.
    pub fn switch_row(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        detail: impl Into<SharedString>,
        checked: bool,
        enabled: bool,
        on_change: impl Fn(&bool, &mut gpui::Window, &mut App) + 'static,
    ) -> gpui::base::Switch {
        let label = label.into();
        let detail = detail.into();
        let p = self.palette();
        let m = self.metrics();
        let stroke = Interaction::default().stroke;
        let height = if detail.is_empty() {
            // Blood 0.0.24 measures a single-line Linux switch at 26 px even
            // with a compact minimum of 24. Keep this local to switch rows.
            m.control.max(26.)
        } else {
            m.detail
        };
        let rail = if !checked {
            p.track
        } else if enabled {
            p.accent
        } else {
            p.muted
        };
        let thumb = if checked { p.active_thumb } else { p.thumb };
        let text = self
            .column()
            .gap(px(self.space.seam))
            .flex_1()
            .min_w_0()
            .child(
                self.label(label.clone())
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_size(px(self.scale.label))
                    .line_height(px(self.scale.label + BUTTON_LEADING))
                    .text_color(rgb(if enabled { p.text } else { p.muted })),
            )
            .when(!detail.is_empty(), |copy| {
                copy.child(
                    self.label(detail.clone())
                        .line_height(px(self.scale.body + BUTTON_LEADING))
                        .text_color(rgb(p.muted)),
                )
            });
        let track = div()
            .w(px(SWITCH_RAIL_WIDTH))
            .h(px(SWITCH_RAIL_HEIGHT))
            .flex_none()
            .flex()
            .items_center()
            .rounded_full()
            .bg(rgb(rail))
            .p(px(SWITCH_INSET))
            .when(checked, |bar| bar.justify_end())
            .child(
                div()
                    .w(px(SWITCH_KNOB_WIDTH))
                    .h(px(SWITCH_KNOB_HEIGHT))
                    .rounded_full()
                    .bg(rgb(thumb)),
            );
        gpui::base::Switch::new(id)
            .accessibility_label(label)
            .when(!detail.is_empty(), |row| row.aria_description(detail))
            .checked(checked)
            .disabled(!enabled)
            .tab_stop(enabled)
            .on_change(move |value, _, window, cx| on_change(&value, window, cx))
            .w_full()
            .min_h(px(height))
            .flex_none()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(self.space.inset))
            .px(px((self.space.row - stroke).max(0.)))
            .py(px((m.row_pad - stroke).max(0.)))
            .bg(rgb(p.surface))
            .rounded(px(self.corners.row))
            .border(px(stroke))
            .border_color(gpui::transparent_black())
            .when(enabled, |row| {
                row.hover(move |style| style.bg(rgb(p.control)))
                    .focus_visible(move |style| style.border_color(rgb(p.focus)).bg(rgb(p.control)))
            })
            .child(text)
            .child(track)
    }
    pub fn switch(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        checked: bool,
        enabled: bool,
    ) -> Switch {
        Switch::new(id)
            .accessibility_label(name)
            .checked(checked)
            .disabled(!enabled)
            .tab_stop(enabled)
            .color(rgb(self.palette().accent))
    }
    pub fn input(
        self,
        state: &Entity<InputState>,
        name: impl Into<SharedString>,
        enabled: bool,
    ) -> Input {
        Input::new(state)
            .aria_label(name)
            .disabled(!enabled)
            .h(px(self.metrics().control))
    }
    pub fn slider(
        self,
        state: &Entity<SliderState>,
        name: impl Into<SharedString>,
        enabled: bool,
    ) -> Slider {
        Slider::new(state)
            .horizontal()
            .accessibility_label(name)
            .disabled(!enabled)
            .tab_stop(enabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scopes_and_density() {
        let regular = Plasma::default();
        let compact = Plasma {
            compact: true,
            ..regular
        };
        assert_eq!(regular.metrics().control, 28.);
        assert_eq!(compact.metrics().control, MIN_TARGET);
        assert!(compact.metrics().gap < regular.metrics().gap);
        assert_eq!(compact.palette(), regular.palette());
    }
    #[test]
    fn accents_have_readable_ink() {
        fn luminance(rgb: u32) -> f64 {
            let channel = |shift: u32| {
                let c = ((rgb >> shift) & 255) as f64 / 255.;
                if c <= 0.04045 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
        }
        for mode in [Mode::Dark, Mode::Light, Mode::Contrast] {
            for accent in [
                Accent::Lilac,
                Accent::Blue,
                Accent::Mint,
                Accent::Amber,
                Accent::Rose,
            ] {
                let p = Plasma {
                    mode,
                    accent,
                    ..Default::default()
                }
                .palette();
                let a = luminance(p.accent) + 0.05;
                let b = luminance(p.active_thumb) + 0.05;
                assert!(a.max(b) / a.min(b) >= 4.5, "{mode:?} {accent:?}");
            }
        }
    }
}
