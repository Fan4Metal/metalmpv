//! The end of playback (`after.rs`): what the end of a file leads to, the
//! sleep timer with its fade, the countdown before closing, sleep or
//! shutdown, and the action itself.

use super::*;
use crate::after::{self, Action, Countdown, Timer, When};

/// How often the timer's fade and the countdown are looked at.
const TICK: Duration = Duration::from_millis(250);

impl App {
    /// Whether mpv repeats the file itself: not while an end's action is
    /// chosen, which waits for the file to end.
    pub(super) fn loop_file_wanted(&self) -> bool {
        self.settings.repeat == Repeat::One && self.after.0 == Action::Nothing
    }

    /// The file playing came to its end: the next entry, or the end's
    /// action.
    pub(super) fn playback_ended(&mut self, ctx: &egui::Context) {
        let (action, when) = self.after;
        let (next, done) = after::at_end(
            action,
            when,
            self.playlist.next_in(Repeat::Off),
            self.playlist.next_in(self.settings.repeat),
        );
        if let Some(i) = next {
            self.play(i);
        }
        if done {
            log::info!("playback ended: {action:?}");
            self.end_action(ctx, action);
        }
    }

    /// Choose what is done at the end.
    pub(super) fn set_after(&mut self, action: Action, when: When) {
        self.after = (action, when);
        let wanted = self.loop_file_wanted();
        if let Some(player) = &mut self.player {
            player.set_loop_file(wanted);
        }
        let text = match action {
            Action::Nothing => tr!(
                "After playback: nothing".to_owned(),
                "По окончании: ничего".to_owned()
            ),
            _ => format!("{} — {}", when.label(), lower_first(action.label())),
        };
        self.osd.show(Osd::Text(text));
    }

    /// Start the sleep timer for `minutes`, or stop it.
    pub(super) fn set_sleep_timer(&mut self, minutes: Option<u32>) {
        self.end_fade();
        self.sleep_timer = minutes.map(|m| Timer::new(m, after::minute(), Instant::now()));
        let action = self.after.0;
        let text = match minutes {
            None => tr!("Sleep timer off", "Таймер сна выключен").to_owned(),
            Some(m) if action.counts_down() => tr!(
                format!(
                    "Sleep timer: {m} min, then: {}",
                    lower_first(action.label())
                ),
                format!(
                    "Таймер сна: {m} мин, затем — {}",
                    lower_first(action.label())
                )
            ),
            Some(m) => tr!(
                format!("Sleep timer: {m} min, then a pause"),
                format!("Таймер сна: {m} мин, затем пауза")
            ),
        };
        self.osd.show(Osd::Text(text));
    }

    /// The timer's next length, after the last off.
    pub(super) fn cycle_sleep_timer(&mut self) {
        self.set_sleep_timer(after::next_step(self.sleep_timer.map(|t| t.minutes)));
    }

    /// The sleep timer (the fade over its last seconds, the pause at its
    /// end) and the countdown; every frame, also while minimised.
    pub(super) fn follow_after(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let now = Instant::now();
        if let Some(timer) = self.sleep_timer {
            let left = timer.left(now);
            if left.is_zero() {
                log::info!("sleep timer: {} min ended", timer.minutes);
                self.sleep_timer = None;
                if let Some(player) = &mut self.player {
                    player.set_pause(true);
                }
                self.end_fade();
                let action = self.after.0;
                if action.counts_down() {
                    self.end_action(ctx, action);
                } else {
                    self.osd.show(Osd::Text(
                        tr!("Sleep timer: paused", "Таймер сна: пауза").to_owned(),
                    ));
                }
            } else {
                if left < after::FADE {
                    self.fade(timer.fade(now));
                }
                ctx.request_repaint_after(left.saturating_sub(after::FADE).max(TICK));
            }
        }
        if let Some(c) = self.countdown {
            if now >= c.ends {
                self.countdown = None;
                self.do_end_action(ctx, frame, c.action);
            } else {
                ctx.request_repaint_after(TICK);
            }
        }
    }

    /// The sound at `share` of the volume the fade started from, while it
    /// plays.
    fn fade(&mut self, share: f64) {
        let Some(player) = &mut self.player else {
            return;
        };
        let s = &player.state;
        if s.idle || s.paused || s.eof {
            return;
        }
        let from = *self.fade_from.get_or_insert(s.volume);
        let volume = (from * share * 10.0).round() / 10.0;
        if (s.volume - volume).abs() >= 0.5 {
            player.set_volume_keep_mute(volume);
        }
    }

