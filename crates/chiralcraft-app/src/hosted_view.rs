//! View state only. This module has no eframe or browser dependencies so that
//! the hosted geometry can also be exercised with rustc --test.
#[derive(Default)]
pub(crate) struct Zoom {
    fit: bool,
    last: Option<f32>,
}

impl Zoom {
    pub(crate) fn show_document() -> Self {
        Self { fit: true, last: None }
    }

    pub(crate) fn manual(&mut self, zoom: f32) {
        self.fit = false;
        self.last = Some(zoom);
    }

    pub(crate) fn layout(
        &mut self,
        zoom: f32,
        switched: bool,
        panned: bool,
        view: [f32; 2],
        page: [f32; 2],
    ) -> f32 {
        // The toolbar and shortcuts edit the shared scale before layout.
        // On a tab switch that value belongs to the previous document.
        let current = if switched { self.last.unwrap_or(zoom) } else { zoom };
        if panned || self.last.is_some_and(|previous| previous != current) {
            self.manual(current);
        }
        let scale = if self.fit && view.iter().all(|&v| v >= 64.0)
            && page.iter().all(|&p| p.is_finite() && p > 0.0)
        {
            ((view[0] - 4.0) / page[0]).min((view[1] - 4.0) / page[1]).clamp(0.4, 4.0)
        } else {
            current
        };
        self.last = Some(scale);
        scale
    }
}

/// Only constrain the displayed frame. A minimized host can report a tiny
/// client area for one frame, which must not permanently shrink the document.
pub(crate) fn frame_axis(position: f32, size: f32, available: f32) -> (f32, f32) {
    let shown = size.min(available.max(0.0));
    (position.clamp(0.0, (available - shown).max(0.0)), shown)
}

#[cfg(test)]
mod tests {
    use super::*;
    const PAGE: [f32; 2] = [540.0, 719.75];
    const LARGE: [f32; 2] = [739.0, 579.0];
    const TILED: [f32; 2] = [295.0, 579.0];

    #[test]
    fn imported_drawing_visible_after_minimize_tile_and_restore() {
        let mut zoom = Zoom::show_document();
        let initial = zoom.layout(2.0, true, false, LARGE, PAGE);
        assert_eq!(zoom.layout(initial, false, false, [28.0, 40.0], PAGE), initial);
        let tiled = zoom.layout(initial, false, false, TILED, PAGE);
        assert!(tiled < initial);
        assert!(333.0 * tiled < TILED[0] && 300.0 * tiled < TILED[1]);
        assert!(PAGE[0] * tiled < TILED[0] && PAGE[1] * tiled < TILED[1]);
        assert_eq!(zoom.layout(tiled, false, false, LARGE, PAGE), initial);
    }

    #[test]
    fn manual_controls_override_fit_until_show_document() {
        let mut zoom = Zoom::show_document();
        let initial = zoom.layout(2.0, true, false, LARGE, PAGE);
        assert_eq!(zoom.layout(1.5, false, false, LARGE, PAGE), 1.5);
        assert_eq!(zoom.layout(1.5, false, false, TILED, PAGE), 1.5);
        assert_eq!(zoom.layout(initial, true, false, LARGE, PAGE), 1.5);
        zoom = Zoom::show_document();
        assert_eq!(zoom.layout(1.5, false, false, LARGE, PAGE), initial);
        assert_eq!(zoom.layout(initial, false, true, TILED, PAGE), initial);
        zoom.manual(2.5);
        assert_eq!(zoom.layout(initial, true, false, LARGE, PAGE), 2.5);
    }

    #[test]
    fn blank_documents_and_normal_window_bounds_survive_transient_sizes() {
        assert_eq!(Zoom::default().layout(2.0, true, false, TILED, PAGE), 2.0);
        assert_eq!(frame_axis(48.0, 760.0, 0.0), (0.0, 0.0));
        assert_eq!(frame_axis(48.0, 760.0, 316.0), (0.0, 316.0));
        assert_eq!(frame_axis(48.0, 760.0, 780.0), (20.0, 760.0));
        assert_eq!(frame_axis(48.0, 760.0, 1000.0), (48.0, 760.0));
    }
}
