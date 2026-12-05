//! Settings kept between runs in eframe's storage
//! (`%APPDATA%\MetalMPV\data\app.ron`, or [`PORTABLE_FILE`] next to the exe,
//! see [`location`]). Window size and position and egui's own state (panel
//! widths) are saved by eframe itself (`persist_window`).
//!
//! Plain strings through `eframe::Storage`: no serde derives needed, and an
//! unknown or malformed value falls back to its default, so settings of an
//! older or newer version never make the file unreadable.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::audio::{self, Channels, Passthrough};
use crate::format::TimeMode;
use crate::i18n::LangChoice;
use crate::keymap::Keymap;
use crate::playlist::Repeat;
use crate::sub_style::{self, SubStyle};
use crate::tracks::Likeness;
use crate::ui::osd::{self, OsdStyle};
use crate::ui::style::{Accent, Theme};

const LANGUAGE: &str = "language";
const CHECK_UPDATES: &str = "check_updates";
const LAST_UPDATE_CHECK: &str = "last_update_check";
const VOLUME: &str = "volume";
const MUTE: &str = "mute";
const SEEK_SHORT: &str = "seek_short";
const SEEK_LONG: &str = "seek_long";
const HWDEC: &str = "hwdec";
const SCALING: &str = "scaling";
const SHADERS: &str = "shaders";
const SHADERS_ON: &str = "shaders_on";
const SMOOTH_MOTION: &str = "smooth_motion";
const ICC_PROFILE: &str = "icc_profile";
const FILL_PLAYLIST: &str = "fill_playlist_from_folder";
const FILL_AUDIO_ONLY: &str = "fill_playlist_audio_only";
const CHANNEL_LOGOS: &str = "channel_logos";
const PLAYLIST_VISIBLE: &str = "playlist_visible";
const TRACKS_WIDE: &str = "tracks_wide";
const PLAYLIST_GROUPS: &str = "playlist_groups";
const PLAYLIST_PROGRESS: &str = "playlist_progress";
const CHAPTER_MARKS: &str = "chapter_marks";
const SEEK_PREVIEW: &str = "seek_preview";
const TIME_DISPLAY: &str = "time_display";
const FULLSCREEN_TRANSPARENCY: &str = "fullscreen_transparency";
const FULLSCREEN_TITLE: &str = "fullscreen_title";
/// Keys of settings there are no more, removed when saving: the panels
/// could be unpinned (the information window is always pinned now, the
/// Video, sound and subtitles panel stands over its button), the chips of
/// the information window could be grey (they are always in colour), the
/// OSD's fading could be set (a fixed 0.4 s within `osd_duration` now).
const DROPPED: [&str; 4] = ["panels_pinned", "info_pinned", "info_colours", "osd_fade"];
const SNAP_TO_CENTRE: &str = "snap_to_centre";
const SEVERAL_COPIES: &str = "several_copies";
const REPEAT: &str = "repeat";
const ON_TOP: &str = "on_top";
const WINDOW_ON_OPEN: &str = "window_on_open";
const FRAMES_FOLDER: &str = "frames_folder";
const FRAMES_FORMAT: &str = "frames_format";
const CLIP: &str = "clip";
const VIDEO_MAP: &str = "video_map";
const VIDEO_MAP_COPY: &str = "video_map_copy";
const INTERFACE: &str = "interface";
const MEDIA_KEYS: &str = "media_keys";
const AUDIO_LANGUAGES: &str = "audio_languages";
const SUB_MODE: &str = "sub_mode";
const SUB_LANGUAGES: &str = "sub_languages";
const SUB_AUTO: &str = "sub_auto";
const AUDIO_AUTO: &str = "audio_auto";
const KEYS: &str = "keys";
const ACCENT: &str = "accent";
const THEME: &str = "theme";
const PLAYLIST_DETACHED: &str = "playlist_detached";
const PLAYLIST_RECT: &str = "playlist_rect";
const MINI_RECT: &str = "mini_rect";

/// What the window shows around the picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Interface {
    /// The title row and the control bar of two rows.
    #[default]
    Full,
    /// The control bar; the title row comes over the picture's top while
    /// the pointer is there.
    NoTitle,
    /// The control bar in one row, the title row as without it.
    Compact,
    /// Only the picture; the title row and the control bar come over its
    /// top and bottom while the pointer is there.
    Bare,
}

impl Interface {
    /// Those that can be chosen in the settings.
    pub const ALL: [Interface; 4] = [
        Interface::Full,
        Interface::NoTitle,
        Interface::Compact,
        Interface::Bare,
    ];

    /// The stored name.
    pub fn name(self) -> &'static str {
        match self {
            Interface::Full => "full",
            Interface::NoTitle => "no_title",
            Interface::Compact => "compact",
            Interface::Bare => "bare",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|i| i.name() == name)
    }

    /// Full, without the title row, compact, only the picture (`8`).
    pub fn next(self) -> Self {
        match self {
            Interface::Full => Interface::NoTitle,
            Interface::NoTitle => Interface::Compact,
            Interface::Compact => Interface::Bare,
            Interface::Bare => Interface::Full,
        }
    }

    /// The title row is drawn above the picture.
    pub fn title_row(self) -> bool {
        self == Interface::Full
    }

    /// The title row comes over the picture's top while the pointer is there.
    pub fn title_over(self) -> bool {
        self != Interface::Full
    }

    pub fn label(self) -> &'static str {
        match self {
            Interface::Full => tr!("Full", "Полный"),
            Interface::NoTitle => tr!("Without the title row", "Без заголовка"),
            Interface::Compact => tr!("Compact", "Компактный"),
            Interface::Bare => tr!("Only the picture", "Только видео"),
        }
    }
}

/// Which media keys (of keyboards, headsets, remotes) the player takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MediaKeys {
    /// Also while another window is active, through Windows' media
    /// controls (`smtc.rs`), whose flyout shows the title.
    #[default]
    Always,
    /// Only while the player's window is active.
    Window,
    /// None: they go on to Windows and the other programs.
    Off,
}

impl MediaKeys {
    pub const ALL: [MediaKeys; 3] = [MediaKeys::Always, MediaKeys::Window, MediaKeys::Off];

    /// The stored name.
    pub fn name(self) -> &'static str {
        match self {
            MediaKeys::Always => "always",
            MediaKeys::Window => "window",
            MediaKeys::Off => "off",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.name() == name)
    }

    pub fn label(self) -> &'static str {
        match self {
            MediaKeys::Always => tr!("Always", "Всегда"),
            MediaKeys::Window => tr!("While the player is active", "Когда активно окно плеера"),
            MediaKeys::Off => tr!("Off", "Выключены"),
        }
    }
}

/// The format of a frame saved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FrameFormat {
    #[default]
    Png,
    Jpg,
}

impl FrameFormat {
    pub const ALL: [FrameFormat; 2] = [FrameFormat::Png, FrameFormat::Jpg];

    /// The stored name, the file's extension too (mpv writes the format
    /// the extension names).
    pub fn name(self) -> &'static str {
        match self {
            FrameFormat::Png => "png",
            FrameFormat::Jpg => "jpg",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.name() == name)
    }

    pub fn label(self) -> &'static str {
        match self {
            FrameFormat::Png => tr!("PNG, every pixel kept", "PNG, без потерь"),
            FrameFormat::Jpg => tr!("JPG, smaller", "JPG, меньше по размеру"),
        }
    }
}

/// What becomes of the window's size when a file is loaded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowOnOpen {
    #[default]
    Keep,
    /// Fitted to the picture, its black bars taken off (`Cmd::FitWindow`).
    Fit,
    /// 100 % of the video, made smaller to fit the screen (`1`).
    Video,
}

impl WindowOnOpen {
    pub const ALL: [WindowOnOpen; 3] = [WindowOnOpen::Keep, WindowOnOpen::Fit, WindowOnOpen::Video];

    /// The stored name.
    pub fn name(self) -> &'static str {
        match self {
            WindowOnOpen::Keep => "keep",
            WindowOnOpen::Fit => "fit",
            WindowOnOpen::Video => "video",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|w| w.name() == name)
    }

    pub fn label(self) -> &'static str {
        match self {
            WindowOnOpen::Keep => tr!("Keeps its size", "Не меняется"),
            WindowOnOpen::Fit => tr!("Fitted to the picture", "По изображению"),
            WindowOnOpen::Video => tr!("100 % of the video", "100 % размера видео"),
        }
    }
}

/// When the window stays over the other windows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OnTop {
    #[default]
    Never,
    Always,
    /// While a file plays (not paused, not stopped).
    Playing,
}

impl OnTop {
    pub const ALL: [OnTop; 3] = [OnTop::Never, OnTop::Always, OnTop::Playing];

