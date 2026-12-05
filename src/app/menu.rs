//! The picture's context menu and its submenus.

use super::*;

/// The menu of a right click on the picture.
pub(super) fn context_menu(
    ui: &mut egui::Ui,
    state: &State,
    playlist_visible: bool,
    chapter_marks: bool,
    marks: Marks,
    cmds: &mut Vec<Cmd>,
) {
    // Gathered apart: `item` holds `cmds` until its last use.
    let mut menu_cmds = Vec::new();
    let mut item = |ui: &mut egui::Ui, text: String, cmd: Cmd| {
        let button = egui::Button::new(text).shortcut_text(keymap::shortcut(cmd));
        if ui.add(button).clicked() {
            cmds.push(cmd);
            ui.close();
        }
    };
    if marks.mini {
        item(
            ui,
            tr!("The player's window", "Окно плеера").into(),
            Cmd::ToggleMini,
        );
        ui.separator();
    } else if marks.interface == Interface::Bare {
        // First, where it is found without the interface.
        item(
            ui,
            tr!("Show the interface", "Вернуть интерфейс").into(),
            Cmd::ToggleInterface,
        );
        ui.separator();
    }
    item(ui, tr!("Open…", "Открыть…").into(), Cmd::Open);
    item(
        ui,
        tr!("Open an address…", "Открыть адрес…").into(),
        Cmd::OpenUrl,
    );
    item(
        ui,
        tr!("File information", "Сведения о файле").into(),
        Cmd::ToggleInfo,
    );
    item(
        ui,
        if marks.info_overlay {
            tr!(
                "Hide the information over the picture",
                "Скрыть сведения поверх картинки"
            )
        } else {
            tr!("Information over the picture", "Сведения поверх картинки")
        }
        .into(),
        Cmd::ToggleInfoOverlay,
    );
    item(
        ui,
        tr!("Video, sound and subtitles…", "Видео, звук и субтитры…").into(),
        Cmd::ToggleVideoPanel,
    );
    if video_size(state).is_some() {
        frame_menu(ui, &mut menu_cmds);
    }
    ui.separator();
    let pause = if state.paused || state.idle {
        tr!("Play", "Воспроизвести")
    } else {
        tr!("Pause", "Пауза")
    };
    item(ui, pause.into(), Cmd::TogglePause);
    item(ui, tr!("Stop", "Стоп").into(), Cmd::Stop);
    if !state.idle {
        item(
            ui,
            tr!("Go to time…", "Перейти ко времени…").into(),
            Cmd::GoToTime,
        );
        if let Some(time) = state.time.filter(|t| t.is_finite()) {
            ui.menu_button(
                tr!("Copy the time", "Копировать время"),
                |ui| {
                    menu_cmds.extend(crate::ui::controls::copy_time_items(
                        ui,
                        time,
                        state.duration,
                    ));
                },
            );
        }
    }
    item(
        ui,
        tr!("Previous file", "Предыдущий файл").into(),
        Cmd::Prev,
    );
    item(ui, tr!("Next file", "Следующий файл").into(), Cmd::Next);
    speed_menu(ui, state, &mut menu_cmds);
    repeat_menu(ui, state, marks.repeat, &mut menu_cmds);
    after_menu(ui, marks.after, &mut menu_cmds);
    sleep_timer_menu(ui, marks.sleep_timer, marks.after.0, &mut menu_cmds);
    bookmarks_menu(ui, state, &marks.bookmarks, &mut menu_cmds);
    ui.separator();
    item(
        ui,
        tr!("Fullscreen", "Полный экран").into(),
        Cmd::ToggleFullscreen,
    );
    view_menu(ui, playlist_visible, &marks, &mut menu_cmds);
    zoom_menu(ui, state, marks.fill, &mut menu_cmds);
    aspect_menu(ui, state, marks.aspect, &mut menu_cmds);
    compare_menu(ui, state, marks.compare, &mut menu_cmds);
    ui.separator();
    crate::ui::tracks::menus(ui, &state.tracks, state.mute, &mut menu_cmds);
    chapters_menu(ui, state, chapter_marks, &mut menu_cmds);
    editions_menu(ui, state, &mut menu_cmds);
    if !state.idle && state.disc_menu_id.is_some() {
        command(
            ui,
            tr!("DVD menu", "Меню DVD"),
            true,
            Cmd::DiscMenu,
            &mut menu_cmds,
        );
    }
    ui.separator();
    item(ui, tr!("Settings…", "Настройки…").into(), Cmd::Settings);
    item(ui, tr!("About", "О программе").into(), Cmd::About);
    cmds.extend(menu_cmds);
}

