//! How far a wheel zooms, measured on tradingview.com.
//!
//! TradingView reads a wheel event in browser pixels. Over the chart, 100 of them change the bar
//! spacing by a tenth and anything beyond 100 in one event counts as 100; fewer count in
//! proportion. Over the price axis a wheel is a drag of the price scale by 0.15 of the pixels.

use eframe::egui::{
    Event, InputState, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, Vec2,
};

const PAGE_PIXELS: f32 = 120.0;
/// The pixels of one full step, and the share of the bar spacing it changes.
const STEP_PIXELS: f64 = 100.0;
const STEP_SPACING: f64 = 0.1;
/// The points a price scale is dragged for each wheel pixel.
const PRICE_DRAG_PER_PIXEL: f64 = 0.15;
/// The share of the scale's height a price drag adds to the distance it is measured from.
const PRICE_DRAG_PADDING: f64 = 0.2;
/// Points of two-finger travel before a `TouchPhase::Start` trackpad swipe locks its axis.
const AXIS_LOCK_DISTANCE: f32 = 3.0;
/// Dominance ratio (`|major| > |minor| * AXIS_LOCK_RATIO`) required to lock to one axis.
const AXIS_LOCK_RATIO: f32 = 1.15;
/// Distance at which a nearly diagonal gesture takes its dominant axis anyway.
const AXIS_LOCK_FALLBACK_DISTANCE: f32 = 6.0;
/// Seconds without a wheel event after which an unfinished trackpad session expires.
const SESSION_TIMEOUT_SECS: f64 = 0.35;

/// One wheel event that zooms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Step {
    /// Browser pixels, positive for wheeling up (zooming in).
    pub pixels: f64,
    /// Ctrl/⌘ was held: the zoom keeps the bar under the pointer.
    pub about_pointer: bool,
}

/// One resolved wheel or trackpad event: either a horizontal pan in points or a zoom step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Action {
    Scroll(f32),
    Zoom(Step),
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum LockedAxis {
    #[default]
    Undecided,
    Horizontal,
    Vertical,
}

impl LockedAxis {
    fn dominant(delta: Vec2) -> Self {
        if delta.x.abs() > delta.y.abs() {
            Self::Horizontal
        } else {
            Self::Vertical
        }
    }

    fn action(self, delta: Vec2) -> Option<Action> {
        match self {
            Self::Horizontal if delta.x != 0.0 => Some(Action::Scroll(delta.x)),
            Self::Vertical if delta.y != 0.0 => Some(Action::Zoom(Step {
                pixels: f64::from(delta.y),
                about_pointer: false,
            })),
            _ => None,
        }
    }
}

/// Tracks an active two-finger trackpad gesture (`TouchPhase::Start` through `End`/`Cancel`) so a
/// horizontal pan does not flicker into vertical zoom mid-swipe when fingers drift slightly
/// diagonally, and vice versa. Discrete mouse wheels and synthetic `TouchPhase::Move` events
/// without `TouchPhase::Start` remain stateless.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::ui::chart::card) struct TrackpadSession {
    active: bool,
    axis: LockedAxis,
    pending: Vec2,
    travel: f32,
    last_time: f64,
}

impl TrackpadSession {
    fn expire_if_stale(&mut self, now: f64) {
        if self.active && now.is_finite() && now > self.last_time + SESSION_TIMEOUT_SECS {
            *self = Self::default();
        }
    }

    fn observe_start(&mut self, now: f64) {
        *self = Self {
            active: true,
            last_time: if now.is_finite() { now } else { 0.0 },
            ..Self::default()
        };
    }

    fn route(&mut self, delta: Vec2, phase: TouchPhase) -> Option<Action> {
        if self.axis != LockedAxis::Undecided {
            return self.axis.action(delta);
        }
        self.pending += delta;
        self.travel += delta.length();
        if self.pending == Vec2::ZERO {
            return None;
        }
        let major = self.pending.x.abs().max(self.pending.y.abs());
        let minor = self.pending.x.abs().min(self.pending.y.abs());
        let clear_intent = self.pending.length_sq() >= AXIS_LOCK_DISTANCE.powi(2)
            && major > minor * AXIS_LOCK_RATIO;
        if !clear_intent && self.travel < AXIS_LOCK_FALLBACK_DISTANCE && phase != TouchPhase::End {
            return None;
        }

        // Replay the buffered travel on the chosen axis. The first tiny cross-axis event
        // can otherwise cause a zoom before the horizontal swipe has locked (or vice versa).
        let pending = std::mem::take(&mut self.pending);
        self.axis = LockedAxis::dominant(pending);
        self.axis.action(pending)
    }
}