    /// The stored name.
    pub fn name(self) -> &'static str {
        match self {
            OnTop::Never => "never",
            OnTop::Always => "always",
            OnTop::Playing => "playing",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|o| o.name() == name)
    }

    /// Never, always, while playing (`Ctrl+T`).
    pub fn next(self) -> Self {
        match self {
            OnTop::Never => OnTop::Always,
            OnTop::Always => OnTop::Playing,
            OnTop::Playing => OnTop::Never,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            OnTop::Never => tr!("Never", "Никогда"),
            OnTop::Always => tr!("Always", "Всегда"),
            OnTop::Playing => tr!("While playing", "Во время воспроизведения"),
        }
    }
}
const AUDIO_DEVICE: &str = "audio_device";
const AUDIO_CHANNELS: &str = "audio_channels";
const VOLUME_MAX: &str = "volume_max";
const NORMALIZE: &str = "normalize";
const EQ_ON: &str = "eq_on";
const EQ_GAINS: &str = "eq_gains";
const PASSTHROUGH: &str = "audio_passthrough";
const SUB_FONT: &str = "sub_font";
const SUB_SCALE: &str = "sub_scale";
const SUB_COLOR: &str = "sub_color";
const SUB_OUTLINE_COLOR: &str = "sub_outline_color";
const SUB_OUTLINE: &str = "sub_outline";
const SUB_POS: &str = "sub_pos";
const SUB_BOLD: &str = "sub_bold";
const SUB_SHADOW: &str = "sub_shadow";
const SUB_BOX: &str = "sub_box";
const SUB_PRESETS: &str = "sub_presets";
const SUB_ASS_OVERRIDE: &str = "sub_ass_override";
const SUB_MARGINS: &str = "sub_margins";
const VOICE_BOOST: &str = "voice_boost";
const UPMIX: &str = "upmix";
const NORMALIZE_STRENGTH: &str = "normalize_strength";
const VOICE_LEVEL: &str = "voice_level";
const LFE_CUT: &str = "lfe_cut";
const BASS_ONLY: &str = "bass_only";
const LFE_LEVEL: &str = "lfe_level";
const INFRASONIC: &str = "infrasonic_cut";
const INFRASONIC_HZ: &str = "infrasonic_hz";
const EQ_PRESETS: &str = "eq_presets";
const KEEP_ADJUST: &str = "keep_adjust";
const NAVIGATOR: &str = "navigator";
const COMPARE_MODE: &str = "compare_mode";
const INFO_OVERLAY: &str = "info_overlay";
const INFO_OVERLAY_TRANSPARENCY: &str = "info_overlay_transparency";
const INFO_OVERLAY_BRIEF: &str = "info_overlay_brief";
const ADJUST: &str = "adjust";
const OSD: &str = "osd";
const OSD_COLOR: &str = "osd_color";
const OSD_OUTLINE_COLOR: &str = "osd_outline_color";
const OSD_OUTLINE: &str = "osd_outline";
const OSD_SHADOW: &str = "osd_shadow";
const OSD_BOLD: &str = "osd_bold";
const OSD_BOX: &str = "osd_box";
const OSD_FONT: &str = "osd_font";
const OSD_FONT_FILE: &str = "osd_font_file";
const OSD_SCALE: &str = "osd_scale";
const OSD_DURATION: &str = "osd_duration";
const WINDOW_NORMAL: &str = "window_normal";
const RESUME_PLAYBACK: &str = "resume_playback";
const REMEMBER_TRACKS: &str = "remember_tracks";
const PREFER_LAST_TRACKS: &str = "prefer_last_tracks";
const STAY_IN_INCOMPLETE: &str = "stay_in_incomplete";
const LAST_AUDIO: &str = "last_audio";
const LAST_SUB: &str = "last_sub";
const LAST_SECOND_SUB: &str = "last_second_sub";
const RECENT: &str = "recent_files";
const BOOKMARKS: &str = "bookmarks";
const REMEMBER_RECENT: &str = "remember_recent";
const RESTORE_PLAYLIST: &str = "restore_playlist";

/// How many recent files are kept.
pub const RECENT_COUNT: usize = 30;

/// The longest seek step the settings accept, in seconds.
/// The shortest seek step, in whole seconds as the settings show it.
pub const MIN_STEP: f64 = 1.0;
pub const MAX_STEP: f64 = 3600.0;
/// The most transparent the fullscreen panels may be, in percent: beyond it
/// their text is lost on a light picture.
pub const MAX_TRANSPARENCY: f64 = 80.0;
/// The range of the OSD size, in percent.
pub const OSD_SCALE_RANGE: std::ops::RangeInclusive<f64> = 50.0..=200.0;
/// How long the OSD line stays on the screen, its fade included, in
/// seconds.
pub const OSD_DURATION_RANGE: std::ops::RangeInclusive<f64> = 0.5..=10.0;

/// Settings file that makes a copy portable: when it lies next to the exe
/// (even empty) and can be written, the settings are kept in it instead of
/// the user profile. The portable zip ships an empty one
/// (`PORTABLE_SETTINGS` in tools/make_release.py).
pub const PORTABLE_FILE: &str = "metalmpv.ron";

/// Where the settings of this run are kept.
#[derive(Debug)]
pub struct Location {
    /// The settings file, `None` if there is nowhere to keep it.
    pub file: Option<PathBuf>,
    /// `file` is [`PORTABLE_FILE`] next to the exe.
    pub portable: bool,
}

impl Location {
    /// Whether settings of an earlier run are there (a portable file starts
    /// empty). `NativeOptions::centered` is set only when there are none:
    /// eframe would otherwise re-centre a restored window.
    pub fn has_saved(&self) -> bool {
        self.file
            .as_ref()
            .is_some_and(|f| f.metadata().is_ok_and(|m| m.len() > 0))
    }
}

/// Where the settings are kept, decided once per run.
pub fn location() -> &'static Location {
    static LOCATION: OnceLock<Location> = OnceLock::new();
    LOCATION.get_or_init(|| {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|e| e.parent().map(Path::to_path_buf));
        match exe_dir.and_then(|d| portable_file_in(&d)) {
            Some(file) => Location {
                file: Some(file),
                portable: true,
            },
            None => Location {
                file: eframe::storage_dir(crate::APP_ID).map(|d| d.join("app.ron")),
                portable: false,
            },
        }
    })
}

/// [`PORTABLE_FILE`] in `dir` if it is there and can be written; a copy on
/// a read-only medium keeps its settings in the profile instead of losing
/// them.
fn portable_file_in(dir: &Path) -> Option<PathBuf> {
    let file = dir.join(PORTABLE_FILE);
    // Opening for appending checks the permission without changing the file.
    std::fs::OpenOptions::new().append(true).open(&file).ok()?;
    // The copy kept beside it (`keep_backup`): the folder must take a file
    // too.
    let probe = dir.join(format!(".metalmpv-{}.tmp", std::process::id()));
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .ok()?;
    let _ = std::fs::remove_file(&probe);
    Some(file)
}

/// Keeps a copy of the settings file beside it (`app.ron.bak`), or puts
/// the copy back when the file does not read. eframe writes the file over
/// the old one (`File::create`, then the text), so a write cut short — a
/// power cut, the process ended with the session — leaves it empty or
/// broken, and every setting, key, position and recent file would go.
/// Called before eframe reads it; the copy is the last run's end.
pub fn keep_backup(file: &Path) {
    let backup = file.with_extension("ron.bak");
    let text = std::fs::read(file)
        .ok()
        .map(|b| String::from_utf8_lossy(&b).into_owned());
    match text {
        // Nothing yet (a first run, or a portable copy's empty file).
        None => return,
        Some(text) if text.trim().is_empty() && !backup.exists() => return,
        Some(text) if reads(&text) => {
            if let Err(e) = write_replacing(&backup, text.as_bytes()) {
                log::warn!("cannot keep a copy of the settings: {e}");
            }
            return;
        }
        Some(_) => {}
    }
    match std::fs::read(&backup) {
        Ok(copy) if reads(&String::from_utf8_lossy(&copy)) => {
            log::warn!("the settings file does not read; its copy is put back");
            if let Err(e) = write_replacing(file, &copy) {
                log::warn!("cannot put the settings' copy back: {e}");
            }
        }
        _ => log::warn!("the settings file does not read, and there is no copy of it"),
    }
}

/// Whether `text` is a settings file as eframe writes it.
fn reads(text: &str) -> bool {
    ron::from_str::<std::collections::HashMap<String, String>>(text).is_ok()
}

