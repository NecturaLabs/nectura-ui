//! Motion: durations, curves and springs, the Motion preference and the operating system's own
//! setting. See `docs/design.md`, "Motion".
//!
//! Motion in Canopy is feedback, never decoration. Anything driven by the keyboard or repeated
//! often (row hover, selection, focus, tab switches, palette filtering, scrolling to the selection)
//! changes instantly. Pointer feedback, popovers, dialogs and toasts ease, and so do list rows the
//! repository moves under the user (staging, fetching, switching branches), so the change reads.
//! Reduced motion skips transitions and makes springs settle immediately. A busy spinner can
//! still pulse in place, and a button can still show an operation's outcome before its normal
//! icon returns. [`query_system`] reads the operating system's preference on a background thread
//! through [`crate::host::Host::prefers_reduced_motion`].

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use serde::{Deserialize, Serialize};

use super::theme::MotionCharacter;

/// Hover-in, press release, focus ring in, icon opacity, colour crossfades.
pub const FAST: f32 = 0.08;
/// A press eases in over this long (the tint, not the scale spring), so a click reads as a
/// press rather than a flash.
pub const PRESS_IN: f32 = 0.05;
/// A press stays visible at least this long after its pointer button went up, so a quick click
/// (or one that starts an operation and turns its tool inert) still shows.
pub const PRESS_MIN: f32 = 0.1;
/// Hover-out.
pub const FAST_OUT: f32 = 0.12;
/// Chevron rotation, label crossfades, tooltip in, field halo.
pub const BASE: f32 = 0.15;
/// Dialog and popover entrance transform.
pub const SLOW: f32 = 0.22;
/// Toast slide-in.
pub const TOAST_IN: f32 = 0.28;
/// Seconds for a popover's exit fade and reverse transform.
pub const EXIT_POPUP: f32 = 0.10;
/// Seconds for a dialog's exit fade and reverse transform.
pub const EXIT_DIALOG: f32 = 0.12;
/// Seconds for a toast's exit fade and reverse transform.
pub const EXIT_TOAST: f32 = 0.16;
/// Seconds the pointer waits before the first tooltip opens.
pub const TOOLTIP_DELAY: f32 = 0.45;
/// Seconds after a tooltip closes during which the next opens without waiting.
pub const TOOLTIP_SKIP: f32 = 0.30;
/// Seconds before passive loading feedback appears. An operation's own button spinner starts
/// immediately instead.
pub const LOADING_DELAY: f32 = 0.15;
/// Minimum seconds for which passive loading feedback stays visible once shown.
pub const LOADING_MIN: f32 = 0.40;
/// The second of two toasts arriving together enters this much later.
pub const TOAST_STAGGER: f32 = 0.09;
/// Toasts beside one that arrives or leaves slide to their new place over this long.
pub const TOAST_SHIFT: f32 = 0.2;
/// Tooltip exit fade.
pub const TOOLTIP_OUT: f32 = 0.06;
/// A submenu opens after the pointer rests on its item this long.
pub const SUBMENU_DELAY: f32 = 0.10;
/// A closed document tab collapses to nothing over this long.
pub const TAB_CLOSE: f32 = 0.25;
/// A determinate progress fill easing towards a larger value.
pub const PROGRESS_FILL: f32 = 0.18;
/// Seconds for an existing row to slide to its new position.
pub const ROW_MOVE: f32 = 0.2;
/// Seconds for an inserted row to fade in at its destination.
pub const ROW_IN: f32 = 0.18;
/// Seconds for a removed row to fade out at its previous position.
pub const ROW_OUT: f32 = 0.14;
/// Seconds the operation outcome remains visible before the normal icon returns. Not scaled
/// by reduced motion.
pub const OUTCOME_HOLD: f32 = 1.6;
/// Seconds for a button to shake after its operation fails.
pub const SHAKE: f32 = 0.32;
/// Failure shake amplitude in logical points before the decay is applied.
pub const SHAKE_REACH: f32 = 2.5;
/// Number of full oscillations over the failure shake.
pub const SHAKE_SWINGS: f32 = 3.0;
/// Seconds for one sweep across an indeterminate progress track.
pub const INDETERMINATE_PERIOD: f32 = 1.35;
/// Seconds for one sweep of the busy line underneath an input.
pub const LINE_PERIOD: f32 = 1.5;
/// Seconds before the busy input line starts sweeping.
pub const LINE_DELAY: f32 = 1.0;
/// Seconds for a spinner to complete one turn with full motion.
pub const SPIN_PERIOD: f32 = 0.8;
/// Seconds for one loading skeleton pulse.
pub const SKELETON_PERIOD: f32 = 1.2;
/// Seconds for one opacity pulse of a non-rotating reduced-motion spinner.
pub const PULSE_PERIOD: f32 = 1.0;

