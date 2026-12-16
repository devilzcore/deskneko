//! Command-line options + persisted state (chosen skin, language and
//! "click-through"). State lives in `deskneko.ini`, next to the executable —
//! that is, in the folder where the user put the `.exe`.
//!
//! If the executable's folder is not writable (e.g. Program Files without
//! elevation), `save` fails and the caller warns; nothing is written elsewhere.

use std::env;
use std::fs;
use std::path::PathBuf;

use crate::i18n::{Lang, Msg};
use crate::sprites::{is_skin, SKINS};

pub const DEFAULT_SPEED: f64 = 10.0;
pub const DEFAULT_INTERVAL_MS: u32 = 100;
pub const STATE_FILE_NAME: &str = "deskneko.ini";

/// Modifiers for the global hotkeys. `Shift+letter` is how you type an
/// uppercase letter in any app: `RegisterHotKey` swallows the key and fires
/// the action (that was why the app "closed by itself" when typing `Q`).
/// So the default is `Win+Alt`, which does not exist in normal typing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hotkeys {
    WinAlt,
    Shift,
    Off,
}

impl Hotkeys {
    pub fn parse(value: &str) -> Option<Hotkeys> {
        match value {
            "win-alt" | "win_alt" | "winalt" => Some(Hotkeys::WinAlt),
            "shift" => Some(Hotkeys::Shift),
            "off" | "none" => Some(Hotkeys::Off),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Hotkeys::WinAlt => "Win+Alt",
            Hotkeys::Shift => "Shift",
            Hotkeys::Off => "",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Options {
    pub skin: String,
    pub speed: f64,
    pub interval_ms: u32,
    pub scale: Option<f64>,
    pub click_through: bool,
    pub hotkeys: Hotkeys,
    pub lang: Lang,
    pub autostart: Option<bool>,
    pub help: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub skin: String,
    pub click_through: bool,
    pub lang: Lang,
}

impl Default for State {
    fn default() -> Self {
        Self {
            skin: SKINS[0].0.to_string(),
            // The cat sits on top of everything as decoration: by default the
            // mouse passes through. Dragging/clicking requires
            // `--no-click-through` (or unchecking it in the tray menu).
            click_through: true,
            lang: Lang::En,
        }
    }
}

impl State {
    pub fn path() -> Option<PathBuf> {
        let exe = env::current_exe().ok()?;
        Some(exe.parent()?.join(STATE_FILE_NAME))
    }

    /// Tolerant read: unknown key or invalid value falls back to the default.
    pub fn from_text(text: &str) -> State {
        let mut state = State::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "skin" if is_skin(value) => state.skin = value.to_string(),
                "click_through" => state.click_through = matches!(value, "1" | "true"),
                "lang" => {
                    if let Some(lang) = Lang::parse(value) {
                        state.lang = lang;
                    }
                }
                _ => {}
            }
        }
        state
    }

    pub fn to_text(&self) -> String {
        format!(
            "skin={}\nclick_through={}\nlang={}\n",
            self.skin,
            if self.click_through { 1 } else { 0 },
            self.lang.code()
        )
    }

    pub fn load() -> State {
        let Some(path) = Self::path() else {
            return State::default();
        };
        match fs::read_to_string(path) {
            Ok(text) => State::from_text(&text),
            Err(_) => State::default(),
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        let Some(path) = Self::path() else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "executable path unavailable",
            ));
        };
        fs::write(path, self.to_text())
    }
}

pub struct ParseOutcome {
    pub options: Options,
    pub warnings: Vec<Msg>,
}