/// The bookmarks: add one here, then each (a click goes there, the cross
/// deletes it; those of the file playing marked), and delete them all.
pub(super) fn bookmarks_menu(
    ui: &mut egui::Ui,
    state: &State,
    list: &[(String, bool, Option<f32>)],
    out: &mut Vec<Cmd>,
) {
    ui.menu_button(tr!("Bookmarks", "Закладки"), |ui| {
        let add = egui::Button::new(tr!("Add a bookmark here", "Добавить закладку здесь"))
            .shortcut_text(keymap::shortcut(Cmd::AddBookmark));
        if ui.add_enabled(!state.idle, add).clicked() {
            out.push(Cmd::AddBookmark);
            ui.close();
        }
        ui.separator();
        if list.is_empty() {
            ui.weak(tr!("No bookmarks yet", "Закладок пока нет"));
        }
        for (i, (label, here, share)) in list.iter().enumerate() {
            ui.horizontal(|ui| {
                let tip = tr!("Delete the bookmark", "Удалить закладку");
                let delete = ui::tool(ui, tip, true, |p, o, c| ui::icons::close(p, o, 4.0, c));
                if delete.clicked() {
                    // The menu stays open: more may go.
                    out.push(Cmd::DeleteBookmark(i));
                }
                let go = ui.add(egui::Button::new(label.as_str()).selected(*here));
                // Where in the file it is, as the playlist's lines show.
                if let Some(share) = share {
                    let rect = go.rect.shrink2(egui::vec2(4.0, 0.0));
                    let track = Rect::from_min_max(
                        egui::pos2(rect.left(), rect.bottom() - 2.0),
                        egui::pos2(rect.right(), rect.bottom() - 0.5),
                    );
                    let painter = ui.painter();
                    painter.rect_filled(track, 0.0, style::text_weak().gamma_multiply(0.3));
                    let done = track.with_max_x(track.left() + track.width() * share);
                    painter.rect_filled(done, 0.0, style::accent().gamma_multiply(0.85));
                }
                if go.clicked() {
                    out.push(Cmd::GoToBookmark(i));
                    ui.close();
                }
            });
        }
        if !list.is_empty() {
            ui.separator();
            if ui
                .button(tr!("Delete all bookmarks", "Удалить все закладки"))
                .clicked()
            {
                out.push(Cmd::ClearBookmarks);
                ui.close();
            }
        }
    });
}

/// What the context menu marks as chosen.
pub(super) struct Marks {
    pub(super) fill: bool,
    /// The interface shown (`8`; only the picture, `7`).
    pub(super) interface: Interface,
    /// The mini player is shown (`0`).
    pub(super) mini: bool,
    pub(super) aspect: crate::adjust::Aspect,
    pub(super) repeat: Repeat,
    pub(super) on_top: OnTop,
    pub(super) playlist_detached: bool,
    pub(super) info_overlay: bool,
    /// The bookmarks' labels, whether each is of the file playing, and
    /// where in its file it is.
    pub(super) bookmarks: Vec<(String, bool, Option<f32>)>,
    /// How two videos are compared, and whether they are.
    pub(super) compare: (crate::compare::Mode, bool),
    /// What is done at the end of playback, and when.
    pub(super) after: (crate::after::Action, crate::after::When),
    /// The sleep timer's length and what is left of it.
    pub(super) sleep_timer: Option<(u32, Duration)>,
}