/// Writes `bytes` beside `file` and renames that over it: a write cut
/// short leaves `file` as it was.
fn write_replacing(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let part = file.with_extension("part");
    std::fs::write(&part, bytes)?;
    std::fs::rename(&part, file)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// Interface language, or the one of Windows.
    pub language: LangChoice,
    /// Ask GitHub for a newer release at start-up (off unless enabled).
    pub check_updates: bool,
    /// Unix seconds of the last update check that got an answer.
    pub last_update_check: u64,
    /// 0 to 200 (`audio::MAX_VOLUME`), at most `volume_max`.
    pub volume: f64,
    pub mute: bool,
    /// The step of Left and Right, in seconds (keyframe seek).
    pub seek_short: f64,
    /// The step of Ctrl+Left and Ctrl+Right, in seconds (keyframe seek).
    pub seek_long: f64,
    /// Hardware decoding (`hwdec=auto-safe`), else software.
    pub hwdec: bool,
    /// The scalers (`quality.rs`).
    pub scaling: crate::quality::Scaling,
    /// The user's shader files, in the order mpv runs them. Not a setting,
    /// so Reset keeps them.
    pub shaders: Vec<PathBuf>,
    /// The shaders are used.
    pub shaders_on: bool,
    /// Smooth motion: frames to the screen's beat, blended between them.
    pub smooth_motion: bool,
    /// The colours converted to the monitor's ICC profile (`quality.rs`).
    pub icc_profile: bool,
    /// Opening one file lists the media files of its folder.
    pub fill_playlist: bool,
    /// ... only for a sound file, and only with the folder's sound files.
    pub fill_audio_only: bool,
    /// The pictures of an M3U list's channels are fetched (`logos.rs`).
    pub channel_logos: bool,
    pub playlist_visible: bool,
    /// The tracks window shows the sound and the subtitles side by side,
    /// else as tabs.
    pub tracks_wide: bool,
    /// An IPTV list's entries are shown under their groups.
    pub playlist_groups: bool,
    /// A line under each playlist entry shows how far it was watched.
    pub playlist_progress: bool,
    /// The playlist is in a window of its own (`dock.rs`).
    pub playlist_detached: bool,
    /// That window's visible rectangle in pixels (left, top, right,
    /// bottom), once it was open.
    pub playlist_rect: Option<[i32; 4]>,
    /// The mini player's window rectangle in pixels, once it was shown;
    /// not a setting, Reset keeps it.
    pub mini_rect: Option<[i32; 4]>,
    /// Marks at the chapters' starts on the seek bar.
    pub chapter_marks: bool,
    /// Frames over the seek bar under the pointer (`thumbs.rs`).
    pub seek_preview: bool,
    /// What the time in the control bar shows (a click changes it).
    pub time_mode: TimeMode,
    /// How transparent the panels over the picture in fullscreen are, in
    /// percent (0 to [`MAX_TRANSPARENCY`]).
    pub fullscreen_transparency: f64,
    /// A strip with the file's name at the top in fullscreen.
    pub fullscreen_title: bool,
    /// The window, being moved, is drawn to the screen's centre lines.
    pub snap_to_centre: bool,
    /// Each start opens a window of its own instead of handing its files
    /// to the one open (`instance.rs`; read by `several_copies` at start).
    pub several_copies: bool,
    /// What plays after the end of a file (`R`, the playlist's button).
    pub repeat: Repeat,
    /// When the window stays over the other windows (`Ctrl+T`).
    pub on_top: OnTop,
    /// The window's size when a file is loaded.
    pub window_on_open: WindowOnOpen,
    /// Where frames are saved; `None`: Pictures\MetalMPV.
    pub frames_folder: Option<PathBuf>,
    pub frames_format: FrameFormat,
    /// How the video map is laid out (`video_map.rs`).
    pub video_map: crate::video_map::Layout,
    /// The video map is also put on the clipboard.
    pub video_map_copy: bool,
    /// How an A-B stretch was encoded last (`clip.rs`); not a setting of
    /// the window, Reset keeps it.
    pub clip: crate::clip::Encode,
    /// What the window shows around the picture (`8`; only the picture, `7`).
    pub interface: Interface,
    /// Which media keys the player takes.
    pub media_keys: MediaKeys,
    /// The keys, as changed on the Keys page (`keymap.rs`).
    pub keys: Keymap,
    /// The interface's grounds and text.
    pub theme: Theme,
    /// The interface's accent colour and the icon's screen.
    pub accent: Accent,
    /// The output device as mpv names it; empty for Windows' default.
    pub audio_device: String,
    pub audio_channels: Channels,
    /// The volume's ceiling in percent (one of [`audio::BOOSTS`]).
    pub volume_max: f64,
    /// The volume evened out (`audio::NORMALIZE_FILTER`).
    pub normalize: bool,
    /// Speech made clearer (`audio::voice_filter`).
    pub voice_boost: bool,
    /// Stereo spread over 5.1 (`audio::Upmix`), where the output can have
    /// more than two channels, with the subwoofer's cut and mode.
    pub upmix: bool,
    /// How strongly the normalization works.
    pub normalize_strength: audio::Normalize,
    /// How much clearer speech raises the voice, in dB.
    pub voice_db: i64,
    pub upmix_lfe: audio::Upmix,
    /// The subwoofer's level and the cut of the deepest bass.
    pub subwoofer: audio::Subwoofer,
    /// The equalizer's gains the user saved; not a setting, Reset keeps
    /// them.
    pub eq_presets: Vec<audio::OwnEq>,
    /// The ten-band equalizer (the Video panel's Sound tab).
    pub equalizer: audio::Equalizer,
    /// Compressed sound sent to a receiver as it is.
    pub passthrough: Passthrough,
    /// How subtitles look (`sub_style.rs`).
    pub sub: SubStyle,
    /// The subtitles' looks the user saved; not a setting, Reset keeps
    /// them.
    pub sub_presets: Vec<sub_style::Own>,
    /// The subtitles' style applies to ASS ones too (`sub-ass-override`).
    pub sub_ass_override: bool,
    /// Subtitles go in the black bars where there are any.
    pub sub_margins: bool,
    /// The sound's and the subtitles' languages and which subtitles a new
    /// file starts with; the subtitle files loaded with it.
    pub track_prefs: crate::tracks::TrackPrefs,
    /// The picture's adjustments are kept between runs, as `adjust`.
    pub keep_adjust: bool,
    pub adjust: crate::adjust::Adjust,
    /// The navigator over the picture's corner while it is zoomed in.
    pub navigator: bool,
    /// How two videos compared are shown (`compare.rs`).
    pub compare_mode: crate::compare::Mode,
    /// The information's chips over the picture's corner (`Ctrl+I`).
    pub info_overlay: bool,
    /// How transparent their ground is, in percent (0 to 100: the text
    /// alone, with its shadow).
    pub info_overlay_transparency: f64,
    /// Only the main chips, in one row (`info::brief_chips_in`).
    pub info_overlay_brief: bool,
    /// The OSD line is shown; off, only the line of a stop where the data
    /// ran out is.
    pub osd: bool,
    /// How the OSD line looks.
    pub osd_style: OsdStyle,
    /// The font family of the OSD line, empty for the interface's.
    pub osd_font: String,
    /// The file and the face number of `osd_font`.
    pub osd_font_file: Option<(PathBuf, u32)>,
    /// The size of the OSD line, in percent.
    pub osd_scale: f64,
    /// Seconds the OSD line stays on the screen, its fade included.
    pub osd_duration: f64,
    /// The window's restored rectangle in pixels (left, top, right,
    /// bottom) while it is maximized: eframe saves the maximized size.
    pub window_normal: Option<[i32; 4]>,
    /// A file opened again goes on from where it was left (`resume.rs`).
    pub resume_playback: bool,
    /// A file opened again plays the audio and subtitles it played.
    pub remember_tracks: bool,
    /// A file opened for the first time plays the tracks most like the
    /// last chosen by hand (`tracks::most_like`).
    pub prefer_last_tracks: bool,
    /// Where the data of an incomplete file ends, playback stops there,
    /// paused; off, the file ends and the next one plays.
    pub stay_in_incomplete: bool,
    /// The audio track and the subtitles last chosen by hand (subtitles:
    /// `Some(None)` for none). Not settings, so Reset keeps them.
    pub last_audio: Option<Likeness>,
    pub last_sub: Option<Option<Likeness>>,
    /// The second subtitles last chosen by hand (`None`: none).
    pub last_second_sub: Option<Likeness>,
    /// The start screen lists the files played last ([`Self::recent`]);
    /// off, none are kept.
    pub remember_recent: bool,
    /// The playlist is kept between runs (`session.rs`) and comes back at
    /// a start without files, its entry current, nothing played.
    pub restore_playlist: bool,
    /// The files played last, the latest first (the start screen). Not a
    /// setting, so Reset keeps them; Forget all clears them.
    pub recent: Vec<PathBuf>,
    /// The bookmarks, the latest first (`bookmarks.rs`). Not a setting,
    /// so Reset keeps them.
    pub bookmarks: Vec<crate::bookmarks::Bookmark>,
}

