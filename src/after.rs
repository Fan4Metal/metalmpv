//! What happens when playback ends (the context menu's **After playback**)
//! and the sleep timer. Both last for the session only: a shutdown chosen
//! once must not come back at the next start. `App::follow_after` runs
//! them, `App::playback_ended` is told the end of a file.

use std::time::{Duration, Instant};

/// What is done at the end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Action {
    /// Playback goes on as usual (repeat included).
    #[default]
    Nothing,
    /// The next file is not started.
    Stop,
    /// The player closes.
    Close,
    /// The computer goes to sleep (the player stays, paused).
    Sleep,
    /// The computer shuts down (the player closes first).
    ShutDown,
}

impl Action {
    pub const ALL: [Action; 5] = [
        Action::Nothing,
        Action::Stop,
        Action::Close,
        Action::Sleep,
        Action::ShutDown,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Action::Nothing => tr!("Do nothing", "Ничего не делать"),
            Action::Stop => tr!("Stop playing", "Остановить воспроизведение"),
            Action::Close => tr!("Close the player", "Закрыть плеер"),
            Action::Sleep => tr!("Put the computer to sleep", "Перевести компьютер в сон"),
            Action::ShutDown => tr!("Shut the computer down", "Выключить компьютер"),
        }
    }

    /// Whether it waits for a [`Countdown`] that can be cancelled.
    pub fn counts_down(self) -> bool {
        self.countdown().is_some()
    }

    /// How long the countdown before it lasts.
    pub fn countdown(self) -> Option<Duration> {
        match self {
            Action::Nothing | Action::Stop => None,
            Action::Close => Some(Duration::from_secs(10)),
            Action::Sleep | Action::ShutDown => Some(Duration::from_secs(30)),
        }
    }
}

/// When the [`Action`] is done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum When {
    /// At the end of the file playing.
    File,
    /// At the end of the playlist's last entry (the repeat of the list or
    /// of a file set aside meanwhile).
    #[default]
    Playlist,
}

impl When {
    pub const ALL: [When; 2] = [When::File, When::Playlist];

    pub fn label(self) -> &'static str {
        match self {
            When::File => tr!("After this file", "После этого файла"),
            When::Playlist => tr!("After the playlist", "После плейлиста"),
        }
    }
}

/// The sleep timer's lengths, in minutes.
pub const TIMER_STEPS: [u32; 6] = [15, 30, 45, 60, 90, 120];

/// The sound fades out over the timer's last seconds.
pub const FADE: Duration = Duration::from_secs(30);

/// The step after `minutes` (none: the first), none after the last:
/// a key goes round them.
pub fn next_step(minutes: Option<u32>) -> Option<u32> {
    match minutes {
        None => Some(TIMER_STEPS[0]),
        Some(m) => TIMER_STEPS.iter().copied().find(|s| *s > m),
    }
}

/// The timer's minute: `METALMPV_MINUTE` seconds for trying it, else 60.
pub fn minute() -> Duration {
    let seconds = std::env::var("METALMPV_MINUTE")
        .ok()
        .and_then(|s| s.parse::<f64>().ok())
        .filter(|s| *s > 0.0)
        .unwrap_or(60.0);
    Duration::from_secs_f64(seconds)
}

/// The sleep timer running.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timer {
    /// As chosen.
    pub minutes: u32,
    pub ends: Instant,
}

impl Timer {
    /// `minutes` of `minute` (a minute; shorter for trying it,
    /// [`minute`]).
    pub fn new(minutes: u32, minute: Duration, now: Instant) -> Timer {
        Timer {
            minutes,
            ends: now + minute * minutes,
        }
    }

    pub fn left(&self, now: Instant) -> Duration {
        self.ends.saturating_duration_since(now)
    }

    /// The share of the volume left (1 before the fade, 0 at the end).
    pub fn fade(&self, now: Instant) -> f64 {
        (self.left(now).as_secs_f64() / FADE.as_secs_f64()).clamp(0.0, 1.0)
    }
}

/// An action about to be done, which the user can cancel or hasten.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Countdown {
    pub action: Action,
    pub ends: Instant,
}

impl Countdown {
    /// None for an action done at once.
    pub fn new(action: Action, now: Instant) -> Option<Countdown> {
        Some(Countdown {
            action,
            ends: now + action.countdown()?,
        })
    }