/// A CSS-style cubic Bézier timing curve from (0, 0) to (1, 1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bezier {
    /// Time coordinate of the first control point, in `0..=1`.
    pub x1: f32,
    /// Progress coordinate of the first control point; may overshoot the unit range.
    pub y1: f32,
    /// Time coordinate of the second control point, in `0..=1`.
    pub x2: f32,
    /// Progress coordinate of the second control point; may overshoot the unit range.
    pub y2: f32,
}

impl Bezier {
    /// Returns progress at normalized time `t`. Time is clamped to the unit interval; output
    /// can leave that interval when the curve overshoots.
    pub fn at(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.0 || t >= 1.0 {
            return t;
        }
        let curve = |a: f32, b: f32, s: f32| {
            let u = 1.0 - s;
            3.0 * u * u * s * a + 3.0 * u * s * s * b + s * s * s
        };
        let slope = |a: f32, b: f32, s: f32| {
            let u = 1.0 - s;
            3.0 * u * u * a + 6.0 * u * s * (b - a) + 3.0 * s * s * (1.0 - b)
        };
        let mut s = t;
        for _ in 0..8 {
            let dx = slope(self.x1, self.x2, s);
            if dx.abs() < 1e-6 {
                break;
            }
            s = (s - (curve(self.x1, self.x2, s) - t) / dx).clamp(0.0, 1.0);
        }
        curve(self.y1, self.y2, s)
    }
}

/// Default for entrances and colour.
pub const EASE_OUT: Bezier = Bezier {
    x1: 0.2,
    y1: 0.8,
    x2: 0.2,
    y2: 1.0,
};
/// Indeterminate progress.
pub const EASE_IN_OUT: Bezier = Bezier {
    x1: 0.45,
    y1: 0.05,
    x2: 0.55,
    y2: 0.95,
};
/// About 10% overshoot (concept 1's `--spring`): the checkbox tick and radio dot, and the
/// entrance transform of menus, popovers, dialogs, tooltips and toasts.
pub const SPRING_CURVE: Bezier = Bezier {
    x1: 0.34,
    y1: 1.56,
    x2: 0.64,
    y2: 1.0,
};

/// A damped spring: natural frequency `omega` (rad/s) and damping ratio `zeta`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spring {
    /// Natural angular frequency, in radians per second.
    pub omega: f32,
    /// Damping ratio: below one is underdamped, one is critically damped.
    pub zeta: f32,
}

/// The edge of a tab or segment indicator moving towards the target.
pub const INDICATOR_LEAD: Spring = Spring {
    omega: 22.0,
    zeta: 0.82,
};
/// The other edge (stretch, then settle).
pub const INDICATOR_TRAIL: Spring = Spring {
    omega: 16.0,
    zeta: 0.82,
};
/// The switch thumb: a slight overshoot.
pub const SWITCH: Spring = Spring {
    omega: 22.0,
    zeta: 0.62,
};
/// Press scale.
pub const PRESS: Spring = Spring {
    omega: 40.0,
    zeta: 1.0,
};

/// The user's choice in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MotionPref {
    /// Follow the operating system's reduce-motion setting.
    #[default]
    System,
    /// Skip transitions and spinner rotation without hiding operation feedback.
    Reduced,
    /// Transitions, whatever the system says.
    Full,
}

