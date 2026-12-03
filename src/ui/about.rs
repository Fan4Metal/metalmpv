//! The About dialog: icon, name, version, a short description, the author
//! with one row of links (the homepage, the program's licence, the others'
//! in the Licenses window), the engine with the licence notice (the GPL
//! v3's "Appropriate Legal Notices": the program goes with libmpv), and
//! where the settings are kept. The language and the update check are in
//! the settings only.
//!
//! Groups parted by lines, one colour a role: the text plain, the notes
//! weak, the links as links (the family's About, as the skill describes it).

use egui::{Key, Ui};

use super::licenses::LicensesView;
use crate::input::Cmd;

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const LICENSE: &str = env!("CARGO_PKG_LICENSE");
/// Cargo joins several authors with `:`.
const AUTHORS: &str = env!("CARGO_PKG_AUTHORS");
/// The home of mpv, whose library plays everything.
const MPV_URL: &str = "https://mpv.io";
/// Displayed icon size in points.
const ICON: f32 = 64.0;
/// The dialog's width in points: the description fits on one line in both
/// languages.
const WIDTH: f32 = 380.0;
/// The space between the groups and the lines that part them.
const GAP: f32 = 8.0;
/// Between the links of a row.
const DOT: &str = "·";

#[derive(Default)]
pub struct AboutDialog {
    pub open: bool,
    /// Opened this frame: the key that opened it must not close it.
    pub fresh: bool,
    icon: super::IconCache,
    /// The Licenses window is shown in place of the dialog; closed, it
    /// gives way to the dialog again.
    licenses: Option<LicensesView>,
}

impl AboutDialog {
    pub fn toggle(&mut self) {
        self.open = !self.open;
        self.fresh = self.open;
    }

    /// Draws the dialog while it is open; closes it on the cross, Esc,
    /// Enter or a click outside.
    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        if let Some(view) = &mut self.licenses {
            if view.show(ctx) {
                self.licenses = None;
                self.fresh = true;
            }
            return;
        }
        let fresh = std::mem::take(&mut self.fresh);
        let mut show_licenses = None;
        let icon = super::app_icon(ctx, ICON, &mut self.icon);
        let modal = egui::Modal::new(egui::Id::new("about")).show(ctx, |ui| {
            ui.set_width(WIDTH);
            // The cross in the top right corner, over the centred content
            // (a child Ui takes no room in the layout).
            let corner = egui::Rect::from_min_size(
                egui::pos2(ui.max_rect().right() - 24.0, ui.cursor().top()),
                egui::vec2(24.0, 24.0),
            );
            let closed =
                super::close_cross(&mut ui.new_child(egui::UiBuilder::new().max_rect(corner)));
            ui.vertical_centered(|ui| {
                ui.add_space(4.0);
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(ICON, ICON), egui::Sense::hover());
                super::paint_icon(ui.painter(), &icon, rect.center(), egui::Color32::WHITE);
                ui.add_space(6.0);
                ui.heading(crate::APP_NAME);
                ui.weak(tr!(
                    format!("Version {}", crate::VERSION),
                    format!("Версия {}", crate::VERSION)
                ));
                ui.add_space(GAP);
                // One sentence, the same as Cargo.toml's description and
                // the README tagline; the Russian one is written by hand.
                ui.label(tr!(
                    "A fast video player for Windows built on libmpv.",
                    "Быстрый видеоплеер для Windows на основе libmpv."
                ));
                part(ui);
                let authors = authors();
                if !authors.is_empty() {
                    ui.label(tr!(
                        format!("Author: {authors}"),
                        format!("Автор: {authors}")
                    ));
                    ui.add_space(2.0);
                }
                match links(ui) {
                    Some(Link::Homepage) => open_url(REPOSITORY),
                    Some(Link::License) => show_licenses = Some(LicensesView::default()),
                    Some(Link::ThirdParty) => show_licenses = Some(LicensesView::third_party()),
                    None => {}
                }
                part(ui);
                engine(ui);
                part(ui);
                settings_place(ui);
                ui.add_space(4.0);
            });
            closed
        });
        let closed = modal.inner
            || (!fresh
                && (ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Enter))
                    || modal.should_close()));
        if show_licenses.is_some() {
            self.licenses = show_licenses;
        } else if closed {
            self.open = false;
        }
    }
}