/// The default settings, made once: views that compare with them each
/// frame (the panel's Reset all) need not build them, keys and all.
pub fn defaults() -> &'static Settings {
    static DEFAULTS: std::sync::LazyLock<Settings> = std::sync::LazyLock::new(Settings::default);
    &DEFAULTS
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: LangChoice::System,
            check_updates: false,
            last_update_check: 0,
            volume: 100.0,
            mute: false,
            seek_short: 10.0,
            seek_long: 60.0,
            hwdec: true,
            scaling: crate::quality::Scaling::Standard,
            shaders: Vec::new(),
            shaders_on: true,
            smooth_motion: false,
            icc_profile: true,
            fill_playlist: false,
            fill_audio_only: false,
            channel_logos: true,
            playlist_visible: false,
            tracks_wide: false,
            playlist_groups: true,
            playlist_progress: true,
            playlist_detached: false,
            playlist_rect: None,
            mini_rect: None,
            chapter_marks: true,
            seek_preview: true,
            time_mode: TimeMode::Both,
            fullscreen_transparency: 12.0,
            fullscreen_title: true,
            snap_to_centre: true,
            several_copies: false,
            repeat: Repeat::Off,
            on_top: OnTop::Never,
            window_on_open: WindowOnOpen::Keep,
            frames_folder: None,
            frames_format: FrameFormat::Png,
            video_map: crate::video_map::Layout::default(),
            video_map_copy: true,
            clip: crate::clip::Encode::default(),
            interface: Interface::Full,
            media_keys: MediaKeys::Always,
            keys: Keymap::default(),
            theme: Theme::Graphite,
            accent: Accent::Theme,
            audio_device: String::new(),
            audio_channels: Channels::Auto,
            volume_max: 100.0,
            normalize: false,
            voice_boost: false,
            upmix: false,
            normalize_strength: audio::Normalize::Medium,
            voice_db: audio::VOICE_DEFAULT,
            upmix_lfe: audio::Upmix::default(),
            subwoofer: audio::Subwoofer::default(),
            eq_presets: Vec::new(),
            equalizer: audio::Equalizer::default(),
            passthrough: Passthrough::Off,
            sub: SubStyle::default(),
            sub_presets: Vec::new(),
            sub_ass_override: false,
            sub_margins: true,
            track_prefs: crate::tracks::TrackPrefs::default(),
            keep_adjust: false,
            navigator: true,
            compare_mode: crate::compare::Mode::Split,
            info_overlay: false,
            info_overlay_transparency: 40.0,
            info_overlay_brief: false,
            adjust: crate::adjust::Adjust::default(),
            osd: true,
            osd_style: OsdStyle::default(),
            osd_font: String::new(),
            osd_font_file: None,
            osd_scale: 100.0,
            osd_duration: 2.0,
            window_normal: None,
            resume_playback: true,
            remember_tracks: true,
            prefer_last_tracks: true,
            stay_in_incomplete: true,
            last_audio: None,
            last_sub: None,
            last_second_sub: None,
            remember_recent: true,
            restore_playlist: true,
            recent: Vec::new(),
            bookmarks: Vec::new(),
        }
    }
}

/// A rectangle written as `left,top,right,bottom`, not empty.
fn rect(text: &str) -> Option<[i32; 4]> {
    let n: Vec<i32> = text
        .split(',')
        .filter_map(|x| x.trim().parse().ok())
        .collect();
    <[i32; 4]>::try_from(n)
        .ok()
        .filter(|r| r[2] > r[0] && r[3] > r[1])
}

impl Settings {
    /// Where frames are saved: the folder chosen, else Pictures\MetalMPV.
    pub fn frames_dir(&self) -> Option<PathBuf> {
        match &self.frames_folder {
            Some(folder) => Some(folder.clone()),
            None => Some(crate::win::pictures_dir()?.join(crate::APP_NAME)),
        }
    }

    /// What the player starts with.
    pub fn audio_setup(&self) -> audio::Setup {
        audio::Setup {
            volume: self.volume,
            mute: self.mute,
            volume_max: self.volume_max,
            channels: self.audio_channels,
            normalize: self.normalize.then_some(self.normalize_strength),
            equalizer: self.equalizer.clone(),
            passthrough: self.passthrough,
        }
    }