impl MotionPref {
    /// Choices in menu order, with the default first.
    pub const ALL: [Self; 3] = [Self::System, Self::Reduced, Self::Full];

    /// The name shown in a preference picker.
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Match system",
            Self::Reduced => "Reduced",
            Self::Full => "Full",
        }
    }

    /// Parses `system`, `reduced`, or `full` without regard to ASCII case.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "system" => Some(Self::System),
            "reduced" => Some(Self::Reduced),
            "full" => Some(Self::Full),
            _ => None,
        }
    }

    /// Whether motion is reduced, given what the system asked for (`None` when unknown).
    pub fn reduces(self, system: Option<bool>) -> bool {
        match self {
            Self::System => system.unwrap_or(false),
            Self::Reduced => true,
            Self::Full => false,
        }
    }
}

#[cfg(not(any(test, feature = "testkit")))]
static REDUCED: AtomicBool = AtomicBool::new(false);

// Tests run in parallel threads, each with its own setting (the application's tests too: they
// build the library with the `testkit` feature).
#[cfg(any(test, feature = "testkit"))]
thread_local! {
    static REDUCED_LOCAL: AtomicBool = const { AtomicBool::new(false) };
}

#[cfg(not(any(test, feature = "testkit")))]
fn reduced_flag<R>(f: impl FnOnce(&AtomicBool) -> R) -> R {
    f(&REDUCED)
}

#[cfg(any(test, feature = "testkit"))]
fn reduced_flag<R>(f: impl FnOnce(&AtomicBool) -> R) -> R {
    REDUCED_LOCAL.with(f)
}

/// What the operating system said: 0 not known yet, 1 full motion, 2 reduced.
static SYSTEM: AtomicU8 = AtomicU8::new(0);
static QUERYING: AtomicBool = AtomicBool::new(false);

/// Whether motion is currently reduced.
pub fn reduced() -> bool {
    reduced_flag(|r| r.load(Ordering::Relaxed))
}

/// Records whether motion is reduced; the theme reads it when it installs the style.
pub fn set_reduced(on: bool) {
    reduced_flag(|r| r.store(on, Ordering::Relaxed));
}

/// The operating system's answer, once it has arrived (`None` while unknown or unanswered).
pub fn system() -> Option<bool> {
    match SYSTEM.load(Ordering::Relaxed) {
        1 => Some(false),
        2 => Some(true),
        _ => None,
    }
}

/// Asks the operating system for its reduce-motion setting on a background thread (the query can
/// take seconds) and repaints when it answers, so the app re-applies the theme. One query at a
/// time; [`MotionPref::System`] uses full motion while the answer is unknown.
pub fn query_system(ctx: &egui::Context) {
    if QUERYING.swap(true, Ordering::Relaxed) {
        return;
    }
    let ctx = ctx.clone();
    let spawned = std::thread::Builder::new()
        .name("motion-query".into())
        .spawn(move || {
            let answer =
                crate::host::get().and_then(<dyn crate::host::Host>::prefers_reduced_motion);
            SYSTEM.store(
                match answer {
                    Some(true) => 2,
                    Some(false) => 1,
                    None => 0,
                },
                Ordering::Relaxed,
            );
            QUERYING.store(false, Ordering::Relaxed);
            ctx.request_repaint();
        });
    if let Err(e) = spawned {
        QUERYING.store(false, Ordering::Relaxed);
        tracing::warn!("could not ask the system about reduced motion: {e}");
    }
}

/// The most seconds one frame moves a [`step`] on.
pub const MAX_STEP: f32 = 1.0 / 30.0;

/// How far this frame moves a change that must be seen: the frame's own time, or [`MAX_STEP`]
/// after a slow frame, which would otherwise skip the change. Nothing in the second pass of a
/// frame laid out twice.
pub fn step(ctx: &egui::Context) -> f32 {
    if ctx.current_pass_index() > 0 {
        0.0
    } else {
        ctx.input(|i| i.unstable_dt).min(MAX_STEP)
    }
}