    /// The volume as before the fade, muted or not as it is.
    fn end_fade(&mut self) {
        if let Some(volume) = self.fade_from.take()
            && let Some(player) = &mut self.player
        {
            player.set_volume_keep_mute(volume);
        }
    }

    /// The volume to keep: the fade's is not the user's.
    pub(super) fn volume_to_keep(&self) -> Option<f64> {
        self.fade_from
            .or_else(|| self.player.as_ref().map(|p| p.state.volume))
    }

    /// The end came: `action` now, or its countdown. Done once: nothing is
    /// chosen after it, and the timer stops.
    fn end_action(&mut self, ctx: &egui::Context, action: Action) {
        let when = self.after.1;
        self.after = (Action::Nothing, when);
        let wanted = self.loop_file_wanted();
        if let Some(player) = &mut self.player {
            player.set_loop_file(wanted);
        }
        self.sleep_timer = None;
        self.end_fade();
        match Countdown::new(action, Instant::now()) {
            Some(c) => {
                self.countdown = Some(c);
                // In sight, so that it can be cancelled.
                ctx.send_viewport_cmd_to(
                    egui::ViewportId::ROOT,
                    egui::ViewportCommand::Minimized(false),
                );
                ctx.request_repaint();
            }
            None if action == Action::Stop => self.osd.show_always(Osd::Text(
                tr!("Playback stopped", "Воспроизведение остановлено").to_owned(),
            )),
            None => {}
        }
    }

    /// Cancel the countdown (its window, `Esc`): whether there was one.
    pub(super) fn cancel_countdown(&mut self) -> bool {
        let Some(c) = self.countdown.take() else {
            return false;
        };
        log::info!("{:?} cancelled", c.action);
        self.osd
            .show_always(Osd::Text(tr!("Cancelled", "Отменено").to_owned()));
        true
    }

    fn do_end_action(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame, action: Action) {
        log::info!("after playback: {action:?}");
        match action {
            Action::Close | Action::ShutDown => {
                // eframe saves, then `on_exit` shuts down. A close acts in
                // a frame that is painted: a minimised window is restored.
                self.shut_down_on_exit = action == Action::ShutDown;
                ctx.send_viewport_cmd_to(
                    egui::ViewportId::ROOT,
                    egui::ViewportCommand::Minimized(false),
                );
                ctx.send_viewport_cmd_to(egui::ViewportId::ROOT, egui::ViewportCommand::Close);
            }
            Action::Sleep => {
                // Saved first: the computer may not wake.
                if let Some(storage) = frame.storage_mut() {
                    eframe::App::save(self, storage);
                    storage.flush();
                }
                if let Some(player) = &mut self.player {
                    player.set_pause(true);
                }
                // `SetSuspendState` returns once the computer woke.
                let started = crate::worker::spawn("sleep", || {
                    if let Err(e) = win::power(win::Power::Sleep) {
                        log::warn!("cannot sleep: {e}");
                    }
                });
                if let Err(e) = started {
                    log::warn!("cannot sleep: {e}");
                }
            }
            Action::Nothing | Action::Stop => {}
        }
    }

    /// The countdown's window over everything: what happens in how long,
    /// do it now, cancel.
    pub(super) fn countdown_window(&mut self, ctx: &egui::Context) {
        let Some(c) = self.countdown else {
            return;
        };
        let now = Instant::now();
        let mut cancel = false;
        let mut at_once = false;
        egui::Modal::new(egui::Id::new("after_countdown")).show(ctx, |ui| {
            ui.set_width(340.0);
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(c.text(now))
                    .size(18.0)
                    .color(style::TEXT_BRIGHT),
            );
            let total = c.action.countdown().unwrap_or(Duration::from_secs(1));
            let left = c.ends.saturating_duration_since(now);
            ui.add_space(8.0);
            ui.add(
                egui::ProgressBar::new(left.as_secs_f32() / total.as_secs_f32())
                    .desired_height(4.0),
            );
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                cancel = ui.button(tr!("Cancel", "Отмена")).clicked();
                at_once = ui.button(c.now_label()).clicked();
            });
        });
        // Not `should_close`: `Esc` is the player's (`Cmd::Escape` cancels
        // first); taken here too, it then closed the player.
        if cancel {
            self.cancel_countdown();
        } else if at_once && let Some(c) = &mut self.countdown {
            c.ends = now;
            ctx.request_repaint();
        }
    }
}

/// `text` with its first letter small, to follow a dash.
fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_lowercase().chain(chars).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_first_letter() {
        assert_eq!(lower_first("Выключить компьютер"), "выключить компьютер");
        assert_eq!(lower_first(""), "");
    }
}