    /// Read settings; missing or unknown values keep their defaults.
    pub fn load(storage: &dyn eframe::Storage) -> Self {
        let d = Self::default();
        let get = |key| storage.get_string(key);
        let flag = |key, default| match get(key).as_deref() {
            Some("true") => true,
            Some("false") => false,
            _ => default,
        };
        let number = |key, range: std::ops::RangeInclusive<f64>, default| {
            get(key)
                .and_then(|v| v.parse::<f64>().ok())
                .filter(|v| range.contains(v))
                .unwrap_or(default)
        };
        // The OSD's family and its file go together: one without the other
        // is the default.
        let osd_font = get(OSD_FONT).filter(|f| !f.is_empty()).and_then(|name| {
            let file = get(OSD_FONT_FILE)?;
            let (index, path) = file.split_once('|')?;
            Some((name, (PathBuf::from(path), index.parse().ok()?)))
        });
        Self {
            language: get(LANGUAGE)
                .as_deref()
                .map_or(d.language, LangChoice::from_name),
            check_updates: flag(CHECK_UPDATES, d.check_updates),
            last_update_check: get(LAST_UPDATE_CHECK)
                .and_then(|v| v.parse().ok())
                .unwrap_or(d.last_update_check),
            volume: number(VOLUME, 0.0..=audio::MAX_VOLUME, d.volume),
            mute: flag(MUTE, d.mute),
            seek_short: number(SEEK_SHORT, MIN_STEP..=MAX_STEP, d.seek_short),
            seek_long: number(SEEK_LONG, MIN_STEP..=MAX_STEP, d.seek_long),
            hwdec: flag(HWDEC, d.hwdec),
            scaling: get(SCALING)
                .and_then(|v| crate::quality::Scaling::from_name(&v))
                .unwrap_or(d.scaling),
            shaders: get(SHADERS)
                .map(|v| {
                    v.lines()
                        .filter(|l| !l.trim().is_empty())
                        .map(PathBuf::from)
                        .collect()
                })
                .unwrap_or_default(),
            shaders_on: flag(SHADERS_ON, d.shaders_on),
            smooth_motion: flag(SMOOTH_MOTION, d.smooth_motion),
            icc_profile: flag(ICC_PROFILE, d.icc_profile),
            fill_playlist: flag(FILL_PLAYLIST, d.fill_playlist),
            fill_audio_only: flag(FILL_AUDIO_ONLY, d.fill_audio_only),
            channel_logos: flag(CHANNEL_LOGOS, d.channel_logos),
            playlist_visible: flag(PLAYLIST_VISIBLE, d.playlist_visible),
            tracks_wide: flag(TRACKS_WIDE, d.tracks_wide),
            playlist_groups: flag(PLAYLIST_GROUPS, d.playlist_groups),
            playlist_progress: flag(PLAYLIST_PROGRESS, d.playlist_progress),
            playlist_detached: flag(PLAYLIST_DETACHED, d.playlist_detached),
            playlist_rect: get(PLAYLIST_RECT).and_then(|v| rect(&v)),
            mini_rect: get(MINI_RECT).and_then(|v| rect(&v)),
            chapter_marks: flag(CHAPTER_MARKS, d.chapter_marks),
            seek_preview: flag(SEEK_PREVIEW, d.seek_preview),
            time_mode: get(TIME_DISPLAY)
                .as_deref()
                .and_then(TimeMode::from_name)
                .unwrap_or(d.time_mode),
            fullscreen_transparency: number(
                FULLSCREEN_TRANSPARENCY,
                0.0..=MAX_TRANSPARENCY,
                d.fullscreen_transparency,
            ),
            fullscreen_title: flag(FULLSCREEN_TITLE, d.fullscreen_title),
            snap_to_centre: flag(SNAP_TO_CENTRE, d.snap_to_centre),
            several_copies: flag(SEVERAL_COPIES, d.several_copies),
            repeat: get(REPEAT)
                .as_deref()
                .and_then(Repeat::from_name)
                .unwrap_or(d.repeat),
            on_top: get(ON_TOP)
                .as_deref()
                .and_then(OnTop::from_name)
                .unwrap_or(d.on_top),
            window_on_open: get(WINDOW_ON_OPEN)
                .as_deref()
                .and_then(WindowOnOpen::from_name)
                .unwrap_or(d.window_on_open),
            frames_folder: get(FRAMES_FOLDER)
                .filter(|f| !f.is_empty())
                .map(PathBuf::from),
            frames_format: get(FRAMES_FORMAT)
                .as_deref()
                .and_then(FrameFormat::from_name)
                .unwrap_or(d.frames_format),
            video_map: get(VIDEO_MAP)
                .as_deref()
                .map_or(d.video_map, crate::video_map::Layout::from_text),
            video_map_copy: flag(VIDEO_MAP_COPY, d.video_map_copy),
            clip: get(CLIP)
                .as_deref()
                .map_or(d.clip, crate::clip::Encode::from_text),
            interface: get(INTERFACE)
                .as_deref()
                .and_then(Interface::from_name)
                .unwrap_or(d.interface),
            media_keys: get(MEDIA_KEYS)
                .as_deref()
                .and_then(MediaKeys::from_name)
                .unwrap_or(d.media_keys),
            keys: get(KEYS).as_deref().map_or(d.keys, Keymap::from_setting),
            theme: get(THEME)
                .as_deref()
                .and_then(Theme::from_name)
                .unwrap_or(d.theme),
            accent: match get(ACCENT).as_deref().and_then(Accent::from_name) {
                // Written before the themes had accents of their own, when
                // blue in graphite were both the defaults: the theme's own,
                // which is the same blue there.
                Some(Accent::Blue) if get(THEME).as_deref().is_none_or(|t| t == "graphite") => {
                    Accent::Theme
                }
                accent => accent.unwrap_or(d.accent),
            },
            audio_device: get(AUDIO_DEVICE).unwrap_or_default(),
            audio_channels: get(AUDIO_CHANNELS)
                .as_deref()
                .and_then(Channels::from_name)
                .unwrap_or(d.audio_channels),
            volume_max: get(VOLUME_MAX)
                .and_then(|v| v.parse::<f64>().ok())
                .filter(|v| audio::BOOSTS.contains(v))
                .unwrap_or(d.volume_max),
            normalize: flag(NORMALIZE, d.normalize),
            voice_boost: flag(VOICE_BOOST, d.voice_boost),
            upmix: flag(UPMIX, d.upmix),
            normalize_strength: get(NORMALIZE_STRENGTH)
                .as_deref()
                .and_then(audio::Normalize::from_name)
                .unwrap_or(d.normalize_strength),
            voice_db: number(
                VOICE_LEVEL,
                {
                    let r = audio::VOICE_RANGE;
                    *r.start() as f64..=*r.end() as f64
                },
                d.voice_db as f64,
            )
            .round() as i64,
            upmix_lfe: audio::Upmix {
                lfe_cut: number(
                    LFE_CUT,
                    {
                        let r = audio::LFE_CUT_RANGE;
                        *r.start() as f64..=*r.end() as f64
                    },
                    d.upmix_lfe.lfe_cut as f64,
                )
                .round() as i64,
                bass_only: flag(BASS_ONLY, d.upmix_lfe.bass_only),
            },
            subwoofer: audio::Subwoofer {
                level: number(
                    LFE_LEVEL,
                    {
                        let r = audio::LFE_LEVEL_RANGE;
                        *r.start() as f64..=*r.end() as f64
                    },
                    d.subwoofer.level as f64,
                )
                .round() as i64,
                infrasonic: flag(INFRASONIC, d.subwoofer.infrasonic),
                infrasonic_hz: number(
                    INFRASONIC_HZ,
                    {
                        let r = audio::INFRASONIC_RANGE;
                        *r.start() as f64..=*r.end() as f64
                    },
                    d.subwoofer.infrasonic_hz as f64,
                )
                .round() as i64,
            },
            eq_presets: get(EQ_PRESETS)
                .map(|v| audio::OwnEq::from_text(&v))
                .unwrap_or_default(),
            equalizer: audio::Equalizer {
                on: flag(EQ_ON, d.equalizer.on),
                gains: get(EQ_GAINS)
                    .and_then(|v| {
                        let gains: Vec<i64> = v
                            .split(',')
                            .filter_map(|g| g.trim().parse().ok())
                            .filter(|g: &i64| (-audio::EQ_RANGE..=audio::EQ_RANGE).contains(g))
                            .collect();
                        <[i64; 10]>::try_from(gains).ok()
                    })
                    .unwrap_or(d.equalizer.gains),
            },
            passthrough: get(PASSTHROUGH)
                .as_deref()
                .and_then(Passthrough::from_name)
                .unwrap_or(d.passthrough),
            sub: SubStyle {
                font: get(SUB_FONT).unwrap_or_default(),
                scale: number(SUB_SCALE, sub_style::SCALE_RANGE, d.sub.scale),
                color: get(SUB_COLOR)
                    .as_deref()
                    .and_then(sub_style::parse_hex)
                    .unwrap_or(d.sub.color),
                outline_color: get(SUB_OUTLINE_COLOR)
                    .as_deref()
                    .and_then(sub_style::parse_hex)
                    .unwrap_or(d.sub.outline_color),
                outline: number(SUB_OUTLINE, sub_style::OUTLINE_RANGE, d.sub.outline),
                pos: number(SUB_POS, sub_style::POS_RANGE, d.sub.pos),
                bold: flag(SUB_BOLD, d.sub.bold),
                shadow: number(SUB_SHADOW, sub_style::SHADOW_RANGE, d.sub.shadow),
                boxed: flag(SUB_BOX, d.sub.boxed),
            },
            sub_presets: get(SUB_PRESETS)
                .map(|v| sub_style::Own::from_text(&v))
                .unwrap_or_default(),
            sub_ass_override: flag(SUB_ASS_OVERRIDE, d.sub_ass_override),
            sub_margins: flag(SUB_MARGINS, d.sub_margins),
            track_prefs: crate::tracks::TrackPrefs {
                audio: get(AUDIO_LANGUAGES)
                    .as_deref()
                    .map(crate::tracks::TrackPrefs::languages_from)
                    .unwrap_or_default(),
                sub_mode: get(SUB_MODE)
                    .as_deref()
                    .and_then(crate::tracks::SubMode::from_name)
                    .unwrap_or_default(),
                subs: get(SUB_LANGUAGES)
                    .as_deref()
                    .map(crate::tracks::TrackPrefs::languages_from)
                    .unwrap_or_default(),
                sub_auto: get(SUB_AUTO)
                    .as_deref()
                    .and_then(crate::tracks::AutoLoad::from_name)
                    .unwrap_or(d.track_prefs.sub_auto),
                audio_auto: get(AUDIO_AUTO)
                    .as_deref()
                    .and_then(crate::tracks::AutoLoad::from_name)
                    .unwrap_or(d.track_prefs.audio_auto),
            },
            keep_adjust: flag(KEEP_ADJUST, d.keep_adjust),
            navigator: flag(NAVIGATOR, d.navigator),
            compare_mode: get(COMPARE_MODE)
                .as_deref()
                .and_then(crate::compare::Mode::from_name)
                .unwrap_or(d.compare_mode),
            info_overlay: flag(INFO_OVERLAY, d.info_overlay),
            info_overlay_transparency: number(
                INFO_OVERLAY_TRANSPARENCY,
                0.0..=100.0,
                d.info_overlay_transparency,
            ),
            info_overlay_brief: flag(INFO_OVERLAY_BRIEF, d.info_overlay_brief),
            adjust: get(ADJUST)
                .filter(|_| flag(KEEP_ADJUST, d.keep_adjust))
                .map(|v| crate::adjust::Adjust::from_text(&v))
                .unwrap_or_default(),
            osd: flag(OSD, d.osd),
            osd_style: OsdStyle {
                color: get(OSD_COLOR)
                    .as_deref()
                    .and_then(sub_style::parse_hex)
                    .unwrap_or(d.osd_style.color),
                outline_color: get(OSD_OUTLINE_COLOR)
                    .as_deref()
                    .and_then(sub_style::parse_hex)
                    .unwrap_or(d.osd_style.outline_color),
                outline: number(OSD_OUTLINE, osd::OUTLINE_RANGE, d.osd_style.outline),
                shadow: number(OSD_SHADOW, osd::SHADOW_RANGE, d.osd_style.shadow),
                bold: flag(OSD_BOLD, d.osd_style.bold),
                boxed: flag(OSD_BOX, d.osd_style.boxed),
            },
            osd_font: osd_font
                .as_ref()
                .map(|(name, _)| name.clone())
                .unwrap_or_default(),
            osd_font_file: osd_font.map(|(_, file)| file),
            osd_scale: number(OSD_SCALE, OSD_SCALE_RANGE, d.osd_scale),
            osd_duration: number(OSD_DURATION, OSD_DURATION_RANGE, d.osd_duration),
            window_normal: get(WINDOW_NORMAL).and_then(|v| rect(&v)),
            resume_playback: flag(RESUME_PLAYBACK, d.resume_playback),
            remember_tracks: flag(REMEMBER_TRACKS, d.remember_tracks),
            prefer_last_tracks: flag(PREFER_LAST_TRACKS, d.prefer_last_tracks),
            stay_in_incomplete: flag(STAY_IN_INCOMPLETE, d.stay_in_incomplete),
            last_audio: get(LAST_AUDIO).as_deref().and_then(Likeness::parse),
            last_sub: get(LAST_SUB).and_then(|v| match v.as_str() {
                "off" => Some(None),
                v => Likeness::parse(v).map(Some),
            }),
            last_second_sub: get(LAST_SECOND_SUB).as_deref().and_then(Likeness::parse),
            remember_recent: flag(REMEMBER_RECENT, d.remember_recent),
            restore_playlist: flag(RESTORE_PLAYLIST, d.restore_playlist),
            recent: get(RECENT)
                .map(|v| {
                    v.lines()
                        .filter(|l| !l.trim().is_empty())
                        .take(RECENT_COUNT)
                        .map(PathBuf::from)
                        .collect()
                })
                .unwrap_or_default(),
            bookmarks: get(BOOKMARKS)
                .map(|v| crate::bookmarks::from_text(&v))
                .unwrap_or_default(),
        }
    }