/// `seconds` at the active theme's pace (`Design::motion`: crisp themes quicker, soft ones
/// slower), or zero when motion is reduced.
pub fn time(seconds: f32) -> f32 {
    if reduced() {
        0.0
    } else {
        seconds * character().duration_scale()
    }
}

/// egui's own scroll glide (a wheel step, `scroll_to_*`): egui's default, or none when motion is
/// reduced, so the view jumps to where it scrolls.
pub fn scroll_animation() -> egui::style::ScrollAnimation {
    if reduced() {
        egui::style::ScrollAnimation::none()
    } else {
        egui::style::ScrollAnimation::default()
    }
}

/// The active theme's motion character.
fn character() -> MotionCharacter {
    super::theme::active_design().motion
}

/// The easing things enter (and hovers rise) along.
pub fn enter_curve() -> fn(f32) -> f32 {
    |t| EASE_OUT.at(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Durations follow the theme's motion character; reduced motion still turns every duration
    /// off.
    #[test]
    fn the_theme_sets_the_pace() {
        use crate::theme::{self, Appearance, ThemeId};
        let ctx = egui::Context::default();
        let full = Appearance {
            reduce_motion: false,
            ..Appearance::STILL
        };
        for (high_contrast, scale) in [(false, 1.0), (true, 0.8)] {
            theme::set_high_contrast(high_contrast);
            theme::apply(&ctx, ThemeId::Midnight, full);
            assert!((time(0.5) - 0.5 * scale).abs() < 1e-6, "{high_contrast}");
        }
        theme::apply(&ctx, ThemeId::Midnight, Appearance::STILL);
        assert!(time(0.5).abs() < f32::EPSILON);
    }

    /// Reduced motion also stops egui's own scroll animation (a wheel step, `scroll_to_*`): the
    /// view jumps instead of gliding. Full motion keeps egui's glide.
    #[test]
    fn reduced_motion_stops_the_scroll_glide() {
        use crate::theme::{self, Appearance, ThemeId};
        let ctx = egui::Context::default();
        theme::apply(&ctx, ThemeId::Midnight, Appearance::STILL);
        let still = ctx.style_of(egui::Theme::Dark).scroll_animation;
        assert!(still.points_per_second.is_infinite(), "{still:?}");
        assert!(still.duration.max <= 0.0, "{still:?}");
        let full = Appearance {
            reduce_motion: false,
            ..Appearance::STILL
        };
        theme::apply(&ctx, ThemeId::Midnight, full);
        let moving = ctx.style_of(egui::Theme::Dark).scroll_animation;
        assert_eq!(moving, egui::style::ScrollAnimation::default());
    }

    #[test]
    fn preference_overrides_the_system() {
        assert!(MotionPref::System.reduces(Some(true)));
        assert!(!MotionPref::System.reduces(None));
        assert!(MotionPref::Reduced.reduces(Some(false)));
        assert!(!MotionPref::Full.reduces(Some(true)));
    }

    #[test]
    fn bezier_matches_its_ends_and_shape() {
        for b in [EASE_OUT, EASE_IN_OUT, SPRING_CURVE] {
            assert_eq!(b.at(0.0), 0.0);
            assert_eq!(b.at(1.0), 1.0);
        }
        // Ease-out is past halfway early; ease-in-out is symmetric about the middle.
        assert!(EASE_OUT.at(0.3) > 0.6, "{}", EASE_OUT.at(0.3));
        assert!((EASE_IN_OUT.at(0.5) - 0.5).abs() < 0.01);
        // The springy curve overshoots 1 before settling.
        let peak = (1..100)
            .map(|i| SPRING_CURVE.at(crate::int_f32(i) / 100.0))
            .fold(0.0_f32, f32::max);
        assert!(peak > 1.05 && peak < 1.15, "{peak}");
    }

    #[test]
    fn motion_names_parse() {
        assert_eq!(MotionPref::from_name("Reduced"), Some(MotionPref::Reduced));
        assert_eq!(MotionPref::from_name("system"), Some(MotionPref::System));
        assert_eq!(MotionPref::from_name("nope"), None);
        assert_eq!(MotionPref::ALL.map(MotionPref::label)[0], "Match system");
    }
}
