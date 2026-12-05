//! The commands of the player and the keys that give them (`keymap.rs`).
//! `Event::Key::key` is the logical key, or the physical one for a letter
//! of a non-Latin layout (egui-winit), so `M` and `,` `.` work in the
//! Russian layout too.

use crate::keymap::{Chord, Keymap};
use crate::tracks::Kind;

/// What a key, a button or a menu asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    TogglePause,
    Stop,
    /// Seek by the short (Left, Right) or long (Ctrl) step on a keyframe,
    /// `1` or `-1` times.
    SeekShort(f64),
    SeekLong(f64),
    /// Seek by seconds to the exact frame (Shift+Left, Shift+Right).
    SeekExact(f64),
    Frame {
        forward: bool,
    },
    Start,
    End,
    Volume(f64),
    ToggleMute,
    /// Move the sound by this many steps of `audio::DELAY_STEP` against
    /// the picture (`Ctrl+=` later, `Ctrl+-` earlier); 0 puts it back
    /// (`Ctrl+0`).
    AudioDelay(f64),
    /// Move the subtitles by this many steps of `audio::DELAY_STEP`
    /// (`Shift+.` later, `Shift+,` earlier); 0 puts them back (`Shift+0`).
    SubDelay(f64),
    /// The sound's delay set to this many seconds (the panel's slider).
    SetAudioDelay(f64),
    /// The subtitles' delay set to this many seconds (the panel's slider).
    SetSubDelay(f64),
    /// The subtitle delay set so that the line after the one on screen
    /// (before it, when negative) shows now (`Ctrl+Shift+Right`/`Left`).
    SubStep(i32),
    /// The playback speed by this many steps of `format::SPEEDS` (`C`
    /// faster, `X` slower), 0 for normal (`Z`), as in GOM Player.
    Speed(i32),
    /// The playback speed itself (the context menu).
    SetSpeed(f64),
    ToggleFullscreen,
    /// Close the information window (its big cover first), else the
    /// tracks window, else the panel, else the fullscreen playlist, else
    /// leave fullscreen, else bring the interface back after `7`, else
    /// close the program.
    Escape,
    Next,
    Prev,
    Open,
    /// Ask for an address to play (`Ctrl+U`).
    OpenUrl,
    /// Open the files or the address on the clipboard (`Ctrl+V`,
    /// `Shift+Insert`: not a chord of the keymap, see `win::take_paste`).
    Paste,
    /// Ask for a time in the file to go to (`Ctrl+G`).
    GoToTime,
    TogglePlaylist,
    /// The playlist in a window of its own, or back in the player's.
    TogglePlaylistWindow,
    About,
    Settings,
    /// Delete the selected playlist entry.
    Delete,
    // Commands of the mouse only.
    /// Move to `seconds` (the seek bar).
    SeekTo {
        seconds: f64,
        exact: bool,
    },
    SetVolume(f64),
    PlayIndex(usize),
    PlaylistAdd,
    /// Remove the entries selected in the playlist.
    PlaylistRemoveSelected,
    /// Move the selected entries to this slot (0 before the first entry).
    PlaylistMove(usize),
    /// Show the search field of the playlist (`Ctrl+F`).
    PlaylistSearch,
    /// Show an IPTV list's entries under their groups, or not.
    TogglePlaylistGroups,
    /// Show how far the playlist's entries were watched, or not.
    TogglePlaylistProgress,
    PlaylistSort,
    PlaylistClear,
    /// Write the playlist to an M3U8 file.
    PlaylistSave,
    /// Put the playlist in a random order.
    PlaylistShuffle,
    /// Repeat off, the file, the list (`R`).
    CycleRepeat,
    /// The A-B repeat's start here (`[`), its end here (`]`: playback goes
    /// back to the start from there), none (`\`); the context menu.
    LoopA,
    LoopB,
    LoopClear,
    /// Save the A-B stretch as a file of its own (`Ctrl+Shift+S`).
    SaveClip,
    /// A, then B, then none, as mpv's `l` (no key by default).
    CycleLoop,
    /// Over the other windows: never, always, while playing (`Ctrl+T`).
    CycleOnTop,
    SetOnTop(crate::settings::OnTop),
    SetRepeat(crate::playlist::Repeat),
    /// What is done at the end of playback, and when (`after.rs`).
    SetAfter(crate::after::Action),
    SetAfterWhen(crate::after::When),
    /// The sleep timer for so many minutes, or off.
    SetSleepTimer(Option<u32>),
    /// The sleep timer's next length, after the last off (no key by
    /// default).
    CycleSleepTimer,
    /// Open or close the tracks window (`T`).
    ToggleTracks,
    /// The next audio track (`A`), the next subtitles or none (`S`, `J`),
    /// subtitles off and on again (`V`).
    CycleAudio,
    CycleSubs,
    ToggleSubs,
    SelectAudio(i64),
    SelectSub(Option<i64>),
    /// The next second subtitles, at the top, or none (`Shift+S`); a
    /// track as the second subtitles, or none.
    CycleSecondSubs,
    SelectSecondSub(Option<i64>),
    /// Subtitles from a file of their own.
    LoadSubtitles,
    /// Sound from a file of its own, as an audio track.
    LoadAudio,
    /// Take away a track loaded from a file of its own.
    RemoveTrack(Kind, i64),
    /// Go to the start of chapter `n` (from 0).
    Chapter(usize),
    /// Play edition `id` (mpv's): a disc's title, a file's edition.
    Edition(i64),
    /// Go to a DVD's root menu (`Alt+M`).
    DiscMenu,
    /// A key of a DVD's menu while one shows: the arrows, Enter, Backspace.
    DiscKey(DiscKey),
    /// The pointer over a DVD's menu at `x`, `y` of the frame as decoded
    /// (0 to 1); `click`: pressed there.
    DiscPointer {
        x: f32,
        y: f32,
        click: bool,
    },
    /// Show or hide the chapter marks on the seek bar.
    ToggleChapterMarks,
    /// Turn the user's shaders on or off (`quality.rs`).
    ToggleShaders,
    /// Turn the smooth motion on or off (`quality.rs`).
    ToggleSmooth,
    /// Open or close the file's information window (`I`).
    ToggleInfo,
    /// Show or hide the information's chips over the picture (`Ctrl+I`).
    ToggleInfoOverlay,
    /// Open or close the Video, sound and subtitles panel (`U`, next to the
    /// information's `I`; `F7` as in GOM Player).
    ToggleVideoPanel,
    /// Open the panel on its Sound tab (a key of one's own: the context
    /// menu's item is gone).
    ShowEqualizer,
    /// Save the frame on screen into Pictures\MetalMPV (`Ctrl+E`).
    SaveFrame,
    /// Put the frame on screen on the clipboard, as `SaveFrame` saves it
    /// (`Ctrl+C`, `Ctrl+Insert`).
    CopyFrame,
    /// The position playing on the clipboard as text (`1:23:45`).
    CopyTime,
    /// The same to the millisecond, for converters (`00:23:45.678`).
    CopyTimeExact,
    /// Save a video map of the file playing, its frames in a grid on one
    /// picture, into the frames' folder (`Ctrl+M`, `video_map.rs`).
    SaveVideoMap,
    /// Open the folder of the saved frames.
    ShowFrames,
    /// Save the file's cover as a picture file.
    SaveCover,
    /// Play recent file `n` of the start screen.
    OpenRecent(usize),
    ClearRecent,
    /// Show the file in Explorer.
    ShowInFolder,
    /// Show the file compared with the one playing (B) in Explorer.
    ShowComparedInFolder,
    /// Show playlist entry `n` in Explorer.
    ShowEntryInFolder(usize),
    /// The time in the control bar: both, elapsed, remaining (a click on it).
    CycleTime,
    /// The position, the duration and the chapter on the OSD (`Tab`).
    ShowPosition,
    /// Size the window for the picture at this part of the video's size
    /// (`1` to `4`: 0.5, 1, 1.5, 2).
    WindowScale(f64),
    /// The largest window the work area holds, the picture without black
    /// bars (`5`).
    FitScreen,
    /// Size the window to the picture shown, without the black bars
    /// (`` ` ``, the key left of 1).
    FitWindow,
    /// Fullscreen with the picture filling the screen, cropped, or the
    /// whole picture again, still in fullscreen (`6`).
    ToggleFill,
    /// Only the picture in the window, or the title row, the control bar
    /// and the playlist again (`7`, the context menu).
    ToggleInterface,
    /// The next of the interfaces: full, without the title row, compact,
    /// only the picture (`8`).
    CycleInterface,
    /// One of the interfaces (the context menu).
    SetInterface(crate::settings::Interface),
    /// The mini player, a small window over the others with Play and the
    /// volume over the picture, or the player's window again (`0`).
    ToggleMini,
    /// Force the picture's shape, or the file's again (the context menu).
    SetAspect(crate::adjust::Aspect),
    /// The picture's adjustments back to none, as the panel's Video tab's
    /// Reset all (`Q`).
    ResetPicture,
    /// The subtitles' look back to the default (the Subtitles tab's Reset
    /// all).
    ResetSubStyle,
    /// The equalizer flat and off.
    ResetEqualizer,
    /// The next chapter (`1`) or back (`-1`: the start of the one playing,
    /// or the one before just after a start; `chapters::step`).
    ChapterStep(i32),
    /// Turn the picture a quarter clockwise.
    Rotate,
    /// The next of the picture's shapes (`adjust::Aspect::ALL`).
    CycleAspect,
    /// Deinterlacing: auto, on, off.
    CycleDeinterlace,
    /// A colour property by this many points (of -100..100).
    Color(crate::adjust::Color, i64),
    /// The zoom by this many percent.
    Zoom(i64),
    /// The pan by these percent of the picture, right and down positive.
    Pan(i64, i64),
    /// The zoom and the pan back to none.
    ZoomReset,
    ToggleEqualizer,
    ToggleNormalize,
    ToggleVoiceBoost,
    /// Stereo spread over 5.1, or not.
    ToggleUpmix,
    /// A bookmark at the place playing (`Ctrl+B`, the context menu).
    AddBookmark,
    /// Go to bookmark `n` (the context menu), opening its file.
    GoToBookmark(usize),
    DeleteBookmark(usize),
    ClearBookmarks,
    Minimize,
    ToggleMaximize,
    Close,
    /// Compare the file playing with another, chosen in a dialog
    /// (`compare.rs`).
    CompareWith,
    /// Compare playlist entry `.0` (played if it is not) with entry `.1`.
    CompareEntries(usize, usize),
    /// The comparison's next way of showing the two (`compare::Mode`).
    CycleCompare,
    SetCompare(crate::compare::Mode),
    /// The two sides swapped.
    SwapCompare,
    /// Flip: the other of A and B shown whole (`G`); in another way of
    /// showing, the flip with B.
    CompareFlip,
    /// B later by this many of its frames (earlier when negative); 0 puts
    /// it back in step.
    CompareShift(i32),
    EndCompare,
}

