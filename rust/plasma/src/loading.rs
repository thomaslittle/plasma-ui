//! Indeterminate work. The caller owns completion and supplies a stable region id.
use crate::Plasma;
use gpui::{
    Animation, AnimationExt, Div, ElementId, Role, SharedString, Stateful, Transformation, div,
    percentage, prelude::*, px, relative, rgb, svg,
};
use std::time::Duration;

/// System follows GPUI's reduce-motion preference. Reduced also suppresses
/// animation locally, without changing preferences for other windows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Motion {
    #[default]
    System,
    Reduced,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Spinner {
    pub motion: Motion,
}

/// Decorative placeholders. Use one loading_status for the whole group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Skeleton {
    Circle,
    Block,
    /// Fraction of the available width, clamped to the unit interval.
    Line(f32),
}

fn line_width(fraction: f32) -> f32 {
    if fraction.is_finite() {
        fraction.clamp(0., 1.)
    } else {
        1.
    }
}

fn pulse(phase: f32) -> f32 {
    0.8 + 0.2 * (phase * std::f32::consts::TAU).cos()
}

fn status_label(message: SharedString, busy: bool) -> SharedString {
    if !message.trim().is_empty() {
        message
    } else if busy {
        "Loading".into()
    } else {
        "Ready".into()
    }
}

impl Plasma {
    /// Keep the same id and update the message when work finishes. Only the
    /// status is exposed to assistive technology, so use decorative content.
    pub fn loading_status(
        self,
        id: impl Into<ElementId>,
        message: impl Into<SharedString>,
        busy: bool,
        decoration: impl IntoElement,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .role(Role::Status)
            .aria_label(status_label(message.into(), busy))
            .a11y_synthetic_children(move |builder| {
                if busy {
                    builder.parent_node().set_busy();
                } else {
                    builder.parent_node().clear_busy();
                }
            })
            .child(
                div()
                    .id("loading-decoration")
                    .role(Role::Group)
                    .a11y_synthetic_children(|builder| builder.parent_node().set_hidden())
                    .child(decoration),
            )
    }

    /// A named, indeterminate busy indicator with a visible caption.
    pub fn spinner(
        self,
        id: impl Into<ElementId>,
        message: impl Into<SharedString>,
        spinner: Spinner,
    ) -> Stateful<Div> {
        let message = status_label(message.into(), true);
        let side = self.metrics().control - self.metrics().gap;
        let arc = svg()
            .data(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" width="20" height="20"><path d="M10 2a8 8 0 1 1-8 8" fill="none" stroke="black" stroke-width="2.5" stroke-linecap="round"/></svg>"#)
            .size(px(side)).flex_none().text_color(rgb(self.palette().accent));
        let row = match spinner.motion {
            Motion::Reduced => self.row().child(arc),
            Motion::System => self.row().child(arc.with_animation(
                "spin",
                Animation::new(Duration::from_millis(900)).repeat(),
                |arc, phase| arc.with_transformation(Transformation::rotate(percentage(phase))),
            )),
        };
        self.loading_status(id, message.clone(), true, row.child(self.label(message)))
    }

    /// Animate placeholders together using one clock, even for many shapes.
    pub fn skeleton_group(
        self,
        id: impl Into<ElementId>,
        message: impl Into<SharedString>,
        motion: Motion,
        shapes: Div,
    ) -> Stateful<Div> {
        match motion {
            Motion::Reduced => self.loading_status(id, message, true, shapes),
            Motion::System => self.loading_status(
                id,
                message,
                true,
                shapes.with_animation(
                    "pulse",
                    Animation::new(Duration::from_millis(1600)).repeat(),
                    |shapes, phase| shapes.opacity(pulse(phase)),
                ),
            ),
        }
    }

    /// An unlabelled, non-interactive shape. Override dimensions with Styled.
    pub fn skeleton(self, shape: Skeleton) -> Div {
        let m = self.metrics();
        let base = div().flex_none().bg(rgb(self.palette().outline));
        match shape {
            Skeleton::Circle => base.size(px(m.detail)).rounded_full(),
            Skeleton::Block => base
                .w_full()
                .h(px(m.detail))
                .rounded(px(self.corners.panel)),
            Skeleton::Line(width) => base
                .w(relative(line_width(width)))
                .h(px(self.scale.body))
                .rounded(px(self.corners.row)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unnamed_status_tracks_completion_and_keeps_custom_names() {
        assert_eq!(&*status_label("  ".into(), true), "Loading");
        assert_eq!(&*status_label("".into(), false), "Ready");
        assert_eq!(&*status_label("Syncing".into(), true), "Syncing");
    }

    #[test]
    fn line_width_never_overflows_its_parent() {
        for (input, expected) in [
            (-1., 0.),
            (0.65, 0.65),
            (2., 1.),
            (f32::NAN, 1.),
            (f32::INFINITY, 1.),
        ] {
            assert_eq!(line_width(input), expected);
        }
    }

    #[test]
    fn pulse_remains_visible_and_loops_at_full_strength() {
        assert_eq!(pulse(0.), 1.);
        assert_eq!(pulse(1.), pulse(0.));
        assert!((pulse(0.5) - 0.6).abs() < 0.001);
        for tick in 0..=100 {
            assert!((0.6..=1.).contains(&pulse(tick as f32 / 100.)));
        }
    }
}
