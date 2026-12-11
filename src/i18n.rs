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

/// A moment (seconds since the epoch) as the system writes a date and a
/// time in the current language: "Dec 11, 2026 at 5:51 PM".
#[cfg(target_os = "macos")]
pub fn date_label(secs: u64) -> String {
    use objc2::AnyThread;
    use objc2_foundation::{NSDate, NSDateFormatter, NSDateFormatterStyle, NSLocale, NSString};
    let f = NSDateFormatter::new();
    let id = match current() {
        Lang::En => "en",
        Lang::ZhHans => "zh-Hans",
    };
    f.setLocale(Some(&NSLocale::initWithLocaleIdentifier(
        NSLocale::alloc(),
        &NSString::from_str(id),
    )));
    f.setDateStyle(NSDateFormatterStyle::MediumStyle);
    f.setTimeStyle(NSDateFormatterStyle::ShortStyle);
    let date = NSDate::dateWithTimeIntervalSince1970(secs as f64);
    f.stringFromDate(&date).to_string()
}

/// A moment (seconds since the epoch), as a UTC date and time.
#[cfg(not(target_os = "macos"))]
pub fn date_label(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let (h, m) = ((secs % 86_400) / 3600, (secs % 3600) / 60);
    // Days to a civil date (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(mo <= 2);
    format!("{y}-{mo:02}-{d:02} {h:02}:{m:02}")
}