/// Comparing two videos: another chosen for the one playing, or, while
/// comparing, the ways of showing them, the swap, B's shift and the end.
pub(super) fn compare_menu(
    ui: &mut egui::Ui,
    state: &State,
    (mode, comparing): (crate::compare::Mode, bool),
    out: &mut Vec<Cmd>,
) {
    ui.menu_button(tr!("Compare", "Сравнение"), |ui| {
        // The key of the cycle by the ways of showing, not of each.
        let mut item = |ui: &mut egui::Ui, text: &str, enabled: bool, selected: bool, cmd: Cmd| {
            let key = match cmd {
                // `G` goes into the flip.
                Cmd::SetCompare(crate::compare::Mode::Flip) => keymap::shortcut(Cmd::CompareFlip),
                Cmd::SetCompare(_) => String::new(),
                cmd => keymap::shortcut(cmd),
            };
            let button = egui::Button::new(text)
                .shortcut_text(key)
                .selected(selected);
            if ui.add_enabled(enabled, button).clicked() {
                out.push(cmd);
                ui.close();
            }
        };
        let with = tr!("Compare with another video…", "Сравнить с другим видео…");
        item(
            ui,
            with,
            video_size(state).is_some(),
            false,
            Cmd::CompareWith,
        );
        if !comparing {
            return;
        }
        ui.separator();
        for m in crate::compare::Mode::ALL {
            item(ui, m.label(), true, mode == m, Cmd::SetCompare(m));
        }
        let rows = [
            if mode == crate::compare::Mode::Flip {
                (tr!("Flip: A or B", "Мигание: A или B"), Cmd::CompareFlip)
            } else {
                (tr!("Swap the sides", "Поменять стороны"), Cmd::SwapCompare)
            },
            (
                tr!("B a frame forward", "B на кадр вперёд"),
                Cmd::CompareShift(1),
            ),
            (
                tr!("B a frame back", "B на кадр назад"),
                Cmd::CompareShift(-1),
            ),
            (
                tr!("B without a shift", "B без сдвига"),
                Cmd::CompareShift(0),
            ),
            (
                tr!("End the comparison", "Закончить сравнение"),
                Cmd::EndCompare,
            ),
        ];
        for (i, (text, cmd)) in rows.into_iter().enumerate() {
            if i == 0 || cmd == Cmd::EndCompare {
                ui.separator();
            }
            item(ui, text, true, false, cmd);
        }
        switches(ui, Cmd::CycleCompare);
    });
}

/// A submenu's command with its key; a click closes the menu.
fn command(
    ui: &mut egui::Ui,
    text: impl Into<egui::WidgetText>,
    enabled: bool,
    cmd: Cmd,
    out: &mut Vec<Cmd>,
) {
    let button = egui::Button::new(text).shortcut_text(keymap::shortcut(cmd));
    if ui.add_enabled(enabled, button).clicked() {
        out.push(cmd);
        ui.close();
    }
}

/// The frame on screen: saved, copied; and the video map.
pub(super) fn frame_menu(ui: &mut egui::Ui, out: &mut Vec<Cmd>) {
    ui.menu_button(tr!("Frame", "Кадр"), |ui| {
        command(
            ui,
            tr!("Save the frame", "Сохранить кадр"),
            true,
            Cmd::SaveFrame,
            out,
        );
        command(
            ui,
            tr!("Copy the frame", "Копировать кадр"),
            true,
            Cmd::CopyFrame,
            out,
        );
        command(
            ui,
            tr!("Save a video map", "Сохранить карту видео"),
            true,
            Cmd::SaveVideoMap,
            out,
        );
    });
}