/// Resolves the frame's `MouseWheel` events directly into horizontal pans and zoom steps without
/// waiting on egui's lagging `smooth_scroll_delta`. `Shift` translates vertical wheel movement into
/// horizontal panning; an active `TouchPhase::Start..End` trackpad gesture holds its locked axis.
pub(super) fn actions(
    session: &mut TrackpadSession,
    now: f64,
    events: &[Event],
    zoom_modifier: Modifiers,
    line_pixels: impl Fn() -> f32,
) -> Vec<Action> {
    session.expire_if_stale(now);
    let mut out = Vec::new();
    for event in events {
        let Event::MouseWheel {
            unit,
            delta,
            phase,
            modifiers,
            source,
        } = event
        else {
            continue;
        };
        let scale = match unit {
            MouseWheelUnit::Point => 1.0,
            MouseWheelUnit::Line => line_pixels(),
            MouseWheelUnit::Page => PAGE_PIXELS,
        };
        let delta = *delta * scale;
        if !delta.x.is_finite() || !delta.y.is_finite() {
            continue;
        }
        let trackpad = *unit == MouseWheelUnit::Point && *source != MouseWheelSource::Wheel;
        if trackpad {
            if *phase == TouchPhase::Start {
                session.observe_start(now);
            }
            if *phase == TouchPhase::Cancel {
                *session = TrackpadSession::default();
                continue;
            }
            if now.is_finite() {
                session.last_time = now;
            }
        }

        let about_pointer = modifiers.matches_any(zoom_modifier);
        if trackpad && (modifiers.alt || about_pointer || modifiers.shift) {
            // A modifier is explicit intent. Never replay earlier undecided travel after it.
            session.pending = Vec2::ZERO;
            session.travel = 0.0;
        }
        if modifiers.alt {
            let pixels = f64::from(delta.x + delta.y);
            if pixels != 0.0 {
                out.push(Action::Zoom(Step {
                    pixels,
                    about_pointer,
                }));
            }
        } else if about_pointer {
            let pixels = f64::from(delta.y);
            if pixels != 0.0 {
                out.push(Action::Zoom(Step {
                    pixels,
                    about_pointer: true,
                }));
            }
        } else if modifiers.shift {
            let pan = if delta.x.abs() >= delta.y.abs() {
                delta.x
            } else {
                delta.y
            };
            if pan != 0.0 {
                out.push(Action::Scroll(pan));
            }
        } else {
            let action = if trackpad && session.active {
                session.route(delta, *phase)
            } else {
                LockedAxis::dominant(delta).action(delta)
            };
            out.extend(action);
        }

        if trackpad && *phase == TouchPhase::End {
            *session = TrackpadSession::default();
        }
    }
    out
}

/// The frame's zooming wheel events (stateless helper for tests).
#[cfg(test)]
pub(super) fn steps(
    events: &[Event],
    zoom_modifier: Modifiers,
    line_pixels: impl Fn() -> f32,
) -> Vec<Step> {
    let mut session = TrackpadSession::default();
    actions(&mut session, 0.0, events, zoom_modifier, line_pixels)
        .into_iter()
        .filter_map(|action| match action {
            Action::Zoom(step) => Some(step),
            Action::Scroll(_) => None,
        })
        .collect()
}

/// The frame's pinch as a zoom factor, 1 for none. Not `InputState::zoom_delta`, which also holds
/// Ctrl/⌘ with the wheel: that is a wheel step here.
pub(super) fn pinch(input: &InputState) -> f32 {
    if let Some(touch) = input.multi_touch() {
        return touch.zoom_delta;
    }
    input
        .events
        .iter()
        .filter_map(|event| match event {
            Event::Zoom(factor) => Some(*factor),
            _ => None,
        })
        .product()
}