/// The authors' names, by commas. Names only: an author given as
/// `Name <e-mail>` keeps the address out of the window.
fn authors() -> String {
    AUTHORS
        .split(':')
        .map(|a| a.split('<').next().unwrap_or(a).trim())
        .filter(|a| !a.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

fn open_url(url: &str) {
    if !crate::win::shell_open(url) {
        log::warn!("could not open {url}");
    }
}

/// The line between two groups, with room on either side.
fn part(ui: &mut Ui) {
    ui.add_space(GAP);
    ui.separator();
    ui.add_space(GAP);
}

/// A link of the dialog's row of links.
enum Link {
    Homepage,
    License,
    ThirdParty,
}

/// The homepage, the program's licence and the others' on one line,
/// centred, a dot between them; the one clicked.
fn links(ui: &mut Ui) -> Option<Link> {
    let mut items = Vec::new();
    if !REPOSITORY.is_empty() {
        items.push((Link::Homepage, tr!("Homepage", "Сайт проекта").to_owned()));
    }
    if !LICENSE.is_empty() {
        items.push((
            Link::License,
            tr!(format!("{LICENSE} License"), format!("Лицензия {LICENSE}")),
        ));
    }
    items.push((
        Link::ThirdParty,
        tr!("Third-party licenses…", "Сторонние лицензии…").to_owned(),
    ));
    // A row is laid out from the left: it is given its own width, which
    // the centred column then centres.
    let font = egui::TextStyle::Body.resolve(ui.style());
    let width = |text: &str| {
        ui.painter()
            .layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::WHITE)
            .size()
            .x
    };
    let space = ui.spacing().item_spacing.x;
    let texts: f32 = items.iter().map(|(_, text)| width(text)).sum();
    let dots = (items.len() - 1) as f32 * (width(DOT) + 2.0 * space);
    let size = egui::vec2(texts + dots, ui.spacing().interact_size.y);
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let mut clicked = None;
    ui.allocate_ui_with_layout(size, layout, |ui| {
        for (i, (link, text)) in items.into_iter().enumerate() {
            if i > 0 {
                ui.weak(DOT);
            }
            let response = ui.link(text);
            let response = match link {
                Link::Homepage => response.on_hover_text(REPOSITORY),
                _ => response,
            };
            if response.clicked() {
                clicked = Some(link);
            }
        }
    });
    clicked
}

/// The engine: the client API of the DLL found (or why none was), a link
/// to mpv's home, and the licence the program goes under with it.
fn engine(ui: &mut Ui) {
    let engine = match crate::mpv::sys::api() {
        Ok(api) => {
            let v = crate::mpv::sys::api_version(api);
            tr!(
                format!("Plays with libmpv (client API {v})"),
                format!("Воспроизведение: libmpv (API {v})")
            )
        }
        Err(_) => tr!("libmpv is not loaded".into(), "libmpv не загружена".into()),
    };
    if ui.link(engine).on_hover_text(MPV_URL).clicked() {
        open_url(MPV_URL);
    }
    ui.weak(tr!(
        "Distributed with libmpv under the GNU GPL v3, without any warranty.",
        "Распространяется вместе с libmpv на условиях GNU GPL v3, без каких-либо гарантий."
    ));
}

/// Where the settings are kept and the key that opens them, weak, the
/// file's path in the tooltip.
fn settings_place(ui: &mut Ui) {
    let stored = crate::settings::location();
    let name = crate::keymap::with_key(tr!("Settings", "Настройки"), Cmd::Settings);
    let place = ui.weak(if stored.portable {
        tr!(
            format!("{name} are kept next to the program (portable)"),
            format!("{name} хранятся рядом с программой (портативно)")
        )
    } else {
        tr!(
            format!("{name} are kept in the user profile"),
            format!("{name} хранятся в профиле пользователя")
        )
    });
    match &stored.file {
        Some(path) => place.on_hover_text(path.display().to_string()),
        None => place.on_hover_text(tr!("Settings are not saved", "Настройки не сохраняются")),
    };
}