/// The window: the mini player, the interfaces (the current marked),
/// over the other windows (never, always, while playing), the playlist
/// shown and where.
pub(super) fn view_menu(
    ui: &mut egui::Ui,
    playlist_visible: bool,
    marks: &Marks,
    out: &mut Vec<Cmd>,
) {
    ui.menu_button(tr!("View", "Вид"), |ui| {
        if !marks.mini {
            command(
                ui,
                tr!("Mini player", "Мини-плеер"),
                true,
                Cmd::ToggleMini,
                out,
            );
            ui.separator();
        }
        ui.weak(tr!("Interface", "Интерфейс"));
        for i in Interface::ALL {
            let key = if i == Interface::Bare {
                keymap::shortcut(Cmd::ToggleInterface)
            } else {
                String::new()
            };
            let button = egui::Button::new(i.label())
                .shortcut_text(key)
                .selected(marks.interface == i);
            if ui.add(button).clicked() {
                out.push(Cmd::SetInterface(i));
                ui.close();
            }
        }
        key_line(ui, Cmd::CycleInterface);
        ui.separator();
        ui.weak(tr!("On top", "Поверх других окон"));
        for o in OnTop::ALL {
            if ui.radio(marks.on_top == o, o.label()).clicked() {
                out.push(Cmd::SetOnTop(o));
                ui.close();
            }
        }
        key_line(ui, Cmd::CycleOnTop);
        ui.separator();
        let list = if playlist_visible {
            tr!("Hide the playlist", "Скрыть плейлист")
        } else {
            tr!("Show the playlist", "Показать плейлист")
        };
        command(ui, list, true, Cmd::TogglePlaylist, out);
        let window = if marks.playlist_detached {
            tr!("Playlist in the player's window", "Плейлист в окне плеера")
        } else {
            tr!(
                "Playlist in a window of its own",
                "Плейлист в отдельном окне"
            )
        };
        command(ui, window, true, Cmd::TogglePlaylistWindow, out);
    });
}

/// The line under a submenu that names the key cycling through it, if
/// it has one.
pub(super) fn switches(ui: &mut egui::Ui, cmd: Cmd) {
    if !keymap::shortcut(cmd).is_empty() {
        ui.separator();
        key_line(ui, cmd);
    }
}

/// The line under a list that names the key cycling through it, if it
/// has one.
fn key_line(ui: &mut egui::Ui, cmd: Cmd) {
    let key = keymap::shortcut(cmd);
    if !key.is_empty() {
        ui.weak(tr!(
            format!("{key} switches it"),
            format!("{key} переключает")
        ));
    }
}

/// Repeat off, the file or the list, the current marked; under them the
/// A-B repeat: its start and its end at the position now (the points set
/// shown), off, the stretch saved.
pub(super) fn repeat_menu(ui: &mut egui::Ui, state: &State, current: Repeat, out: &mut Vec<Cmd>) {
    ui.menu_button(tr!("Repeat", "Повтор"), |ui| {
        for r in Repeat::ALL {
            if ui.radio(current == r, r.label()).clicked() {
                out.push(Cmd::SetRepeat(r));
                ui.close();
            }
        }
        key_line(ui, Cmd::CycleRepeat);
        ui.separator();
        ui.weak(tr!("A-B repeat", "Повтор A-B"));
        let lang = crate::i18n::lang();
        let point = |text: &str, t: Option<f64>| match t {
            Some(t) => format!("{text}: {}", crate::format::clock_tenths_in(lang, t)),
            None => text.to_owned(),
        };
        let a = point(tr!("Start here (A)", "Начало здесь (A)"), state.loop_a);
        command(ui, a, !state.idle, Cmd::LoopA, out);
        let b = point(tr!("End here (B)", "Конец здесь (B)"), state.loop_b);
        command(ui, b, !state.idle, Cmd::LoopB, out);
        let set = state.loop_a.is_some() || state.loop_b.is_some();
        command(ui, tr!("Off", "Выключить"), set, Cmd::LoopClear, out);
        let both = state.loop_a.is_some() && state.loop_b.is_some();
        command(
            ui,
            tr!("Save the stretch…", "Сохранить фрагмент…"),
            both,
            Cmd::SaveClip,
            out,
        );
    });
}

/// What is done at the end of playback (`after.rs`), the chosen marked,
/// then when: after this file or after the playlist.
pub(super) fn after_menu(
    ui: &mut egui::Ui,
    (action, when): (crate::after::Action, crate::after::When),
    out: &mut Vec<Cmd>,
) {
    use crate::after::{Action, When};
    ui.menu_button(tr!("After playback", "По окончании"), |ui| {
        for a in Action::ALL {
            if ui.radio(action == a, a.label()).clicked() {
                out.push(Cmd::SetAfter(a));
                ui.close();
            }
        }
        ui.separator();
        for w in When::ALL {
            let radio = egui::RadioButton::new(when == w, w.label());
            if ui.add_enabled(action != Action::Nothing, radio).clicked() {
                out.push(Cmd::SetAfterWhen(w));
                ui.close();
            }
        }
        ui.weak(tr!("Done once", "Выполняется один раз"));
    });
}