/// How many times the bars shown a step of `pixels` leaves: bar spacing grows by up to a tenth,
/// and the bars across the plot are its inverse.
pub(super) fn time_factor(pixels: f64) -> f64 {
    1.0 / (1.0 + STEP_SPACING * (pixels / STEP_PIXELS).clamp(-1.0, 1.0))
}

/// How many times the price range a step of `pixels` leaves, for a pointer `above_bottom` points
/// over the bottom of a scale `height` points tall. The nearer the bottom, the faster.
pub(super) fn price_factor(pixels: f64, above_bottom: f32, height: f32) -> f64 {
    let from =
        f64::from(above_bottom.max(0.0)) + PRICE_DRAG_PADDING * f64::from((height - 1.0).max(0.0));
    let to = from + PRICE_DRAG_PER_PIXEL * pixels;
    if to <= 0.0 {
        return 2.0;
    }
    (from / to).clamp(0.5, 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wheel(unit: MouseWheelUnit, delta: Vec2, modifiers: Modifiers) -> Event {
        Event::MouseWheel {
            unit,
            delta,
            phase: TouchPhase::Move,
            modifiers,
            source: eframe::egui::MouseWheelSource::Unknown,
        }
    }

    fn trackpad(delta: Vec2, phase: TouchPhase) -> Event {
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta,
            phase,
            modifiers: Modifiers::NONE,
            source: MouseWheelSource::Trackpad,
        }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-5
    }

    /// Bar spacing after one event, from 10, as read on tradingview.com.
    #[test]
    fn the_bar_spacing_follows_tradingview() {
        for (pixels, spacing) in [
            (1.0, 10.01),
            (4.000244, 10.040_002),
            (50.0, 10.5),
            (100.0, 11.0),
            (500.0, 11.0),
            (-4.000244, 9.959_998),
            (-120.0, 9.0),
        ] {
            let after = 10.0 / time_factor(pixels);
            assert!(close(after, spacing), "{pixels}: {after}");
        }
    }

    /// The price span after one event, over a 347 point scale whose bottom is at y 389.
    #[test]
    fn the_price_range_follows_tradingview() {
        for (y, pixels, ratio) in [
            (80.0, 100.0, 0.961_851_5),
            (150.0, 100.0, 0.953_589_1),
            (150.0, 300.0, 0.872_593_4),
            (150.0, -100.0, 1.051_159_6),
            (250.0, 50.0, 0.965_229_5),
        ] {
            let factor = price_factor(pixels, 389.0 - y, 347.0);
            assert!((factor - ratio).abs() < 1e-4, "{y} {pixels}: {factor}");
        }
    }

    #[test]
    fn a_line_is_the_size_it_is_given() {
        let events = [wheel(
            MouseWheelUnit::Line,
            Vec2::new(0.0, 0.1),
            Modifiers::NONE,
        )];
        let found = steps(&events, Modifiers::COMMAND, || 40.0);
        assert_eq!(found.len(), 1);
        assert!(close(found[0].pixels, 4.0));
        assert!(!found[0].about_pointer);
        assert!(steps(&events, Modifiers::COMMAND, || 0.0).is_empty());
    }

    #[test]
    fn sideways_and_shifted_events_do_not_zoom() {
        let events = [
            wheel(MouseWheelUnit::Point, Vec2::new(9.0, 3.0), Modifiers::NONE),
            wheel(MouseWheelUnit::Point, Vec2::new(0.0, 9.0), Modifiers::SHIFT),
        ];
        assert!(steps(&events, Modifiers::COMMAND, || 40.0).is_empty());
    }

    #[test]
    fn the_zoom_modifier_zooms_about_the_pointer() {
        let events = [wheel(
            MouseWheelUnit::Point,
            Vec2::new(0.0, 9.0),
            Modifiers::COMMAND,
        )];
        assert!(steps(&events, Modifiers::COMMAND, || 40.0)[0].about_pointer);
    }

    #[test]
    fn shift_and_locked_trackpad_sessions_route_cleanly_between_scroll_and_zoom() {
        let mut session = TrackpadSession::default();
        let shifted = [wheel(
            MouseWheelUnit::Line,
            Vec2::new(0.0, 1.5),
            Modifiers::SHIFT,
        )];
        assert_eq!(
            actions(&mut session, 1.0, &shifted, Modifiers::COMMAND, || 40.0),
            vec![Action::Scroll(60.0)]
        );

        let trackpad = [
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: Vec2::new(18.0, 2.0),
                phase: TouchPhase::Start,
                modifiers: Modifiers::NONE,
                source: eframe::egui::MouseWheelSource::Unknown,
            },
            // Diagonal finger jitter mid-swipe (`|dy| > |dx|`) stays locked to horizontal pan.
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: Vec2::new(1.5, -6.0),
                phase: TouchPhase::Move,
                modifiers: Modifiers::NONE,
                source: eframe::egui::MouseWheelSource::Unknown,
            },
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: Vec2::ZERO,
                phase: TouchPhase::End,
                modifiers: Modifiers::NONE,
                source: eframe::egui::MouseWheelSource::Unknown,
            },
        ];
        assert_eq!(
            actions(&mut session, 2.0, &trackpad, Modifiers::COMMAND, || 40.0),
            vec![Action::Scroll(18.0), Action::Scroll(1.5)]
        );
    }

    #[test]
    fn initial_cross_axis_trackpad_motion_waits_for_the_gesture_direction() {
        let mut session = TrackpadSession::default();
        let mut process =
            |now, event| actions(&mut session, now, &[event], Modifiers::COMMAND, || 40.0);

        assert!(process(0.0, trackpad(Vec2::new(0.25, -1.5), TouchPhase::Start)).is_empty());
        assert_eq!(
            process(0.01, trackpad(Vec2::new(7.0, 0.0), TouchPhase::Move)),
            vec![Action::Scroll(7.25)]
        );
        assert_eq!(
            process(0.02, trackpad(Vec2::new(1.0, 4.0), TouchPhase::Move)),
            vec![Action::Scroll(1.0)]
        );

        assert!(process(1.0, trackpad(Vec2::new(1.5, 0.25), TouchPhase::Start)).is_empty());
        assert_eq!(
            process(1.01, trackpad(Vec2::new(0.0, 7.0), TouchPhase::Move)),
            vec![Action::Zoom(Step {
                pixels: 7.25,
                about_pointer: false
            })]
        );
    }

    #[test]
    fn a_short_trackpad_gesture_is_applied_on_end_and_discarded_on_cancel() {
        let input = [
            trackpad(Vec2::new(0.3, -1.5), TouchPhase::Start),
            trackpad(Vec2::new(0.2, 0.0), TouchPhase::End),
        ];
        let mut session = TrackpadSession::default();
        assert_eq!(
            actions(&mut session, 1.0, &input, Modifiers::COMMAND, || 40.0),
            vec![Action::Zoom(Step {
                pixels: -1.5,
                about_pointer: false
            })]
        );
        assert_eq!(session, TrackpadSession::default());

        let canceled = [input[0].clone(), trackpad(Vec2::ZERO, TouchPhase::Cancel)];
        assert!(actions(&mut session, 2.0, &canceled, Modifiers::COMMAND, || 40.0).is_empty());
        assert_eq!(session, TrackpadSession::default());
    }

    #[test]
    fn a_diagonal_gesture_settles_while_a_physical_wheel_remains_immediate() {
        let physical = Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: Vec2::new(0.0, -1.0),
            phase: TouchPhase::Start,
            modifiers: Modifiers::NONE,
            source: MouseWheelSource::Wheel,
        };
        let input = [
            trackpad(Vec2::new(2.0, 2.0), TouchPhase::Start),
            physical,
            trackpad(Vec2::new(1.5, 1.5), TouchPhase::Move),
            trackpad(Vec2::new(1.5, 1.5), TouchPhase::Move),
            trackpad(Vec2::new(3.0, 1.0), TouchPhase::Move),
        ];
        let mut session = TrackpadSession::default();
        assert_eq!(
            actions(&mut session, 1.0, &input, Modifiers::COMMAND, || 40.0),
            vec![
                Action::Zoom(Step {
                    pixels: -1.0,
                    about_pointer: false
                }),
                Action::Zoom(Step {
                    pixels: 5.0,
                    about_pointer: false
                }),
                Action::Zoom(Step {
                    pixels: 1.0,
                    about_pointer: false
                }),
            ]
        );
    }
}
