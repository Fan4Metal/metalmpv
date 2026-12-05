//! Files in and out: the dialogs and their answers, frames, maps, clips,
//! the cover and the playlist saved, files dropped and pasted.

use super::*;

impl App {
    /// Save the frame on screen into the frames' folder (Pictures\MetalMPV
    /// unless chosen) as `<file> <position>.<png|jpg>`, never over another;
    /// what stops it is said on the OSD.
    pub(super) fn save_frame(&mut self, state: &State) {
        let ext = self.settings.frames_format.name();
        let (Some(_), Some(dir)) = (&self.player, self.settings.frames_dir()) else {
            return;
        };
        if state.idle {
            return;
        }
        if video_size(state).is_none() {
            self.osd.show_always(Osd::Text(
                tr!(
                    "[ No picture to save ]",
                    "[ Нет изображения для сохранения ]"
                )
                .to_owned(),
            ));
            return;
        }
        if let Err(e) = std::fs::create_dir_all(&dir) {
            log::warn!("cannot make {}: {e}", dir.display());
            self.osd.show_always(Osd::Text(folder_missing(&dir)));
            return;
        }
        let stem = self.frame_stem();
        let time = crate::format::time(state.time, true).replace(':', "-");
        let mut path = dir.join(format!("{stem} {time}.{ext}"));
        for n in 2.. {
            if !path.exists() && !self.frames_saving.contains(&path) {
                break;
            }
            path = dir.join(format!("{stem} {time} ({n}).{ext}"));
        }
        if let Some(player) = &mut self.player {
            player.save_frame(&path);
        }
        self.frames_saving.push_back(path);
    }

    /// Ask mpv for the frame on screen to put it on the clipboard: it comes
    /// to [`Self::frame_shot`].
    pub(super) fn copy_frame(&mut self, state: &State) {
        if state.idle || self.player.is_none() {
            return;
        }
        if video_size(state).is_none() {
            self.osd.show_always(Osd::Text(
                tr!(
                    "[ No picture to copy ]",
                    "[ Нет изображения для копирования ]"
                )
                .to_owned(),
            ));
            return;
        }
        if let Some(player) = &mut self.player {
            player.copy_frame();
        }
    }

    /// The position playing on the clipboard as text, as the bar shows it
    /// (`format::copied_time`) or, `exact`, to the millisecond
    /// (`copied_time_exact`), said even with the OSD off, as the frame's
    /// copy is.
    pub(super) fn copy_time(&mut self, ctx: &egui::Context, state: &State, exact: bool) {
        let Some(time) = state.time.filter(|t| t.is_finite() && !state.idle) else {
            return;
        };
        let text = if exact {
            crate::format::copied_time_exact(time)
        } else {
            crate::format::copied_time(time, state.duration)
        };
        ctx.copy_text(text.clone());
        self.osd.show_always(Osd::TimeCopied(text));
    }

    /// mpv gave the frame asked for by [`Self::copy_frame`], or could not:
    /// turned as shown and on the clipboard from a thread of its own (a 4K
    /// picture takes a while there), which [`Self::follow_frame_copy`]
    /// waits for.
    pub(super) fn frame_shot(
        &mut self,
        ctx: &egui::Context,
        shot: Result<(crate::mpv::Value, Option<crate::video_map::Params>), String>,
    ) {
        let (shot, geometry) = match shot {
            Ok(shot) => shot,
            Err(e) => {
                log::warn!("cannot copy the frame: {e}");
                self.osd.show_always(Osd::Text(frame_not_copied()));
                return;
            }
        };
        let (send, copied) = std::sync::mpsc::channel();
        let wake = ctx.clone();
        let started = crate::worker::spawn("frame copy", move || {
            let image = crate::video_map::as_shown(&shot, geometry);
            if image.is_none() {
                log::warn!("cannot copy the frame: screenshot-raw gave no picture");
            }
            let _ = send.send(image.is_some_and(|i| crate::video_map::copy(&i)));
            wake.request_repaint();
        });
        match started {
            Ok(_) => self.frame_copy = Some(copied),
            Err(e) => {
                log::warn!("cannot copy the frame: {e}");
                self.osd.show_always(Osd::Text(frame_not_copied()));
            }
        }
    }