/// The sleep timer: off or one of `after::TIMER_STEPS`, the chosen marked,
/// what is left, and what is done at its end.
pub(super) fn sleep_timer_menu(
    ui: &mut egui::Ui,
    timer: Option<(u32, Duration)>,
    action: crate::after::Action,
    out: &mut Vec<Cmd>,
) {
    let title = match timer {
        Some((_, left)) => tr!(
            format!("Sleep timer: {}", minutes_left(left)),
            format!("Таймер сна: {}", minutes_left(left))
        ),
        None => tr!("Sleep timer", "Таймер сна").to_owned(),
    };
    ui.menu_button(title, |ui| {
        if ui.radio(timer.is_none(), tr!("Off", "Выключен")).clicked() {
            out.push(Cmd::SetSleepTimer(None));
            ui.close();
        }
        for m in crate::after::TIMER_STEPS {
            let text = tr!(format!("{m} min"), format!("{m} мин"));
            if ui
                .radio(timer.is_some_and(|(chosen, _)| chosen == m), text)
                .clicked()
            {
                out.push(Cmd::SetSleepTimer(Some(m)));
                ui.close();
            }
        }
        ui.separator();
        ui.weak(if action.counts_down() {
            tr!(
                format!(
                    "At its end: a pause, then {}",
                    action.label().to_lowercase()
                ),
                format!("В конце: пауза, затем «{}»", action.label())
            )
        } else {
            tr!(
                "At its end: a pause (the sound fades)".to_owned(),
                "В конце: пауза (звук затихает)".to_owned()
            )
        });
        key_line(ui, Cmd::CycleSleepTimer);
    });
}

/// What is left of the sleep timer, in whole minutes up (`5 min left`).
fn minutes_left(left: Duration) -> String {
    let m = left.as_secs().div_ceil(60);
    tr!(format!("{m} min left"), format!("осталось {m} мин"))
}

/// The playback speed: the steps of `format::SPEEDS`, the current marked,
/// with the keys that change it.
pub(super) fn speed_menu(ui: &mut egui::Ui, state: &State, out: &mut Vec<Cmd>) {
    ui.menu_button(tr!("Speed", "Скорость"), |ui| {
        for speed in crate::format::SPEEDS {
            let text = crate::format::speed_in(crate::i18n::lang(), speed);
            let key = if speed == 1.0 {
                keymap::shortcut(Cmd::Speed(0))
            } else {
                String::new()
            };
            let button = egui::Button::new(text)
                .shortcut_text(key)
                .selected((state.speed - speed).abs() < 1e-9);
            if ui.add(button).clicked() {
                out.push(Cmd::SetSpeed(speed));
                ui.close();
            }
        }
        let faster = keymap::shortcut(Cmd::Speed(1));
        let slower = keymap::shortcut(Cmd::Speed(-1));
        if !faster.is_empty() || !slower.is_empty() {
            ui.separator();
            let line = match (faster.is_empty(), slower.is_empty()) {
                (false, false) => tr!(
                    format!("{faster} faster, {slower} slower"),
                    format!("{faster} быстрее, {slower} медленнее")
                ),
                (false, true) => tr!(format!("{faster} faster"), format!("{faster} быстрее")),
                _ => tr!(format!("{slower} slower"), format!("{slower} медленнее")),
            };
            ui.weak(line);
        }
    });
}

/// The picture's shape: the file's or a standard one, the current marked.
pub(super) fn aspect_menu(
    ui: &mut egui::Ui,
    state: &State,
    current: crate::adjust::Aspect,
    out: &mut Vec<Cmd>,
) {
    ui.menu_button(tr!("Aspect ratio", "Пропорции"), |ui| {
        let video = video_size(state).is_some();
        for a in crate::adjust::Aspect::ALL {
            if ui
                .add_enabled(video, egui::RadioButton::new(current == a, a.label()))
                .clicked()
            {
                out.push(Cmd::SetAspect(a));
                ui.close();
            }
        }
    });
}

