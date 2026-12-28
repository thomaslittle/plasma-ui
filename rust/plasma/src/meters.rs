//! Bounded completion and width-driven media frames.
use crate::Plasma;
use gpui::{Div, ElementId, Role, SharedString, Stateful, div, prelude::*, px, relative, rgb};

/// None means no total has been reported. Invalid ranges never claim completion.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Progress(Option<(f64, f64)>);
impl Progress {
    pub fn measured(value: f64, total: f64) -> Self {
        if !value.is_finite() || !total.is_finite() || total <= 0. {
            return Self::default();
        }
        Self(Some((value.clamp(0., total), total)))
    }
    pub fn fraction(self) -> Option<f32> {
        self.0.map(|(v, t)| (v / t) as f32)
    }
}
/// Validated width-to-height ratio. The parent supplies the available width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AspectRatio(f32);
impl AspectRatio {
    pub fn new(width: f32, height: f32) -> Option<Self> {
        let ratio = width / height;
        (width > 0. && height > 0. && ratio.is_normal()).then_some(Self(ratio))
    }
    pub fn frame(self, child: impl IntoElement) -> Div {
        div()
            .relative()
            .w_full()
            .flex_none()
            .aspect_ratio(self.0)
            .overflow_hidden()
            .child(div().absolute().inset_0().size_full().child(child))
    }
}
impl Plasma {
    pub fn progress(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        value: Progress,
    ) -> Stateful<Div> {
        let p = self.palette();
        let fill = div().h_full().rounded_full().bg(rgb(p.accent));
        let track = div()
            .id(id)
            .role(Role::ProgressIndicator)
            .aria_label(name)
            .w_full()
            .h(px(self.metrics().gap))
            .rounded_full()
            .bg(rgb(p.control))
            .flex()
            .overflow_hidden();
        match value.0 {
            Some((v, t)) => track
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value(t)
                .aria_numeric_value(v)
                .child(fill.w(relative((v / t) as f32))),
            None => track.justify_center().child(fill.w(relative(0.28))),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progress_clamps_and_preserves_unknown_totals() {
        assert_eq!(Progress::measured(1., 4.).fraction(), Some(0.25));
        assert_eq!(Progress::measured(-1., 4.).fraction(), Some(0.));
        assert_eq!(Progress::measured(9., 4.).fraction(), Some(1.));
        for (v, t) in [(f64::NAN, 3.), (5., 0.), (0., f64::INFINITY), (3., -1.)] {
            assert_eq!(Progress::measured(v, t).fraction(), None);
        }
    }
    #[test]
    fn dimensions_are_positive_and_representable() {
        assert_eq!(AspectRatio::new(4., 3.), Some(AspectRatio(4. / 3.)));
        for (w, h) in [
            (0., 3.),
            (-4., -3.),
            (3., 0.),
            (f32::NAN, 1.),
            (f32::MAX, f32::MIN_POSITIVE),
        ] {
            assert_eq!(AspectRatio::new(w, h), None);
        }
    }
}