impl Options {
    /// `args` already without the executable name.
    pub fn parse(args: impl IntoIterator<Item = String>, saved: &State) -> ParseOutcome {
        let mut o = Options {
            skin: saved.skin.clone(),
            speed: DEFAULT_SPEED,
            interval_ms: DEFAULT_INTERVAL_MS,
            scale: None,
            click_through: saved.click_through,
            hotkeys: Hotkeys::WinAlt,
            lang: saved.lang,
            autostart: None,
            help: false,
        };
        let mut warnings = Vec::new();
        let mut it = args.into_iter();

        while let Some(arg) = it.next() {
            match arg.as_str() {
                "--skin" | "-s" => match it.next() {
                    Some(v) if is_skin(&v) => o.skin = v,
                    Some(v) => warnings.push(Msg::UnknownSkin {
                        value: v,
                        using: o.skin.clone(),
                    }),
                    None => warnings.push(Msg::MissingValue { flag: arg }),
                },
                "--speed" => match it.next().map(|v| v.parse::<f64>()) {
                    Some(Ok(v)) if v > 0.0 && v <= 64.0 => o.speed = v,
                    _ => warnings.push(Msg::InvalidSpeed),
                },
                "--interval" => match it.next().map(|v| v.parse::<u32>()) {
                    Some(Ok(v)) if (16..=1000).contains(&v) => o.interval_ms = v,
                    _ => warnings.push(Msg::InvalidInterval),
                },
                "--scale" => match it.next().map(|v| v.parse::<f64>()) {
                    Some(Ok(v)) if (0.5..=4.0).contains(&v) => o.scale = Some(v),
                    _ => warnings.push(Msg::InvalidScale),
                },
                "--click-through" => o.click_through = true,
                "--no-click-through" => o.click_through = false,
                "--hotkeys" => match it.next().as_deref().and_then(Hotkeys::parse) {
                    Some(v) => o.hotkeys = v,
                    None => warnings.push(Msg::InvalidHotkeys),
                },
                "--lang" => match it.next().as_deref().and_then(Lang::parse) {
                    Some(v) => o.lang = v,
                    None => warnings.push(Msg::InvalidLang),
                },
                "--autostart" => o.autostart = Some(true),
                "--remove-autostart" => o.autostart = Some(false),
                "--help" | "-h" => o.help = true,
                other => warnings.push(Msg::UnknownArg {
                    arg: other.to_string(),
                }),
            }
        }

        ParseOutcome {
            options: o,
            warnings,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Options {
        Options::parse(args.iter().map(|s| s.to_string()), &State::default()).options
    }

    fn warnings(args: &[&str]) -> Vec<Msg> {
        Options::parse(args.iter().map(|s| s.to_string()), &State::default()).warnings
    }

    #[test]
    fn default_values() {
        let o = parse(&[]);
        assert_eq!(o.skin, "classic");
        assert_eq!(o.speed, 10.0);
        assert_eq!(o.interval_ms, 100);
        // click-through on by default and English by default
        assert!(o.click_through);
        assert_eq!(o.lang, Lang::En);
        assert!(o.scale.is_none());
        assert_eq!(o.hotkeys, Hotkeys::WinAlt);
    }

    #[test]
    fn simple_flags() {
        let o = parse(&[
            "--skin",
            "dog",
            "--speed",
            "15",
            "--scale",
            "2",
            "--no-click-through",
            "--lang",
            "pt-br",
        ]);
        assert_eq!(o.skin, "dog");
        assert_eq!(o.speed, 15.0);
        assert_eq!(o.scale, Some(2.0));
        assert!(!o.click_through);
        assert_eq!(o.lang, Lang::PtBr);
        assert!(parse(&["--click-through"]).click_through);
    }

    #[test]
    fn invalid_values_fall_back_to_defaults() {
        let out = Options::parse(
            [
                "--skin",
                "inexistente",
                "--scale",
                "99",
                "--lang",
                "fr",
                "--speed",
            ]
            .iter()
            .map(|s| s.to_string()),
            &State::default(),
        );
        assert_eq!(out.options.skin, "classic");
        assert!(out.options.scale.is_none());
        assert_eq!(out.options.lang, Lang::En);
        assert_eq!(out.options.speed, DEFAULT_SPEED);
        assert_eq!(out.warnings.len(), 4);
    }

    #[test]
    fn hotkeys_are_configurable() {
        assert_eq!(parse(&["--hotkeys", "off"]).hotkeys, Hotkeys::Off);
        assert_eq!(parse(&["--hotkeys", "shift"]).hotkeys, Hotkeys::Shift);
        assert_eq!(parse(&["--hotkeys", "win-alt"]).hotkeys, Hotkeys::WinAlt);

        let out = warnings(&["--hotkeys", "ctrl"]);
        assert_eq!(out, vec![Msg::InvalidHotkeys]);
    }

    #[test]
    fn default_state_enables_click_through() {
        let s = State::default();
        assert!(s.click_through);
        assert_eq!(s.lang, Lang::En);
        assert_eq!(s.skin, "classic");
    }

    #[test]
    fn state_round_trip() {
        let s = State {
            skin: "pink".into(),
            click_through: false,
            lang: Lang::Es,
        };
        assert_eq!(State::from_text(&s.to_text()), s);
    }

    #[test]
    fn state_accepts_old_ini_without_lang() {
        // File from earlier versions: no `lang`, and click_through=0.
        let s = State::from_text("skin=dog\nclick_through=0\n");
        assert_eq!(s.skin, "dog");
        assert!(!s.click_through);
        assert_eq!(s.lang, Lang::En);
    }

    #[test]
    fn state_lives_next_to_the_exe() {
        let path = State::path().expect("state path");
        assert_eq!(path.file_name().unwrap(), STATE_FILE_NAME);
        let exe = env::current_exe().unwrap();
        assert_eq!(path.parent(), exe.parent());
    }

    #[test]
    fn saved_language_is_preserved() {
        let saved = State {
            skin: "classic".into(),
            click_through: true,
            lang: Lang::PtBr,
        };
        let out = Options::parse(["--skin", "dog"].iter().map(|s| s.to_string()), &saved);
        assert_eq!(out.options.lang, Lang::PtBr);
    }
}