    /// `path` played: first in the recent files, if they are kept.
    pub fn played(&mut self, path: &Path) {
        if !self.remember_recent {
            return;
        }
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_path_buf());
        self.recent.truncate(RECENT_COUNT);
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        storage.set_string(LANGUAGE, self.language.name().into());
        storage.set_string(CHECK_UPDATES, self.check_updates.to_string());
        storage.set_string(LAST_UPDATE_CHECK, self.last_update_check.to_string());
        storage.set_string(VOLUME, format!("{:.0}", self.volume));
        storage.set_string(MUTE, self.mute.to_string());
        storage.set_string(SEEK_SHORT, self.seek_short.to_string());
        storage.set_string(SEEK_LONG, self.seek_long.to_string());
        storage.set_string(HWDEC, self.hwdec.to_string());
        storage.set_string(SCALING, self.scaling.name().into());
        let shaders: Vec<String> = self
            .shaders
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        storage.set_string(SHADERS, shaders.join("\n"));
        storage.set_string(SHADERS_ON, self.shaders_on.to_string());
        storage.set_string(SMOOTH_MOTION, self.smooth_motion.to_string());
        storage.set_string(ICC_PROFILE, self.icc_profile.to_string());
        storage.set_string(FILL_PLAYLIST, self.fill_playlist.to_string());
        storage.set_string(FILL_AUDIO_ONLY, self.fill_audio_only.to_string());
        storage.set_string(CHANNEL_LOGOS, self.channel_logos.to_string());
        storage.set_string(PLAYLIST_VISIBLE, self.playlist_visible.to_string());
        storage.set_string(TRACKS_WIDE, self.tracks_wide.to_string());
        storage.set_string(PLAYLIST_GROUPS, self.playlist_groups.to_string());
        storage.set_string(PLAYLIST_PROGRESS, self.playlist_progress.to_string());
        storage.set_string(PLAYLIST_DETACHED, self.playlist_detached.to_string());
        match self.playlist_rect {
            Some(r) => storage.set_string(
                PLAYLIST_RECT,
                format!("{},{},{},{}", r[0], r[1], r[2], r[3]),
            ),
            None => storage.remove_string(PLAYLIST_RECT),
        }
        match self.mini_rect {
            Some(r) => {
                storage.set_string(MINI_RECT, format!("{},{},{},{}", r[0], r[1], r[2], r[3]))
            }
            None => storage.remove_string(MINI_RECT),
        }
        storage.set_string(CHAPTER_MARKS, self.chapter_marks.to_string());
        storage.set_string(SEEK_PREVIEW, self.seek_preview.to_string());
        storage.set_string(TIME_DISPLAY, self.time_mode.name().into());
        storage.set_string(
            FULLSCREEN_TRANSPARENCY,
            format!("{:.0}", self.fullscreen_transparency),
        );
        storage.set_string(FULLSCREEN_TITLE, self.fullscreen_title.to_string());
        for key in DROPPED {
            storage.remove_string(key);
        }
        storage.set_string(SNAP_TO_CENTRE, self.snap_to_centre.to_string());
        storage.set_string(SEVERAL_COPIES, self.several_copies.to_string());
        storage.set_string(REPEAT, self.repeat.name().into());
        storage.set_string(ON_TOP, self.on_top.name().into());
        storage.set_string(WINDOW_ON_OPEN, self.window_on_open.name().into());
        storage.set_string(
            FRAMES_FOLDER,
            self.frames_folder
                .as_ref()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or_default(),
        );
        storage.set_string(FRAMES_FORMAT, self.frames_format.name().into());
        storage.set_string(VIDEO_MAP, self.video_map.to_text());
        storage.set_string(VIDEO_MAP_COPY, self.video_map_copy.to_string());
        storage.set_string(CLIP, self.clip.to_text());
        storage.set_string(INTERFACE, self.interface.name().into());
        storage.set_string(MEDIA_KEYS, self.media_keys.name().into());
        let prefs = &self.track_prefs;
        storage.set_string(AUDIO_LANGUAGES, prefs.audio.join(","));
        storage.set_string(SUB_MODE, prefs.sub_mode.name().into());
        storage.set_string(SUB_LANGUAGES, prefs.subs.join(","));
        storage.set_string(SUB_AUTO, prefs.sub_auto.name().into());
        storage.set_string(AUDIO_AUTO, prefs.audio_auto.name().into());
        storage.set_string(KEYS, self.keys.to_setting());
        storage.set_string(THEME, self.theme.name().to_owned());
        storage.set_string(ACCENT, self.accent.name());
        storage.set_string(AUDIO_DEVICE, self.audio_device.clone());
        storage.set_string(AUDIO_CHANNELS, self.audio_channels.name().into());
        storage.set_string(VOLUME_MAX, format!("{:.0}", self.volume_max));
        storage.set_string(NORMALIZE, self.normalize.to_string());
        storage.set_string(VOICE_BOOST, self.voice_boost.to_string());
        storage.set_string(UPMIX, self.upmix.to_string());
        storage.set_string(NORMALIZE_STRENGTH, self.normalize_strength.name().into());
        storage.set_string(VOICE_LEVEL, self.voice_db.to_string());
        storage.set_string(LFE_CUT, self.upmix_lfe.lfe_cut.to_string());
        storage.set_string(BASS_ONLY, self.upmix_lfe.bass_only.to_string());
        storage.set_string(LFE_LEVEL, self.subwoofer.level.to_string());
        storage.set_string(INFRASONIC, self.subwoofer.infrasonic.to_string());
        storage.set_string(INFRASONIC_HZ, self.subwoofer.infrasonic_hz.to_string());
        storage.set_string(EQ_PRESETS, audio::OwnEq::to_text(&self.eq_presets));
        storage.set_string(SUB_ASS_OVERRIDE, self.sub_ass_override.to_string());
        storage.set_string(SUB_MARGINS, self.sub_margins.to_string());
        storage.set_string(KEEP_ADJUST, self.keep_adjust.to_string());
        storage.set_string(NAVIGATOR, self.navigator.to_string());
        storage.set_string(COMPARE_MODE, self.compare_mode.name().into());
        storage.set_string(INFO_OVERLAY, self.info_overlay.to_string());
        storage.set_string(
            INFO_OVERLAY_TRANSPARENCY,
            format!("{:.0}", self.info_overlay_transparency),
        );
        storage.set_string(INFO_OVERLAY_BRIEF, self.info_overlay_brief.to_string());
        let adjust = if self.keep_adjust {
            self.adjust.to_text()
        } else {
            String::new()
        };
        storage.set_string(ADJUST, adjust);
        storage.set_string(EQ_ON, self.equalizer.on.to_string());
        let gains: Vec<String> = self.equalizer.gains.iter().map(i64::to_string).collect();
        storage.set_string(EQ_GAINS, gains.join(","));
        storage.set_string(PASSTHROUGH, self.passthrough.name().into());
        storage.set_string(SUB_FONT, self.sub.font.clone());
        storage.set_string(SUB_SCALE, format!("{:.0}", self.sub.scale));
        storage.set_string(SUB_COLOR, sub_style::hex(self.sub.color));
        storage.set_string(SUB_OUTLINE_COLOR, sub_style::hex(self.sub.outline_color));
        storage.set_string(SUB_OUTLINE, format!("{:.2}", self.sub.outline));
        storage.set_string(SUB_POS, format!("{:.0}", self.sub.pos));
        storage.set_string(SUB_BOLD, self.sub.bold.to_string());
        storage.set_string(SUB_SHADOW, format!("{:.2}", self.sub.shadow));
        storage.set_string(SUB_BOX, self.sub.boxed.to_string());
        storage.set_string(SUB_PRESETS, sub_style::Own::to_text(&self.sub_presets));
        match &self.osd_font_file {
            Some((path, index)) if !self.osd_font.is_empty() => {
                storage.set_string(OSD_FONT, self.osd_font.clone());
                storage.set_string(OSD_FONT_FILE, format!("{index}|{}", path.display()));
            }
            _ => {
                storage.remove_string(OSD_FONT);
                storage.remove_string(OSD_FONT_FILE);
            }
        }
        storage.set_string(OSD, self.osd.to_string());
        let look = &self.osd_style;
        storage.set_string(OSD_COLOR, sub_style::hex(look.color));
        storage.set_string(OSD_OUTLINE_COLOR, sub_style::hex(look.outline_color));
        storage.set_string(OSD_OUTLINE, format!("{:.2}", look.outline));
        storage.set_string(OSD_SHADOW, format!("{:.2}", look.shadow));
        storage.set_string(OSD_BOLD, look.bold.to_string());
        storage.set_string(OSD_BOX, look.boxed.to_string());
        storage.set_string(OSD_SCALE, format!("{:.0}", self.osd_scale));
        storage.set_string(OSD_DURATION, format!("{:.1}", self.osd_duration));
        match self.window_normal {
            Some(r) => storage.set_string(
                WINDOW_NORMAL,
                format!("{},{},{},{}", r[0], r[1], r[2], r[3]),
            ),
            None => storage.remove_string(WINDOW_NORMAL),
        }
        storage.set_string(RESUME_PLAYBACK, self.resume_playback.to_string());
        storage.set_string(REMEMBER_TRACKS, self.remember_tracks.to_string());
        storage.set_string(PREFER_LAST_TRACKS, self.prefer_last_tracks.to_string());
        storage.set_string(STAY_IN_INCOMPLETE, self.stay_in_incomplete.to_string());
        match &self.last_audio {
            Some(like) => storage.set_string(LAST_AUDIO, like.to_text()),
            None => storage.remove_string(LAST_AUDIO),
        }
        match &self.last_sub {
            Some(Some(like)) => storage.set_string(LAST_SUB, like.to_text()),
            Some(None) => storage.set_string(LAST_SUB, "off".into()),
            None => storage.remove_string(LAST_SUB),
        }
        match &self.last_second_sub {
            Some(like) => storage.set_string(LAST_SECOND_SUB, like.to_text()),
            None => storage.remove_string(LAST_SECOND_SUB),
        }
        storage.set_string(REMEMBER_RECENT, self.remember_recent.to_string());
        storage.set_string(RESTORE_PLAYLIST, self.restore_playlist.to_string());
        let recent: Vec<String> = self
            .recent
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        storage.set_string(RECENT, recent.join("\n"));
        storage.set_string(BOOKMARKS, crate::bookmarks::to_text(&self.bookmarks));
    }
}