/// The picture's size: the window for 50 % to 200 % of the video, the
/// largest window without black bars, the window to the picture shown,
/// and fullscreen without black bars.
pub(super) fn zoom_menu(ui: &mut egui::Ui, state: &State, fill: bool, out: &mut Vec<Cmd>) {
    ui.menu_button(tr!("Zoom", "Масштаб"), |ui| {
        let video = video_size(state).is_some();
        let mut item = |ui: &mut egui::Ui, text: &str, selected: bool, cmd: Cmd| {
            let button = egui::Button::new(text)
                .shortcut_text(keymap::shortcut(cmd))
                .selected(selected);
            if ui.add_enabled(video, button).clicked() {
                out.push(cmd);
                ui.close();
            }
        };
        for scale in [0.5, 1.0, 1.5, 2.0] {
            let text = format!("{:.0}%", scale * 100.0);
            item(ui, &text, false, Cmd::WindowScale(scale));
        }
        ui.separator();
        item(
            ui,
            tr!("Window to the screen", "Окно по экрану"),
            false,
            Cmd::FitScreen,
        );
        item(
            ui,
            tr!("Window to the picture", "Окно по размеру картинки"),
            false,
            Cmd::FitWindow,
        );
        ui.separator();
        item(
            ui,
            tr!(
                "Fullscreen without black bars (crops)",
                "Полный экран без чёрных полос (с обрезкой)"
            ),
            fill,
            Cmd::ToggleFill,
        );
    });
}

/// The titles of a disc (a file's editions), the one playing marked, when
/// there is more than one to choose (`editions::listed`); a click plays
/// one from its start.
pub(super) fn editions_menu(ui: &mut egui::Ui, state: &State, out: &mut Vec<Cmd>) {
    let listed = crate::editions::listed(&state.editions, state.edition);
    if state.idle || listed.is_empty() {
        return;
    }
    let title = if crate::editions::of_disc(&state.editions) {
        tr!("Titles", "Титулы")
    } else {
        tr!("Editions", "Редакции")
    };
    let lang = crate::i18n::lang();
    ui.menu_button(title, |ui| {
        egui::ScrollArea::vertical()
            .max_height(420.0)
            .show(ui, |ui| {
                for e in listed {
                    if ui
                        .radio(state.edition == Some(e.id), e.label_in(lang))
                        .clicked()
                    {
                        out.push(Cmd::Edition(e.id));
                        ui.close();
                    }
                }
            });
    });
}

/// The chapters' submenu: the marks on the seek bar, then the chapters,
/// the playing one marked; a click goes to one.
pub(super) fn chapters_menu(ui: &mut egui::Ui, state: &State, marks: bool, out: &mut Vec<Cmd>) {
    ui.menu_button(tr!("Chapters", "Главы"), |ui| {
        let mut on = marks;
        if ui
            .checkbox(
                &mut on,
                tr!("Marks on the seek bar", "Метки на полосе перемотки"),
            )
            .clicked()
        {
            out.push(Cmd::ToggleChapterMarks);
        }
        ui.separator();
        if state.idle || state.chapters.is_empty() {
            ui.weak(tr!("No chapters in the file", "В файле нет глав"));
            return;
        }
        let current = state
            .time
            .and_then(|t| crate::chapters::current(&state.chapters, t));
        let long = state.duration.is_some_and(|d| d >= 3600.0);
        egui::ScrollArea::vertical()
            .max_height(420.0)
            .show(ui, |ui| {
                for (i, c) in state.chapters.iter().enumerate() {
                    let text = format!(
                        "{}. {}  ({})",
                        i + 1,
                        c.name(i + 1),
                        crate::format::time(Some(c.time), long)
                    );
                    if ui.radio(current == Some(i), text).clicked() {
                        out.push(Cmd::Chapter(i));
                        ui.close();
                    }
                }
            });
    });
}