/// The keys a DVD's menu takes while it shows, in place of their own
/// commands, as a player's remote: the arrows move between its buttons,
/// Enter presses one, Backspace goes back (`Escape` keeps its own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscKey {
    Up,
    Down,
    Left,
    Right,
    Select,
    Back,
}

impl DiscKey {
    /// Of a key without modifiers.
    fn of(key: egui::Key) -> Option<Self> {
        use egui::Key;
        Some(match key {
            Key::ArrowUp => Self::Up,
            Key::ArrowDown => Self::Down,
            Key::ArrowLeft => Self::Left,
            Key::ArrowRight => Self::Right,
            Key::Enter => Self::Select,
            Key::Backspace => Self::Back,
            _ => return None,
        })
    }

    /// mpv's `discnav` action.
    pub fn action(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Left => "left",
            Self::Right => "right",
            Self::Select => "select",
            Self::Back => "prev",
        }
    }
}

/// The step of the volume keys and of a wheel notch, in percent.
pub const VOLUME_STEP: f64 = 5.0;

/// The command of `chord` in `map`; `repeat` is a key held down, which
/// repeats only what [`crate::keymap::Action::repeats`] says.
pub fn command(map: &Keymap, chord: Chord, repeat: bool) -> Option<Cmd> {
    let action = map.action(chord)?;
    (!repeat || action.repeats()).then(|| action.cmd())
}

