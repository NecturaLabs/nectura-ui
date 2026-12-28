//! Fades the whole window from how it looked to how it looks, for a change of everything at once
//! (another theme): a cut between a dark and a light window is a flash.
//!
//! The old look is a picture of the last frame, taken by the windowing backend and drawn over the
//! new one while it fades, so nothing is laid out or painted in both looks.

use egui::{Context, Event, LayerId, Order, Rect, TextureHandle, UserData, pos2};

use super::super::{motion, theme};

/// Seconds to wait for the picture before the change is made without it.
const PATIENCE: f64 = 0.1;

/// Seconds the fade takes, and the most one frame moves it on: the first frames of another theme
/// are slow ones, and a fade that skipped to its end would be the flash again.
const SECONDS: f32 = 0.2;

/// Marks the picture as the crossfade's own among other screenshots.
struct Shot;

/// Holds a change of look back for the frame it takes to picture the old one, then fades between
/// them. Keep one per window; call [`Self::ready`] while a change waits and [`Self::paint`] at the
/// end of every frame.
#[derive(Default)]
pub struct Crossfade {
    /// When a picture was asked for that has not come yet.
    asked: Option<f64>,
    /// The picture fading out, and how many seconds in it is.
    fading: Option<(TextureHandle, f32)>,
}

impl std::fmt::Debug for Crossfade {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Crossfade")
            .field("asked", &self.asked)
            .field("fading", &self.fading.is_some())
            .finish()
    }
}

impl Crossfade {
    /// Whether the look may change now. Asks for a picture of the window first and answers no
    /// until it is here; with reduced motion, or a backend that takes no pictures, the answer is
    /// yes without one.
    pub fn ready(&mut self, ctx: &Context) -> bool {
        if motion::reduced() {
            *self = Self::default();
            return true;
        }
        let now = ctx.input(|i| i.time);
        let Some(since) = self.asked else {
            // A change during a fade starts from what the window shows by then: the fade holds
            // still until it is pictured ([`Self::paint`]).
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(UserData::new(Shot)));
            self.asked = Some(now);
            ctx.request_repaint();
            return false;
        };
        let picture = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                Event::Screenshot {
                    user_data, image, ..
                } if user_data.data.as_ref().is_some_and(|d| d.is::<Shot>()) => {
                    Some(std::sync::Arc::clone(image))
                }
                _ => None,
            })
        });
        let largest = ctx.input(|i| i.max_texture_side);
        match picture {
            Some(image) if image.width().max(image.height()) <= largest => {
                let shot = ctx.load_texture("kit-crossfade", image, egui::TextureOptions::NEAREST);
                *self = Self {
                    asked: None,
                    fading: Some((shot, 0.0)),
                };
                true
            }
            None if now - since < PATIENCE => {
                ctx.request_repaint();
                false
            }
            _ => {
                *self = Self::default();
                true
            }
        }
    }

    /// Paints what is left of the old look over everything.
    pub fn paint(&mut self, ctx: &Context) {
        let Some((shot, elapsed)) = &mut self.fading else {
            return;
        };
        let t = *elapsed / motion::time(SECONDS).max(motion::MAX_STEP);
        if self.asked.is_none() {
            *elapsed += motion::step(ctx);
        }
        if t >= 1.0 {
            self.fading = None;
            return;
        }
        ctx.layer_painter(LayerId::new(Order::Debug, egui::Id::new("kit-crossfade")))
            .image(
                shot.id(),
                ctx.viewport_rect(),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                theme::untinted(1.0 - motion::EASE_IN_OUT.at(t)),
            );
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::Color32;
    use std::sync::Arc;

    fn frame(ctx: &Context, time: f64, events: Vec<Event>, f: impl FnMut(&Context)) -> usize {
        let mut f = f;
        let input = egui::RawInput {
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| f(ui.ctx()));
        out.textures_delta.clear();
        out.viewport_output
            .values()
            .flat_map(|v| &v.commands)
            .filter(|c| matches!(c, egui::ViewportCommand::Screenshot(_)))
            .count()
    }

    fn picture() -> Event {
        Event::Screenshot {
            viewport_id: egui::ViewportId::ROOT,
            user_data: UserData::new(Shot),
            image: Arc::new(egui::ColorImage::filled([4, 4], Color32::RED)),
        }
    }

    #[test]
    fn the_change_waits_for_the_picture_and_then_fades() {
        motion::set_reduced(false);
        let ctx = Context::default();
        let mut fade = Crossfade::default();
        let mut ready = true;
        let asked = frame(&ctx, 0.0, Vec::new(), |c| ready = fade.ready(c));
        assert_eq!((asked, ready), (1, false), "the old look is pictured first");
        // Somebody else's screenshot is not ours.
        let other = Event::Screenshot {
            viewport_id: egui::ViewportId::ROOT,
            user_data: UserData::default(),
            image: Arc::new(egui::ColorImage::filled([4, 4], Color32::RED)),
        };
        let asked = frame(&ctx, 0.02, vec![other], |c| ready = fade.ready(c));
        assert_eq!((asked, ready), (0, false));
        frame(&ctx, 0.03, vec![picture()], |c| ready = fade.ready(c));
        assert!(ready, "the picture is here");
        frame(&ctx, 0.05, Vec::new(), |c| fade.paint(c));
        assert!(fade.fading.is_some());
        frame(&ctx, 0.5, Vec::new(), |c| fade.paint(c));
        assert!(fade.fading.is_some(), "one slow frame does not end it");
        for i in 0..8 {
            let time = 0.6 + f64::from(i) * 0.1;
            frame(&ctx, time, Vec::new(), |c| fade.paint(c));
        }
        assert!(fade.fading.is_none(), "and the picture is freed");
    }

    /// A second change during a fade holds the first picture still until the next one is here,
    /// so the window never snaps to the full look in between.
    #[test]
    fn a_change_during_a_fade_keeps_the_picture_up() {
        motion::set_reduced(false);
        let ctx = Context::default();
        let mut fade = Crossfade::default();
        frame(&ctx, 0.0, Vec::new(), |c| {
            fade.ready(c);
        });
        frame(&ctx, 0.02, vec![picture()], |c| {
            assert!(fade.ready(c));
            fade.paint(c);
        });
        let mut ready = true;
        for i in 0..4 {
            let time = 0.04 + f64::from(i) * 0.02;
            frame(&ctx, time, Vec::new(), |c| {
                ready = fade.ready(c);
                fade.paint(c);
            });
            assert!(!ready && fade.fading.is_some(), "frame {i}");
        }
        assert!(
            fade.fading.as_ref().is_some_and(|(_, at)| *at < 0.05),
            "held still"
        );
        frame(&ctx, 0.12, vec![picture()], |c| ready = fade.ready(c));
        assert!(ready);
    }

    #[test]
    fn a_backend_without_pictures_does_not_hold_the_change_for_long() {
        motion::set_reduced(false);
        let ctx = Context::default();
        let mut fade = Crossfade::default();
        let mut ready = true;
        frame(&ctx, 0.0, Vec::new(), |c| ready = fade.ready(c));
        assert!(!ready);
        frame(&ctx, 0.2, Vec::new(), |c| ready = fade.ready(c));
        assert!(ready);
    }

    #[test]
    fn reduced_motion_changes_at_once() {
        motion::set_reduced(true);
        let ctx = Context::default();
        let mut ready = false;
        let asked = frame(&ctx, 0.0, Vec::new(), |c| {
            ready = Crossfade::default().ready(c);
        });
        motion::set_reduced(false);
        assert_eq!((asked, ready), (0, true));
    }
}