    /// Whole seconds left, rounded up (shown).
    pub fn seconds_left(&self, now: Instant) -> u64 {
        self.ends
            .saturating_duration_since(now)
            .as_secs_f64()
            .ceil() as u64
    }

    /// The question of the countdown's window.
    pub fn text(&self, now: Instant) -> String {
        let s = self.seconds_left(now);
        match self.action {
            Action::Close => tr!(
                format!("The player closes in {s} s"),
                format!("Плеер закроется через {s} с")
            ),
            Action::Sleep => tr!(
                format!("The computer goes to sleep in {s} s"),
                format!("Компьютер уснёт через {s} с")
            ),
            _ => tr!(
                format!("The computer shuts down in {s} s"),
                format!("Компьютер выключится через {s} с")
            ),
        }
    }

    /// The button that does it at once.
    pub fn now_label(&self) -> &'static str {
        match self.action {
            Action::Close => tr!("Close now", "Закрыть сейчас"),
            Action::Sleep => tr!("Sleep now", "Уснуть сейчас"),
            _ => tr!("Shut down now", "Выключить сейчас"),
        }
    }
}

/// What the end of a file leads to, with `next` the entry that would
/// play after it with the list not repeated: the next entry to play, or
/// the end (`true`: the action is done). Without an action, `repeated`
/// (the next entry with the repeat) plays.
pub fn at_end(
    action: Action,
    when: When,
    next: Option<usize>,
    repeated: Option<usize>,
) -> (Option<usize>, bool) {
    match (action, when) {
        (Action::Nothing, _) => (repeated, false),
        (_, When::File) => (None, true),
        (_, When::Playlist) => (next, next.is_none()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_go_round() {
        assert_eq!(next_step(None), Some(15));
        assert_eq!(next_step(Some(15)), Some(30));
        assert_eq!(next_step(Some(90)), Some(120));
        assert_eq!(next_step(Some(120)), None);
        // A length not among them: the next above.
        assert_eq!(next_step(Some(50)), Some(60));
    }

    #[test]
    fn the_timer_fades_at_its_end() {
        let t0 = Instant::now();
        let timer = Timer::new(15, Duration::from_secs(60), t0);
        assert_eq!(timer.left(t0), Duration::from_secs(900));
        assert_eq!(timer.fade(t0), 1.0);
        let at = |s: u64| t0 + Duration::from_secs(s);
        assert_eq!(timer.fade(at(870)), 1.0);
        assert!((timer.fade(at(885)) - 0.5).abs() < 1e-9);
        assert_eq!(timer.fade(at(900)), 0.0);
        assert_eq!(timer.fade(at(1000)), 0.0);
        assert_eq!(timer.left(at(1000)), Duration::ZERO);
    }

    #[test]
    fn the_end_of_a_file() {
        use Action::*;
        // Nothing chosen: the repeat as usual.
        assert_eq!(
            at_end(Nothing, When::File, Some(3), Some(3)),
            (Some(3), false)
        );
        assert_eq!(
            at_end(Nothing, When::Playlist, None, Some(0)),
            (Some(0), false)
        );
        // After this file: whatever comes next.
        assert_eq!(at_end(ShutDown, When::File, Some(3), Some(3)), (None, true));
        // After the list: the next entry, the list not repeated.
        assert_eq!(
            at_end(Close, When::Playlist, Some(3), Some(3)),
            (Some(3), false)
        );
        assert_eq!(at_end(Stop, When::Playlist, None, Some(0)), (None, true));
    }

    #[test]
    fn countdowns() {
        let t0 = Instant::now();
        assert_eq!(Countdown::new(Action::Stop, t0), None);
        assert!(!Action::Nothing.counts_down());
        let c = Countdown::new(Action::ShutDown, t0).unwrap();
        assert_eq!(c.seconds_left(t0), 30);
        assert_eq!(c.seconds_left(t0 + Duration::from_millis(100)), 30);
        assert_eq!(c.seconds_left(t0 + Duration::from_millis(29_100)), 1);
        assert_eq!(c.seconds_left(t0 + Duration::from_secs(31)), 0);
        let close = Countdown::new(Action::Close, t0).unwrap();
        assert_eq!(close.seconds_left(t0), 10);
    }
}