/// The commands of this frame's keys and of the mouse's side buttons, in
/// order; while a DVD's menu shows (`disc_menu`), its keys go to it.
/// Consumed keys are not seen by the widgets; call it when no text field
/// has the focus.
pub fn keys(ctx: &egui::Context, map: &Keymap, disc_menu: bool) -> Vec<Cmd> {
    ctx.input(|i| {
        i.events
            .iter()
            .filter_map(|e| {
                if disc_menu
                    && let egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } = e
                    && modifiers.is_none()
                    && let Some(k) = DiscKey::of(*key)
                {
                    return Some(Cmd::DiscKey(k));
                }
                let (chord, repeat) = Chord::of_event(e, i.modifiers)?;
                command(map, chord, repeat)
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Key, Modifiers, PointerButton};

    /// The default command of `key` with `m`.
    fn default_command(key: Key, m: Modifiers, repeat: bool) -> Option<Cmd> {
        command(&Keymap::default(), Chord::of_key(key, m)?, repeat)
    }

    #[test]
    fn side_buttons_seek() {
        let map = Keymap::default();
        let button = |b, m| command(&map, Chord::of_button(b, m).unwrap(), false);
        assert_eq!(
            button(PointerButton::Extra1, Modifiers::NONE),
            Some(Cmd::SeekShort(-1.0))
        );
        assert_eq!(
            button(PointerButton::Extra2, Modifiers::COMMAND),
            Some(Cmd::SeekLong(1.0))
        );
        assert_eq!(
            button(PointerButton::Extra1, Modifiers::SHIFT),
            Some(Cmd::SeekExact(-1.0))
        );
        assert_eq!(
            Chord::of_button(PointerButton::Primary, Modifiers::NONE),
            None
        );
    }

    #[test]
    fn arrows_seek() {
        let none = Modifiers::NONE;
        assert_eq!(
            default_command(Key::ArrowRight, none, false),
            Some(Cmd::SeekShort(1.0))
        );
        assert_eq!(
            default_command(Key::ArrowLeft, Modifiers::COMMAND, false),
            Some(Cmd::SeekLong(-1.0))
        );
        assert_eq!(
            default_command(Key::ArrowLeft, Modifiers::SHIFT, true),
            Some(Cmd::SeekExact(-1.0))
        );
    }

    #[test]
    fn held_keys_repeat_only_motion() {
        assert_eq!(default_command(Key::Space, Modifiers::NONE, true), None);
        assert_eq!(default_command(Key::Enter, Modifiers::NONE, true), None);
        assert_eq!(
            default_command(Key::ArrowUp, Modifiers::NONE, true),
            Some(Cmd::Volume(VOLUME_STEP))
        );
        assert_eq!(
            default_command(Key::Period, Modifiers::NONE, true),
            Some(Cmd::Frame { forward: true })
        );
    }

    #[test]
    fn shift_comma_period_move_the_subtitles() {
        let shift = Modifiers::SHIFT;
        assert_eq!(
            default_command(Key::Comma, shift, false),
            Some(Cmd::SubDelay(-1.0))
        );
        assert_eq!(
            default_command(Key::Period, shift, true),
            Some(Cmd::SubDelay(1.0))
        );
        assert_eq!(
            default_command(Key::Num0, shift, false),
            Some(Cmd::SubDelay(0.0))
        );
        assert_eq!(
            default_command(Key::Comma, Modifiers::NONE, false),
            Some(Cmd::Frame { forward: false })
        );
    }

    #[test]
    fn ctrl_t_on_top_t_tracks() {
        assert_eq!(
            default_command(Key::T, Modifiers::COMMAND, false),
            Some(Cmd::CycleOnTop)
        );
        assert_eq!(
            default_command(Key::T, Modifiers::NONE, false),
            Some(Cmd::ToggleTracks)
        );
    }

    #[test]
    fn c_x_z_set_the_speed() {
        let none = Modifiers::NONE;
        assert_eq!(default_command(Key::C, none, false), Some(Cmd::Speed(1)));
        assert_eq!(default_command(Key::X, none, false), Some(Cmd::Speed(-1)));
        assert_eq!(default_command(Key::Z, none, false), Some(Cmd::Speed(0)));
        assert_eq!(
            default_command(Key::C, Modifiers::COMMAND, false),
            Some(Cmd::CopyFrame)
        );
    }

    #[test]
    fn ctrl_plus_minus_move_the_sound() {
        let ctrl = Modifiers::COMMAND;
        assert_eq!(
            default_command(Key::Equals, ctrl, false),
            Some(Cmd::AudioDelay(1.0))
        );
        assert_eq!(
            default_command(Key::Plus, ctrl, true),
            Some(Cmd::AudioDelay(1.0))
        );
        assert_eq!(
            default_command(Key::Minus, ctrl, false),
            Some(Cmd::AudioDelay(-1.0))
        );
        assert_eq!(
            default_command(Key::Num0, ctrl, false),
            Some(Cmd::AudioDelay(0.0))
        );
        assert_eq!(default_command(Key::Minus, Modifiers::NONE, false), None);
    }

    #[test]
    fn digits_size_the_picture() {
        let none = Modifiers::NONE;
        let scale = |key| default_command(key, none, false);
        assert_eq!(scale(Key::Num1), Some(Cmd::WindowScale(0.5)));
        assert_eq!(scale(Key::Num2), Some(Cmd::WindowScale(1.0)));
        assert_eq!(scale(Key::Num3), Some(Cmd::WindowScale(1.5)));
        assert_eq!(scale(Key::Num4), Some(Cmd::WindowScale(2.0)));
        assert_eq!(scale(Key::Num5), Some(Cmd::FitScreen));
        assert_eq!(scale(Key::Backtick), Some(Cmd::FitWindow));
        assert_eq!(scale(Key::Num6), Some(Cmd::ToggleFill));
        assert_eq!(scale(Key::Num7), Some(Cmd::ToggleInterface));
        assert_eq!(scale(Key::Num8), Some(Cmd::CycleInterface));
        assert_eq!(scale(Key::Num0), Some(Cmd::ToggleMini));
        assert_eq!(default_command(Key::Num4, none, true), None);
        assert_eq!(default_command(Key::Num1, Modifiers::ALT, false), None);
    }

    #[test]
    fn picture_keys() {
        use crate::adjust::Color;
        let ctrl = Modifiers::COMMAND;
        let alt = Modifiers::ALT;
        // Colour keys with Ctrl: the digits alone size the window.
        assert_eq!(
            default_command(Key::Num1, ctrl, false),
            Some(Cmd::Color(Color::Brightness, -2))
        );
        assert_eq!(
            default_command(Key::Num4, ctrl, true),
            Some(Cmd::Color(Color::Contrast, 2))
        );
        assert_eq!(default_command(Key::Equals, alt, true), Some(Cmd::Zoom(10)));
        assert_eq!(
            default_command(Key::ArrowLeft, alt, true),
            Some(Cmd::Pan(-2, 0))
        );
        assert_eq!(default_command(Key::R, ctrl, false), Some(Cmd::Rotate));
        assert_eq!(default_command(Key::R, ctrl, true), None);
        assert_eq!(
            default_command(Key::PageDown, ctrl, false),
            Some(Cmd::ChapterStep(1))
        );
        assert_eq!(
            default_command(Key::E, Modifiers::NONE, false),
            Some(Cmd::ToggleEqualizer)
        );
    }

    #[test]
    fn other_keys() {
        let none = Modifiers::NONE;
        let ctrl = Modifiers::COMMAND;
        assert_eq!(default_command(Key::O, ctrl, false), Some(Cmd::Open));
        assert_eq!(
            default_command(Key::F7, none, false),
            Some(Cmd::ToggleVideoPanel)
        );
        assert_eq!(
            default_command(Key::U, none, false),
            Some(Cmd::ToggleVideoPanel)
        );
        assert_eq!(default_command(Key::U, ctrl, false), Some(Cmd::OpenUrl));
        assert_eq!(default_command(Key::E, ctrl, false), Some(Cmd::SaveFrame));
        assert_eq!(
            default_command(Key::Tab, none, false),
            Some(Cmd::ShowPosition)
        );
        assert_eq!(default_command(Key::O, none, false), None);
        assert_eq!(
            default_command(Key::Q, none, false),
            Some(Cmd::ResetPicture)
        );
        assert_eq!(
            default_command(Key::F11, none, false),
            Some(Cmd::ToggleFullscreen)
        );
        assert_eq!(
            default_command(Key::Enter, Modifiers::ALT, false),
            Some(Cmd::ToggleFullscreen)
        );
        assert_eq!(
            default_command(Key::Comma, ctrl, false),
            Some(Cmd::Settings)
        );
        assert_eq!(default_command(Key::A, none, false), Some(Cmd::CycleAudio));
        assert_eq!(default_command(Key::J, none, true), None);
        assert_eq!(default_command(Key::S, none, false), Some(Cmd::CycleSubs));
    }

    #[test]
    fn changed_keys() {
        let mut map = Keymap::default();
        let g = Chord::of_key(Key::G, Modifiers::NONE).unwrap();
        map.assign(crate::keymap::Action::Stop, None, g);
        assert_eq!(command(&map, g, false), Some(Cmd::Stop));
        let space = Chord::of_key(Key::Space, Modifiers::NONE).unwrap();
        map.remove(crate::keymap::Action::Pause, 0);
        assert_eq!(command(&map, space, false), None);
    }
}
