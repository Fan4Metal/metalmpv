//! The editions of the playing file, from mpv's `edition-list`: a DVD's or
//! Blu-ray's titles (mpv gives each as an edition named "title: 27
//! (00:43:03.400)", and the disc's menu as one more, "Disc Menu"), or a
//! Matroska file's editions. The context menu's **Titles** (**Editions**)
//! lists them; choosing one sets mpv's `edition`, which switches in place
//! (setting `current-edition` changed nothing on a disc).

use crate::i18n::Lang;
use crate::mpv::Value;

#[derive(Clone, Debug, PartialEq)]
pub struct Edition {
    /// mpv's id (`edition`), from 0.
    pub id: i64,
    /// A disc's title: its number on the disc and its length in seconds,
    /// from its name.
    pub disc: Option<(i64, f64)>,
    /// A Matroska edition's name.
    pub name: Option<String>,
}

/// A disc's titles shorter than this are left out of the menu: logos and
/// pieces of its menus, a second or so each (35 of 82 on one DVD).
pub const MIN_TITLE: f64 = 10.0;

/// The editions of an `edition-list` value. A disc's menu is left out: it
/// is not a title to play here.
pub fn from_value(list: &Value) -> Vec<Edition> {
    let all: Vec<Edition> = list
        .list()
        .iter()
        .filter_map(|e| {
            let id = e.get("id")?.int()?;
            let name = e
                .get("title")
                .and_then(Value::string)
                .map(str::trim)
                .filter(|t| !t.is_empty());
            Some(Edition {
                id,
                disc: name.and_then(disc_title),
                name: name.map(str::to_owned),
            })
        })
        .collect();
    let disc = all.iter().any(|e| e.disc.is_some());
    all.into_iter()
        .filter(|e| !disc || e.disc.is_some())
        .collect()
}

/// The number and the length a disc title's name gives: "title: 27
/// (00:43:03.400)".
fn disc_title(name: &str) -> Option<(i64, f64)> {
    let rest = name.strip_prefix("title: ")?;
    let (number, time) = rest.split_once(" (")?;
    let time = time.strip_suffix(')')?;
    let mut seconds = 0.0;
    for part in time.split(':') {
        seconds = seconds * 60.0 + part.parse::<f64>().ok()?;
    }
    Some((number.trim().parse().ok()?, seconds))
}

/// Whether they are a disc's titles (the menu is **Titles**), else a
/// file's editions (**Editions**).
pub fn of_disc(editions: &[Edition]) -> bool {
    editions.iter().any(|e| e.disc.is_some())
}

/// The editions the menu lists: a disc's titles of [`MIN_TITLE`] or more,
/// and the one playing whatever its length; none when that leaves one.
pub fn listed(editions: &[Edition], current: Option<i64>) -> Vec<&Edition> {
    let listed: Vec<&Edition> = editions
        .iter()
        .filter(|e| match e.disc {
            Some((_, length)) => length >= MIN_TITLE || Some(e.id) == current,
            None => true,
        })
        .collect();
    if listed.len() > 1 { listed } else { Vec::new() }
}

impl Edition {
    /// The menu's line: a disc's title by its number and length ("27.
    /// 43:03"), an edition by its number and name.
    pub fn label_in(&self, lang: Lang) -> String {
        match (&self.disc, &self.name) {
            (Some((number, length)), _) => format!(
                "{number}.  {}",
                crate::format::time(Some(*length), *length >= 3600.0)
            ),
            (None, Some(name)) => format!("{}. {name}", self.id + 1),
            (None, None) => match lang {
                Lang::En => format!("Edition {}", self.id + 1),
                Lang::Ru => format!("Редакция {}", self.id + 1),
            },
        }
    }

    /// The on-screen line when it is chosen: "[ Title 27 (43:03) ]".
    pub fn osd_in(&self, lang: Lang) -> String {
        match (&self.disc, &self.name, lang) {
            (Some((n, length)), _, l) => {
                let time = crate::format::time(Some(*length), *length >= 3600.0);
                match l {
                    Lang::En => format!("[ Title {n} ({time}) ]"),
                    Lang::Ru => format!("[ Титул {n} ({time}) ]"),
                }
            }
            (None, Some(name), Lang::En) => format!("[ Edition {}: {name} ]", self.id + 1),
            (None, Some(name), Lang::Ru) => format!("[ Редакция {}: {name} ]", self.id + 1),
            (None, None, Lang::En) => format!("[ Edition {} ]", self.id + 1),
            (None, None, Lang::Ru) => format!("[ Редакция {} ]", self.id + 1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: i64, title: &str) -> Value {
        Value::Map(vec![
            ("id".into(), Value::Int(id)),
            ("title".into(), Value::Str(title.into())),
            ("default".into(), Value::Flag(false)),
        ])
    }

    #[test]
    fn a_discs_titles() {
        // As mpv gave them for a DVD: titles, logos, the menu.
        let list = Value::List(vec![
            entry(0, "title: 1 (00:00:01.200)"),
            entry(1, "title: 2 (00:41:12.320)"),
            entry(2, "title: 3 (00:43:03.400)"),
            entry(3, "title: 4 (01:18:26.500)"),
            entry(4, "Disc Menu"),
        ]);
        let editions = from_value(&list);
        assert_eq!(editions.len(), 4);
        assert!(of_disc(&editions));
        assert_eq!(editions[2].disc, Some((3, 2583.4)));
        let listed = listed(&editions, Some(2));
        assert_eq!(
            listed.iter().map(|e| e.id).collect::<Vec<_>>(),
            [1, 2, 3],
            "the logo is left out"
        );
        assert_eq!(editions[2].label_in(Lang::En), "3.  43:03");
        assert_eq!(editions[3].label_in(Lang::En), "4.  1:18:26");
        assert_eq!(editions[2].osd_in(Lang::Ru), "[ Титул 3 (43:03) ]");
        // The logo playing is listed.
        assert_eq!(super::listed(&editions, Some(0)).len(), 4);
    }

    #[test]
    fn a_files_editions() {
        let list = Value::List(vec![entry(0, "Theatrical"), entry(1, "")]);
        let editions = from_value(&list);
        assert!(!of_disc(&editions));
        assert_eq!(listed(&editions, Some(0)).len(), 2);
        assert_eq!(editions[0].label_in(Lang::En), "1. Theatrical");
        assert_eq!(editions[1].label_in(Lang::Ru), "Редакция 2");
        assert_eq!(editions[0].osd_in(Lang::En), "[ Edition 1: Theatrical ]");
        // One edition, or one title left: no menu.
        let one = from_value(&Value::List(vec![entry(0, "title: 1 (00:40:00.000)")]));
        assert!(listed(&one, Some(0)).is_empty());
    }
}