    /// Whether the frame went on the clipboard, once its thread is done.
    pub(super) fn follow_frame_copy(&mut self) {
        let Some(copied) = self.frame_copy.as_ref() else {
            return;
        };
        let went = match copied.try_recv() {
            Ok(went) => went,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            // A panic on the thread (logged).
            Err(std::sync::mpsc::TryRecvError::Disconnected) => false,
        };
        self.frame_copy = None;
        self.osd.show_always(Osd::Text(if went {
            tr!("[ Frame copied ]", "[ Кадр скопирован ]").to_owned()
        } else {
            frame_not_copied()
        }));
    }

    /// Look into the images of the folders added on a thread (an image
    /// that is no disc's is read up to 4 MB, seconds on a slow disk for a
    /// few), and put those of a disc in the list once found, if it is still
    /// the same list. A folder of discs alone gave an empty list: the first
    /// found plays then, unless something else does by now.
    pub(super) fn follow_disc_images(&mut self, ctx: &egui::Context) {
        let images = self.playlist.take_unchecked();
        if !images.is_empty() {
            let epoch = self.playlist.epoch();
            let play = self.playlist.is_empty();
            let (send, found) = std::sync::mpsc::channel();
            let wake = ctx.clone();
            let count = images.len();
            let started = crate::worker::spawn("disc images", move || {
                let at = Instant::now();
                let discs =
                    crate::worker::guarded(|| playlist::discs_among(images)).unwrap_or_default();
                log::debug!(
                    "{} of {count} images are discs, looked into in {:.0} ms",
                    discs.len(),
                    at.elapsed().as_secs_f64() * 1000.0
                );
                let _ = send.send(discs);
                wake.request_repaint();
            });
            match started {
                Ok(_) => self.disc_checks.push(DiscCheck { epoch, play, found }),
                Err(e) => log::warn!("cannot look into the disc images: {e}"),
            }
        }
        let mut arrived = Vec::new();
        self.disc_checks
            .retain(|check| match check.found.try_recv() {
                Ok(discs) => {
                    arrived.push((check.epoch, check.play, discs));
                    false
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => true,
                // A panic on the thread (logged).
                Err(std::sync::mpsc::TryRecvError::Disconnected) => false,
            });
        for (epoch, play, discs) in arrived {
            if epoch != self.playlist.epoch() {
                continue;
            }
            let first = self.playlist.insert_discs(discs);
            let busy = self
                .player
                .as_ref()
                .is_some_and(|p| !p.state.idle || p.loading());
            if let Some(first) = first
                && play
                && !busy
                && self.playlist.current().is_none()
            {
                self.play(first);
            }
        }
    }

    /// The start of a saved frame's or map's name: a channel's name (a
    /// stream's file is all "index"), else the file's (a disc's folder's);
    /// without the characters a file name cannot hold.
    pub(super) fn frame_stem(&self) -> String {
        let current = self.playlist.current_path();
        current
            .and_then(|p| self.playlist.channel(p)?.title.clone())
            .or_else(|| current.and_then(playlist::file_stem))
            .map(|s| s.replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_"))
            .unwrap_or_else(|| "frame".into())
    }

    /// Make a video map of the file playing (`video_map.rs`): its frames
    /// in a grid on one picture, written into the frames' folder on a
    /// thread of its own while it plays on; `follow_video_map` says how it
    /// goes and puts it on the clipboard.
    pub(super) fn save_video_map(&mut self, ctx: &egui::Context, state: &State) {
        if state.idle {
            return;
        }
        if self.video_map.is_some() {
            self.osd.show_always(Osd::Text(
                tr!(
                    "[ The video map is being made ]",
                    "[ Карта видео уже создаётся ]"
                )
                .to_owned(),
            ));
            return;
        }
        let Some(input) = state.path.as_deref().map(PathBuf::from) else {
            return;
        };
        if video_size(state).is_none() {
            self.osd.show_always(Osd::Text(
                tr!("[ No picture for a map ]", "[ Нет изображения для карты ]").to_owned(),
            ));
            return;
        }
        if !state.duration.is_some_and(|d| d > 0.0) {
            self.osd.show_always(Osd::Text(
                tr!(
                    "[ A map needs a file of known duration ]",
                    "[ Для карты нужна известная длительность ]"
                )
                .to_owned(),
            ));
            return;
        }
        let Some(dir) = self.settings.frames_dir() else {
            return;
        };
        if let Err(e) = std::fs::create_dir_all(&dir) {
            log::warn!("cannot make {}: {e}", dir.display());
            self.osd.show_always(Osd::Text(folder_missing(&dir)));
            return;
        }
        let current = self.playlist.current_path();
        let title = current
            .map(|p| self.playlist.title(p))
            .unwrap_or_else(|| input.to_string_lossy().into_owned());
        let layout = self.settings.video_map;
        // The picture as shown, and deinterlaced as it is.
        let mut picture = self.picture_options();
        picture.push(("deinterlace", self.adjust.deinterlace.option().to_owned()));
        // The title of a disc playing, not mpv's choice.
        picture.extend(state.edition_option());
        let request = crate::video_map::Request {
            output: crate::video_map::file_name(&dir, &self.frame_stem(), layout.format),
            input,
            title,
            layout,
            hwdec: if self.settings.hwdec {
                "auto-copy-safe"
            } else {
                "no"
            },
            picture,
            copy: self.settings.video_map_copy,
        };
        let wake = ctx.clone();
        match crate::video_map::Job::start(request, move || wake.request_repaint()) {
            Ok(job) => {
                self.osd.show_always(Osd::Text(map_progress(0, job.frames)));
                self.video_map = Some((job, 0));
            }
            Err(e) => self.osd.show_always(Osd::Text(map_failed(&e))),
        }
    }

    /// How the video map goes: the frames taken on the OSD, then where it
    /// was written and whether it went on the clipboard.
    pub(super) fn follow_video_map(&mut self) {
        let Some((job, shown)) = &mut self.video_map else {
            return;
        };
        match job.take() {
            None => {
                let done = job.progress();
                if done != *shown {
                    *shown = done;
                    let text = map_progress(done, job.frames);
                    self.osd.show_always(Osd::Text(text));
                }
            }
            Some(Ok(made)) => {
                let name = made
                    .output
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.osd.show_always(Osd::Text(if made.copied {
                    tr!(
                        format!("[ Video map saved and copied: {name} ]"),
                        format!("[ Карта видео сохранена и скопирована: {name} ]")
                    )
                } else {
                    tr!(
                        format!("[ Video map saved: {name} ]"),
                        format!("[ Карта видео сохранена: {name} ]")
                    )
                }));
                self.video_map = None;
            }
            Some(Err(e)) => {
                log::warn!("video map: {e}");
                self.osd.show_always(Osd::Text(map_failed(&e)));
                self.video_map = None;
            }
        }
    }

    /// mpv wrote the frame asked for first, or could not (`error`).
    pub(super) fn frame_saved(&mut self, error: Option<String>) {
        let path = self.frames_saving.pop_front();
        let name = path
            .as_deref()
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.osd.show_always(Osd::Text(match error {
            None => tr!(
                format!("[ Frame saved: {name} ]"),
                format!("[ Кадр сохранён: {name} ]")
            ),
            Some(e) => {
                log::warn!("cannot save the frame {name}: {e}");
                tr!(
                    format!("Cannot save the frame: {e}"),
                    format!("Не удалось сохранить кадр: {e}")
                )
            }
        }));
    }

    /// The folder of the entry playing, for a dialog to start in.
    pub(super) fn current_folder(&self) -> Option<PathBuf> {
        self.playlist
            .current_path()
            .filter(|p| !playlist::is_url(p))
            .and_then(playlist::folder_of_entry)
            .map(Path::to_path_buf)
    }

    /// Show a file dialog (`dialog.rs`); its answer comes to
    /// [`Self::answer`].
    pub(super) fn ask(
        &mut self,
        ctx: &egui::Context,
        ask: Ask,
        make: impl FnOnce() -> rfd::FileDialog + Send + 'static,
        run: fn(rfd::FileDialog) -> Vec<PathBuf>,
    ) {
        self.dialogs.start(ctx, self.hwnd, ask, make, run);
    }

    /// Write the playlist to an M3U8 file the user names.
    pub(super) fn save_playlist(&mut self, ctx: &egui::Context) {
        if self.playlist.is_empty() {
            return;
        }
        let dir = self.current_folder();
        let make = move || {
            let dialog = rfd::FileDialog::new()
                .set_title(tr!("Save the playlist", "Сохранить плейлист"))
                .set_file_name(tr!("Playlist.m3u8", "Плейлист.m3u8"))
                .add_filter(tr!("M3U8 playlist", "Плейлист M3U8"), &["m3u8"]);
            match dir {
                Some(dir) => dialog.set_directory(dir),
                None => dialog,
            }
        };
        self.ask(ctx, Ask::SavePlaylist, make, dialog::save_file);
    }

    pub(super) fn save_cover(&mut self, ctx: &egui::Context) {
        let Some((cover, _)) = self.cover.as_ref().and_then(|c| c.loaded.as_ref()) else {
            return;
        };
        let path = self.playlist.current_path();
        let stem = path
            .and_then(Path::file_stem)
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "cover".into());
        let extension = cover.extension;
        let bytes = cover.bytes.clone();
        let dir = self.current_folder();
        let make = move || {
            let dialog = rfd::FileDialog::new()
                .set_title(tr!("Save the cover", "Сохранить обложку"))
                .set_file_name(format!("{stem}.{extension}"))
                .add_filter(extension.to_uppercase(), &[extension]);
            match dir {
                Some(dir) => dialog.set_directory(dir),
                None => dialog,
            }
        };
        self.ask(ctx, Ask::SaveCover(bytes), make, dialog::save_file);
    }

    /// Open the Save the A-B stretch window for the file playing, its
    /// tracks shown and the subtitles' look.
    pub(super) fn save_clip(&mut self, state: &State) {
        // A stretch being saved, its window hidden: shown again.
        if self.clip_dialog.reveal() {
            return;
        }
        let (Some(from), Some(to)) = (state.loop_a, state.loop_b) else {
            self.osd.show_always(Osd::Text(
                tr!(
                    "[ Set the A-B repeat's start and end first ]",
                    "[ Сначала задайте начало и конец повтора A-B ]"
                )
                .to_owned(),
            ));
            return;
        };
        let Some(input) = self.playlist.current_path().filter(|_| !state.idle) else {
            return;
        };
        let sub = tracks::selected(&state.tracks, Kind::Sub);
        let subs = match sub {
            None => crate::clip::Subs::None,
            Some(t) => match t.external_filename.as_deref().filter(|_| t.external) {
                Some(path) => crate::clip::Subs::File {
                    path: PathBuf::from(path),
                    embedded: state
                        .tracks
                        .iter()
                        .filter(|t| t.kind == Kind::Sub && !t.external)
                        .count() as i64,
                },
                None => crate::clip::Subs::Own(t.id),
            },
        };
        let folder = self
            .current_folder()
            .or_else(|| self.settings.frames_dir())
            .unwrap_or_else(std::env::temp_dir);
        // The subtitles as the player draws them.
        let mut sub_style = self.settings.sub.options().to_vec();
        let ass = if self.settings.sub_ass_override {
            "force"
        } else {
            "scale"
        };
        sub_style.push(("sub-ass-override", ass.to_owned()));
        let audio = tracks::selected(&state.tracks, Kind::Audio);
        // A sound file of its own: loaded alone after the file's tracks.
        let audio_file = audio
            .filter(|t| t.external)
            .and_then(|t| t.external_filename.as_deref())
            .map(PathBuf::from);
        let audio_id = match &audio_file {
            Some(_) => Some(
                state
                    .tracks
                    .iter()
                    .filter(|t| t.kind == Kind::Audio && !t.external)
                    .count() as i64
                    + 1,
            ),
            None => audio.map(|t| t.id),
        };
        let stretch = ui::clip::Stretch {
            input: input.to_path_buf(),
            from,
            to,
            audio: audio_id,
            audio_file,
            channels: audio.and_then(|t| t.channels),
            subs,
            sub_style,
            audio_delay: state.audio_delay,
            sub_delay: state.sub_delay,
            deinterlace: self.adjust.deinterlace.option(),
            edition: state.edition_option().map(|(_, id)| id),
            folder,
        };
        self.clip_dialog.open(stretch);
    }

    /// The Save dialog of the stretch's file, starting at `path`.
    pub(super) fn browse_clip(&mut self, ctx: &egui::Context, path: PathBuf) {
        let make = move || {
            let mut dialog = rfd::FileDialog::new()
                .set_title(tr!("Save the A-B stretch", "Сохранить фрагмент A-B"))
                .add_filter("MP4", &["mp4"]);
            if let Some(name) = path.file_name() {
                dialog = dialog.set_file_name(name.to_string_lossy());
            }
            match path.parent().filter(|p| p.is_dir()) {
                Some(dir) => dialog.set_directory(dir),
                None => dialog,
            }
        };
        self.ask(ctx, Ask::SaveClip, make, dialog::save_file);
    }

    /// Do what a file dialog was opened for with the paths chosen.
    pub(super) fn answer(&mut self, answer: dialog::Answer) {
        let Some(path) = answer.paths.first().cloned() else {
            return;
        };
        match answer.ask {
            Ask::Open { add: true } => self.add(answer.paths),
            Ask::Open { add: false } => self.open(answer.paths),
            Ask::Subtitles(file) => {
                // Not for another file than the one they were chosen for:
                // it may have ended, or another been chosen, meanwhile.
                if !self.state_idle() && self.playlist.current_path() == Some(file.as_path()) {
                    self.add_subtitles(&path);
                } else {
                    log::info!("subtitles for {} dropped: it plays no more", file.display());
                }
            }
            Ask::Audio(file) => {
                if !self.state_idle() && self.playlist.current_path() == Some(file.as_path()) {
                    self.add_audio(&path);
                } else {
                    log::info!("sound for {} dropped: it plays no more", file.display());
                }
            }
            Ask::SavePlaylist => {
                if let Err(e) = std::fs::write(&path, playlist::m3u_text(&self.playlist)) {
                    log::warn!("cannot save the playlist to {}: {e}", path.display());
                    self.osd.show_always(Osd::Text(tr!(
                        format!("Cannot save the playlist: {e}"),
                        format!("Не удалось сохранить плейлист: {e}")
                    )));
                }
            }
            Ask::SaveCover(bytes) => {
                if let Err(e) = std::fs::write(&path, bytes) {
                    log::warn!("cannot save the cover to {}: {e}", path.display());
                    self.osd.show_always(Osd::Text(tr!(
                        format!("Cannot save the cover: {e}"),
                        format!("Не удалось сохранить обложку: {e}")
                    )));
                }
            }
            Ask::FramesFolder => self.settings.frames_folder = Some(path),
            Ask::SaveClip => self.clip_dialog.set_path(&path),
            Ask::Compare(a) => self.compare_chosen(&a, path),
            Ask::Shaders => {
                let added = crate::quality::shader_files(answer.paths, &self.settings.shaders);
                self.settings.shaders.extend(added);
            }
        }
    }

    /// Ask for shader files to add to the list (the settings' Video page),
    /// in the folder of the last one listed.
    pub(super) fn pick_shaders(&mut self, ctx: &egui::Context) {
        let dir = self
            .settings
            .shaders
            .last()
            .and_then(|p| p.parent())
            .filter(|d| d.is_dir())
            .map(Path::to_path_buf);
        let make = move || {
            let dialog = rfd::FileDialog::new()
                .set_title(tr!("Add shaders", "Добавить шейдеры"))
                .add_filter(
                    tr!("mpv shaders", "Шейдеры mpv"),
                    &crate::quality::SHADER_EXTENSIONS,
                );
            match dir {
                Some(dir) => dialog.set_directory(dir),
                None => dialog,
            }
        };
        self.ask(ctx, Ask::Shaders, make, dialog::pick_files);
    }

    /// Ask for media files to play (`add`: append them to the playlist).
    pub(super) fn pick_files(&mut self, ctx: &egui::Context, add: bool) {
        let dir = self.current_folder();
        let make = move || {
            let dialog = rfd::FileDialog::new()
                .set_title(if add {
                    tr!("Add to the playlist", "Добавить в плейлист")
                } else {
                    tr!("Open", "Открыть")
                })
                .add_filter(
                    tr!("Media files and playlists", "Медиафайлы и плейлисты"),
                    &[
                        playlist::MEDIA_EXTENSIONS,
                        playlist::PLAYLIST_EXTENSIONS,
                        playlist::DISC_EXTENSIONS,
                    ]
                    .concat(),
                )
                .add_filter(tr!("All files", "Все файлы"), &["*"]);
            match dir {
                Some(dir) => dialog.set_directory(dir),
                None => dialog,
            }
        };
        self.ask(ctx, Ask::Open { add }, make, dialog::pick_files);
    }

    /// Ask for a subtitle file for the playing video.
    pub(super) fn pick_subtitles(&mut self, ctx: &egui::Context) {
        let Some(file) = self.playlist.current_path().filter(|_| !self.state_idle()) else {
            return;
        };
        let file = file.to_path_buf();
        let dir = self.current_folder();
        let make = move || {
            let dialog = rfd::FileDialog::new()
                .set_title(tr!("Load subtitles", "Загрузить субтитры"))
                .add_filter(tr!("Subtitles", "Субтитры"), tracks::SUBTITLE_EXTENSIONS)
                .add_filter(tr!("All files", "Все файлы"), &["*"]);
            match dir {
                Some(dir) => dialog.set_directory(dir),
                None => dialog,
            }
        };
        self.ask(ctx, Ask::Subtitles(file), make, dialog::pick_file);
    }

    /// Ask for a sound file to play as an audio track of the playing file.
    pub(super) fn pick_audio(&mut self, ctx: &egui::Context) {
        let Some(file) = self.playlist.current_path().filter(|_| !self.state_idle()) else {
            return;
        };
        let file = file.to_path_buf();
        let dir = self.current_folder();
        let make = move || {
            let dialog = rfd::FileDialog::new()
                .set_title(tr!("Load an audio track", "Загрузить звуковую дорожку"))
                .add_filter(tr!("Sound", "Звук"), tracks::AUDIO_EXTENSIONS)
                .add_filter(tr!("All files", "Все файлы"), &["*"]);
            match dir {
                Some(dir) => dialog.set_directory(dir),
                None => dialog,
            }
        };
        self.ask(ctx, Ask::Audio(file), make, dialog::pick_file);
    }

    /// Ask for the folder Save the frame writes to.
    pub(super) fn pick_frames_folder(&mut self, ctx: &egui::Context) {
        let dir = self.settings.frames_dir();
        let make = move || {
            let dialog =
                rfd::FileDialog::new().set_title(tr!("The folder for frames", "Папка для кадров"));
            match dir {
                Some(dir) => dialog.set_directory(dir),
                None => dialog,
            }
        };
        self.ask(ctx, Ask::FramesFolder, make, dialog::pick_folder);
    }

    /// `Ctrl+V`: the files copied in Explorer, else the addresses and paths
    /// of the clipboard's text, opened as `Ctrl+O` and `Ctrl+U` open them;
    /// subtitle files go to the video playing, as dropped ones do.
    pub(super) fn paste(&mut self) {
        let items = match arboard::Clipboard::new() {
            Ok(mut clipboard) => match clipboard.get().file_list() {
                Ok(files) if !files.is_empty() => files,
                _ => clipboard
                    .get_text()
                    .map(|text| playlist::pasted(&text, |p| p.exists()))
                    .unwrap_or_default(),
            },
            Err(e) => {
                log::warn!("clipboard: {e}");
                Vec::new()
            }
        };
        log::debug!("pasted {} item(s)", items.len());
        let (subs, media): (Vec<PathBuf>, Vec<PathBuf>) =
            items.into_iter().partition(|p| tracks::is_subtitles(p));
        if media.is_empty() && (subs.is_empty() || self.state_idle()) {
            self.osd.show(Osd::Text(
                tr!(
                    "[ No file or address to paste ]",
                    "[ В буфере обмена нет файла или адреса ]"
                )
                .into(),
            ));
            return;
        }
        if media.is_empty() {
            for sub in &subs {
                self.add_subtitles(sub);
            }
            return;
        }
        self.open(media);
        if let Some(sub) = subs.into_iter().next()
            && let Some(player) = self.player.as_mut().filter(|p| p.loading())
        {
            player.subtitles_once_loaded(sub);
        }
    }

    pub(super) fn add_subtitles(&mut self, path: &Path) {
        if let Some(player) = &mut self.player {
            player.add_subtitles(path);
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.osd.show(Osd::Track {
                audio: false,
                now: Some(name),
            });
        }
    }

    /// Play the sound of `path` as an audio track of the file playing.
    pub(super) fn add_audio(&mut self, path: &Path) {
        if let Some(player) = &mut self.player {
            player.add_audio(path);
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.osd.show(Osd::Track {
                audio: true,
                now: Some(name),
            });
        }
    }

    /// While files are dragged over the window: whether they are all sound
    /// files that could be audio tracks of the video playing.
    pub(super) fn can_audio_drop(&self, files: &[egui::HoveredFile], state: &State) -> bool {
        // A picture of its own, not a song's cover.
        let video = state
            .tracks
            .iter()
            .any(|t| t.kind == Kind::Video && !t.albumart);
        !files.is_empty()
            && !state.idle
            && video
            && self.player.is_some()
            && files
                .iter()
                .all(|f| f.path.as_deref().is_some_and(tracks::is_audio_file))
    }

    /// Files dropped where loading them as audio tracks was offered: each
    /// loaded, the last one playing. Whether they were.
    pub(super) fn audio_dropped(&mut self, ctx: &egui::Context, dropped: &[PathBuf]) -> bool {
        let Some(zone) = self.audio_drop.take() else {
            return false;
        };
        if !self.drop_pointer(ctx).is_some_and(|p| zone.contains(p)) {
            return false;
        }
        for file in dropped {
            self.add_audio(file);
        }
        true
    }

    /// Files dropped on a window: subtitle files dropped on a playing video
    /// go with it, the others are added to the playlist (opened when it is
    /// empty).
    pub(super) fn drop_files(&mut self, dropped: Vec<PathBuf>, state: &State) {
        let (subs, media): (Vec<PathBuf>, Vec<PathBuf>) =
            dropped.into_iter().partition(|p| tracks::is_subtitles(p));
        if !state.idle {
            for sub in &subs {
                self.add_subtitles(sub);
            }
        }
        // Sound files dropped with a video while nothing played: its audio
        // track, as the subtitles below, not entries of the playlist.
        let (audio, media): (Vec<PathBuf>, Vec<PathBuf>) =
            if state.idle && media.iter().any(|p| !tracks::is_audio_file(p)) {
                media.into_iter().partition(|p| tracks::is_audio_file(p))
            } else {
                (Vec::new(), media)
            };
        // Into an empty playlist as opened (the folder filled in when the
        // setting says so); else added to it, played if nothing plays.
        if media.is_empty() {
            return;
        }
        if self.playlist.is_empty() {
            self.open(media);
        } else {
            self.add(media);
        }
        // Subtitles dropped with a video while nothing played: for the
        // video that starts, not entries of the playlist.
        if state.idle
            && let Some(player) = self.player.as_mut().filter(|p| p.loading())
        {
            if let Some(sub) = subs.into_iter().next() {
                player.subtitles_once_loaded(sub);
            }
            if let Some(sound) = audio.into_iter().next() {
                player.audio_once_loaded(sound);
            }
        }
    }
}

/// The OSD's line for a frames' folder that is not there and cannot be
/// made (a drive taken out).
/// A thread looking into the images of a list's folders
/// ([`App::follow_disc_images`]).
pub(super) struct DiscCheck {
    /// The list they were of ([`Playlist::epoch`]).
    epoch: u64,
    /// The list was empty: the first disc found plays.
    play: bool,
    /// The images that are a disc's, in their order.
    found: std::sync::mpsc::Receiver<Vec<PathBuf>>,
}

pub(super) fn folder_missing(dir: &Path) -> String {
    tr!(
        format!("[ The folder {} is not available ]", dir.display()),
        format!("[ Папка {} недоступна ]", dir.display())
    )
}

/// The OSD's line for a frame not put on the clipboard (why is logged).
fn frame_not_copied() -> String {
    tr!(
        "[ Cannot copy the frame ]",
        "[ Не удалось скопировать кадр ]"
    )
    .to_owned()
}

/// The OSD's line while a video map is made.
pub(super) fn map_progress(done: u32, frames: u32) -> String {
    tr!(
        format!("[ Video map: {done}/{frames} ]"),
        format!("[ Карта видео: {done}/{frames} ]")
    )
}

pub(super) fn map_failed(why: &str) -> String {
    let why = crate::video_map::reason_in(crate::i18n::lang(), why);
    tr!(
        format!("Cannot make the video map: {why}"),
        format!("Не удалось создать карту видео: {why}")
    )
}

/// The files dropped on the window `ctx` is drawing.
pub(super) fn dropped_files(ctx: &egui::Context) -> Vec<PathBuf> {
    ctx.input(|i| {
        i.raw
            .dropped_files
            .iter()
            .map(|f| f.path().to_path_buf())
            .collect()
    })
}
