//! The app's text in English (the source) and 简体中文. The English text is
//! the key: a string without a translation shows in English. The language
//! follows Settings, else the system's; the views are built again when it
//! changes, so every text takes it at once.

use std::{cell::Cell, collections::HashMap, fmt::Display, sync::OnceLock};

use serde::{Deserialize, Serialize};

/// The languages the app speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    ZhHans,
}

/// The language chosen in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LangPref {
    #[default]
    System,
    En,
    ZhHans,
}

impl LangPref {
    pub const ALL: [LangPref; 3] = [LangPref::System, LangPref::En, LangPref::ZhHans];

    /// Its name, in its own language (as the system lists languages).
    pub fn name(self) -> String {
        match self {
            LangPref::System => tr("System"),
            LangPref::En => "English".to_owned(),
            LangPref::ZhHans => "简体中文".to_owned(),
        }
    }

    /// The language to show for this choice and the system's language.
    pub fn resolve(self, system: &str) -> Lang {
        match self {
            LangPref::En => Lang::En,
            LangPref::ZhHans => Lang::ZhHans,
            LangPref::System if system.starts_with("zh") => Lang::ZhHans,
            LangPref::System => Lang::En,
        }
    }
}

thread_local! {
    static CURRENT: Cell<Lang> = const { Cell::new(Lang::En) };
}

/// Sets the language the texts are looked up in.
pub fn set(lang: Lang) {
    CURRENT.with(|c| c.set(lang));
}

pub fn current() -> Lang {
    CURRENT.with(Cell::get)
}

fn zh_hans() -> &'static HashMap<String, String> {
    static ZH: OnceLock<HashMap<String, String>> = OnceLock::new();
    ZH.get_or_init(|| {
        serde_json::from_str(include_str!("../locales/zh-Hans.json")).expect("zh-Hans.json parses")
    })
}

/// `text` in the current language.
pub fn tr(text: &str) -> String {
    match current() {
        Lang::En => text.to_owned(),
        Lang::ZhHans => zh_hans()
            .get(text)
            .cloned()
            .unwrap_or_else(|| text.to_owned()),
    }
}

/// `text` in the current language, its `{name}`s replaced by `args`.
pub fn trf(text: &str, args: &[(&str, &dyn Display)]) -> String {
    let mut out = tr(text);
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), &value.to_string());
    }
    out
}

/// “1 item”, “3 items”.
pub fn items(n: usize) -> String {
    if n == 1 {
        tr("1 item")
    } else {
        trf("{n} items", &[("n", &n)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_is_the_key_and_chinese_translates_it() {
        set(Lang::En);
        assert_eq!(tr("New Wall"), "New Wall");
        assert_eq!(items(1), "1 item");
        assert_eq!(items(3), "3 items");
        set(Lang::ZhHans);
        assert_eq!(tr("New Wall"), "新建墙");
        assert_eq!(items(3), "3 项");
        assert_eq!(trf("Delete “{name}”?", &[("name", &"A")]), "删除“A”？");
        // Without a translation, the English shows.
        assert_eq!(tr("Not a key"), "Not a key");
        set(Lang::En);
    }

    #[test]
    fn the_system_language_decides_unless_one_is_chosen() {
        assert_eq!(LangPref::System.resolve("zh-Hans-CN"), Lang::ZhHans);
        assert_eq!(LangPref::System.resolve("de-DE"), Lang::En);
        assert_eq!(LangPref::En.resolve("zh-Hans"), Lang::En);
    }

    #[test]
    fn every_placeholder_survives_translation() {
        for (en, zh) in zh_hans() {
            let names = |s: &str| {
                let mut v: Vec<String> = s
                    .split('{')
                    .skip(1)
                    .filter_map(|p| p.split_once('}').map(|x| x.0.to_owned()))
                    .collect();
                v.sort();
                v
            };
            assert_eq!(names(en), names(zh), "{en}");
        }
    }
}