/// Writes `check_updates` into eframe's settings file `file` without
/// eframe, for the installer's `--updates on|off` (tools/setup.iss):
/// eframe's storage is a RON map of strings (`"key": "value"`) whose
/// writer is not public. The entry is replaced where it is, else put first
/// in the map; a file missing or empty (the portable archive's) becomes a
/// map of that entry alone. One that cannot be read (held by another
/// program, not UTF-8) is left as it is: written over, it lost every
/// other setting.
pub fn store_check_updates(file: &Path, on: bool) -> std::io::Result<()> {
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let value = if on { "true" } else { "false" };
    std::fs::write(file, with_ron_entry(&text, "check_updates", value))
}

/// `text`, eframe's RON map of strings, with `key` set to `value` (neither
/// needs escaping).
fn with_ron_entry(text: &str, key: &str, value: &str) -> String {
    let entry = format!("\"{key}\": \"{value}\"");
    let name = format!("\"{key}\":");
    if let Some(at) = text.find(&name) {
        let after = at + name.len();
        let rest = &text[after..];
        let space = rest.len() - rest.trim_start().len();
        if rest[space..].starts_with('"')
            && let Some(close) = rest[space + 1..].find('"')
        {
            let end = after + space + 1 + close + 1;
            return format!("{}{entry}{}", &text[..at], &text[end..]);
        }
    }
    match text.find('{') {
        Some(brace) => format!("{}{{\n  {entry},{}", &text[..brace], &text[brace + 1..]),
        None => format!("{{\n  {entry},\n}}\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::Storage;
    use std::collections::HashMap;

    #[test]
    fn the_installer_sets_the_update_check_in_eframes_file() {
        // As eframe writes it: values are RON strings, some with escapes.
        let file = "{\n  \"theme\": \"dark\",\n  \"check_updates\": \"false\",\n  \"egui\": \"(a: \\\"b\\\")\",\n}\n";
        let on = with_ron_entry(file, "check_updates", "true");
        assert_eq!(
            on,
            file.replace(
                "\"check_updates\": \"false\"",
                "\"check_updates\": \"true\""
            )
        );
        assert_eq!(with_ron_entry(&on, "check_updates", "false"), file);
        // Not there yet, an empty map, an empty file.
        let added = with_ron_entry("{\n  \"theme\": \"dark\",\n}\n", "check_updates", "true");
        assert_eq!(
            added,
            "{\n  \"check_updates\": \"true\",\n  \"theme\": \"dark\",\n}\n"
        );
        assert_eq!(
            with_ron_entry("{}", "check_updates", "true"),
            "{\n  \"check_updates\": \"true\",}"
        );
        assert_eq!(
            with_ron_entry("", "check_updates", "true"),
            "{\n  \"check_updates\": \"true\",\n}\n"
        );
        // Through the file.
        let path =
            std::env::temp_dir().join(format!("updates_setting_test_{}.ron", std::process::id()));
        std::fs::write(&path, "").unwrap();
        store_check_updates(&path, false).unwrap();
        store_check_updates(&path, true).unwrap();
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            "{\n  \"check_updates\": \"true\",\n}\n"
        );
        // A file that cannot be read is left alone, not written over.
        let unreadable = b"{\n  \"theme\": \"\xff\",\n}\n";
        std::fs::write(&path, unreadable).unwrap();
        assert!(store_check_updates(&path, true).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), unreadable);
        std::fs::remove_file(&path).unwrap();
        // None yet: made.
        store_check_updates(&path, true).unwrap();
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .contains("check_updates")
        );
        std::fs::remove_file(path).unwrap();
    }

    #[derive(Default)]
    struct MemStorage(HashMap<String, String>);

    impl Storage for MemStorage {
        fn get_string(&self, key: &str) -> Option<String> {
            self.0.get(key).cloned()
        }
        fn set_string(&mut self, key: &str, value: String) {
            self.0.insert(key.into(), value);
        }
        fn remove_string(&mut self, key: &str) {
            self.0.remove(key);
        }
        fn flush(&mut self) {}
    }

    #[test]
    fn round_trip() {
        let s = Settings {
            language: LangChoice::Ru,
            check_updates: true,
            last_update_check: 1_790_000_000,
            volume: 35.0,
            mute: true,
            seek_short: 5.0,
            seek_long: 30.5,
            hwdec: false,
            scaling: crate::quality::Scaling::High,
            shaders: vec![
                PathBuf::from(r"C:\Shaders\FSR.glsl"),
                PathBuf::from(r"D:\b.hook"),
            ],
            shaders_on: false,
            smooth_motion: true,
            icc_profile: false,
            fill_playlist: true,
            fill_audio_only: true,
            channel_logos: false,
            playlist_visible: true,
            tracks_wide: true,
            playlist_groups: false,
            playlist_progress: false,
            playlist_detached: true,
            playlist_rect: Some([-1200, 40, -900, 700]),
            mini_rect: Some([1500, 800, 1884, 1016]),
            chapter_marks: false,
            seek_preview: false,
            time_mode: TimeMode::Remaining,
            fullscreen_transparency: 40.0,
            fullscreen_title: false,
            snap_to_centre: false,
            several_copies: true,
            repeat: Repeat::All,
            on_top: OnTop::Playing,
            window_on_open: WindowOnOpen::Fit,
            frames_folder: Some(PathBuf::from(r"D:\Кадры")),
            frames_format: FrameFormat::Jpg,
            video_map: crate::video_map::Layout {
                columns: 6,
                rows: 5,
                width: 1920,
                header: false,
                format: FrameFormat::Png,
            },
            video_map_copy: false,
            clip: crate::clip::Encode {
                nvenc: true,
                ..crate::clip::Encode::default()
            },
            interface: Interface::Compact,
            media_keys: MediaKeys::Window,
            keys: Keymap::from_setting("pause\tF\nstop\tSpace Ctrl+MouseBack\nmute\t"),
            theme: Theme::Espresso,
            accent: Accent::Custom(0x12ab9f),
            audio_device: "wasapi/{0.0.0.00000000}.{abc}".into(),
            audio_channels: Channels::Surround51,
            volume_max: 150.0,
            normalize: true,
            voice_boost: true,
            upmix: true,
            normalize_strength: audio::Normalize::Strong,
            voice_db: 7,
            upmix_lfe: audio::Upmix {
                lfe_cut: 120,
                bass_only: true,
            },
            subwoofer: audio::Subwoofer {
                level: -4,
                infrasonic: true,
                infrasonic_hz: 30,
            },
            eq_presets: vec![audio::OwnEq {
                name: "Ночь".into(),
                gains: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
            }],
            equalizer: audio::Equalizer {
                on: true,
                gains: [5, 4, 3, 1, -1, -1, 1, 3, 4, -12],
            },
            passthrough: Passthrough::Hdmi,
            sub: SubStyle {
                font: "Arial".into(),
                scale: 150.0,
                color: [255, 230, 0],
                outline_color: [20, 20, 60],
                outline: 2.5,
                pos: 90.0,
                bold: true,
                shadow: 1.5,
                boxed: true,
            },
            sub_ass_override: true,
            sub_margins: false,
            track_prefs: crate::tracks::TrackPrefs {
                audio: vec!["rus".into(), "eng".into()],
                sub_mode: crate::tracks::SubMode::Languages,
                subs: vec!["eng".into()],
                sub_auto: crate::tracks::AutoLoad::All,
                audio_auto: crate::tracks::AutoLoad::Off,
            },
            keep_adjust: true,
            adjust: crate::adjust::Adjust {
                zoom: 150,
                denoise: 30,
                pan_x: -12.5,
                ..crate::adjust::Adjust::default()
            },
            navigator: false,
            compare_mode: crate::compare::Mode::Side,
            info_overlay: true,
            info_overlay_transparency: 65.0,
            info_overlay_brief: true,
            sub_presets: vec![sub_style::Own {
                name: "Вечер".into(),
                style: SubStyle {
                    scale: 120.0,
                    ..SubStyle::default()
                },
            }],
            osd: false,
            osd_style: OsdStyle {
                color: [255, 255, 255],
                outline_color: [10, 20, 30],
                outline: 2.5,
                shadow: 0.0,
                bold: true,
                boxed: true,
            },
            osd_font: "Segoe UI".into(),
            osd_font_file: Some((PathBuf::from(r"C:\Windows\Fonts\segoeui.ttf"), 0)),
            osd_scale: 80.0,
            osd_duration: 3.5,
            window_normal: Some([10, 20, 1010, 720]),
            resume_playback: false,
            remember_tracks: false,
            prefer_last_tracks: false,
            stay_in_incomplete: false,
            last_audio: Some(Likeness {
                lang: Some("russian".into()),
                title: Some("многоголосый".into()),
                forced: false,
                commentary: true,
            }),
            last_sub: Some(None),
            last_second_sub: Some(Likeness {
                lang: Some("english".into()),
                title: None,
                forced: false,
                commentary: false,
            }),
            remember_recent: false,
            restore_playlist: false,
            recent: vec![PathBuf::from(r"D:\Films\a.mkv"), PathBuf::from(r"E:\b.mp4")],
            bookmarks: vec![crate::bookmarks::Bookmark {
                path: PathBuf::from(r"D:\Films\a.mkv"),
                time: 754.5,
                duration: Some(5400.0),
            }],
        };
        let mut storage = MemStorage::default();
        s.save(&mut storage);
        assert_eq!(Settings::load(&storage), s);
    }

    #[test]
    fn missing_or_unknown_values_use_defaults() {
        assert_eq!(Settings::load(&MemStorage::default()), Settings::default());
        let mut storage = MemStorage::default();
        storage.set_string(LANGUAGE, "de".into());
        storage.set_string(CHECK_UPDATES, "yes".into());
        storage.set_string(LAST_UPDATE_CHECK, "soon".into());
        storage.set_string(VOLUME, "250".into());
        storage.set_string(VOLUME_MAX, "120".into());
        storage.set_string(AUDIO_CHANNELS, "9.1".into());
        storage.set_string(SEEK_SHORT, "0".into());
        storage.set_string(SEEK_LONG, "NaN".into());
        storage.set_string(HWDEC, "maybe".into());
        storage.set_string(TIME_DISPLAY, "total".into());
        storage.set_string(FULLSCREEN_TRANSPARENCY, "95".into());
        storage.set_string(SUB_SCALE, "10".into());
        storage.set_string(OSD_FONT, "Segoe UI".into());
        storage.set_string(OSD_FONT_FILE, "x|C:/f.ttf".into());
        storage.set_string(WINDOW_NORMAL, "1,2,3".into());
        storage.set_string(INTERFACE, "none".into());
        storage.set_string(MEDIA_KEYS, "sometimes".into());
        assert_eq!(Settings::load(&storage), Settings::default());
    }

    #[test]
    fn the_old_default_blue_becomes_the_themes_own() {
        let mut storage = MemStorage::default();
        storage.set_string(ACCENT, "blue".into());
        assert_eq!(Settings::load(&storage).accent, Accent::Theme);
        storage.set_string(THEME, "graphite".into());
        assert_eq!(Settings::load(&storage).accent, Accent::Theme);
        // Chosen in another theme: kept.
        storage.set_string(THEME, "plum".into());
        assert_eq!(Settings::load(&storage).accent, Accent::Blue);
        storage.set_string(ACCENT, "theme".into());
        assert_eq!(Settings::load(&storage).accent, Accent::Theme);
    }

    #[test]
    fn interfaces_go_round_and_are_kept_by_name() {
        let mut i = Interface::Full;
        let mut seen = Vec::new();
        for _ in 0..4 {
            seen.push(i);
            i = i.next();
        }
        assert_eq!(seen, Interface::ALL);
        assert_eq!(i, Interface::Full);
        for i in Interface::ALL {
            assert_eq!(Interface::from_name(i.name()), Some(i));
        }
    }

    #[test]
    fn dropped_keys_are_removed() {
        let mut storage = MemStorage::default();
        for key in DROPPED {
            storage.set_string(key, "false".into());
        }
        Settings::load(&storage).save(&mut storage);
        for key in DROPPED {
            assert_eq!(storage.get_string(key), None);
        }
    }

    #[test]
    fn a_broken_settings_file_gets_its_copy_back() {
        let dir = std::env::temp_dir().join(format!("backup_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("app.ron");
        let backup = dir.join("app.ron.bak");
        let good = "{\n    \"volume\": \"70\",\n}";
        // Nothing yet: nothing to keep.
        keep_backup(&file);
        assert!(!backup.exists());
        // A file that reads is copied.
        std::fs::write(&file, good).unwrap();
        keep_backup(&file);
        assert_eq!(std::fs::read_to_string(&backup).unwrap(), good);
        // Cut short, or emptied: the copy comes back.
        for broken in ["{\n    \"volume\": \"7", "", "\0\0\0\0"] {
            std::fs::write(&file, broken).unwrap();
            keep_backup(&file);
            assert_eq!(std::fs::read_to_string(&file).unwrap(), good);
        }
        // An empty file without a copy (a new portable copy) stays so.
        std::fs::remove_file(&backup).unwrap();
        std::fs::write(&file, "").unwrap();
        keep_backup(&file);
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "");
        assert!(!backup.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn portable_file_only_when_present_and_writable() {
        let dir = std::env::temp_dir().join(format!("portable_test_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(PORTABLE_FILE);
        assert_eq!(portable_file_in(&dir), None);
        std::fs::write(&file, "").unwrap();
        assert_eq!(portable_file_in(&dir), Some(file.clone()));
        let mut perm = std::fs::metadata(&file).unwrap().permissions();
        perm.set_readonly(true);
        std::fs::set_permissions(&file, perm.clone()).unwrap();
        assert_eq!(portable_file_in(&dir), None);
        #[allow(clippy::permissions_set_readonly_false)]
        perm.set_readonly(false);
        std::fs::set_permissions(&file, perm).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
