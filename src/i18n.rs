//! Interface strings in English (default), Portuguese (Brazil) and Spanish.
//!
//! Everything the user reads — tray menu, `--help`, CLI warnings and runtime
//! errors — comes from here, so the language chosen in `--lang` (or in the
//! tray menu) is honored end to end.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    PtBr,
    Es,
}

impl Lang {
    pub const ALL: [Lang; 3] = [Lang::En, Lang::PtBr, Lang::Es];

    pub fn parse(value: &str) -> Option<Lang> {
        let v = value.trim().to_lowercase();
        match v.as_str() {
            "en" | "en-us" | "en-gb" | "english" => Some(Lang::En),
            "pt" | "pt-br" | "pt_br" | "ptbr" | "portugues" | "português" => Some(Lang::PtBr),
            "es" | "es-es" | "es-419" | "spanish" | "espanol" | "español" => Some(Lang::Es),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::PtBr => "pt-br",
            Lang::Es => "es",
        }
    }

    /// Language name in its own language, for the tray submenu.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::PtBr => "Português (Brasil)",
            Lang::Es => "Español",
        }
    }
}

/// Dynamic interface messages. Translation happens in `text(lang)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Msg {
    // tray
    TrayTip,
    MenuSleep,
    MenuWake,
    MenuClickThrough,
    MenuLanguage,
    MenuQuit,

    // actions (used in the unavailable-hotkey warning)
    ActionSleep,
    ActionNextSkin,
    ActionClickThrough,
    ActionQuit,
    HotkeyUnavailable { combo: String, action: String },
    HookUnavailable,

    // runtime errors
    DibRecreateFailed { dpi: u32 },
    ErrRegisterClass,
    ErrGetDc,
    ErrCreateCompatibleDc,
    ErrCreateDibSection,
    ErrCreateWindow,
    StateSaveFailed { path: String, error: String },

    // CLI warnings
    UnknownSkin { value: String, using: String },
    MissingValue { flag: String },
    InvalidSpeed,
    InvalidInterval,
    InvalidScale,
    InvalidHotkeys,
    InvalidLang,
    UnknownArg { arg: String },

    // autostart
    AutostartEnabled { path: String },
    AutostartRemoved,
    AutostartOpenFailed { status: u32 },
    AutostartExeFailed { error: String },
    AutostartSetFailed { status: u32 },
    AutostartDeleteFailed { status: u32 },
}

impl Msg {
    pub fn text(&self, lang: Lang) -> String {
        match self {
            Msg::TrayTip => match lang {
                Lang::En => "deskneko - the cat that chases the mouse".into(),
                Lang::PtBr => "deskneko - o gato que persegue o mouse".into(),
                Lang::Es => "deskneko - el gato que persigue el ratón".into(),
            },
            Msg::MenuSleep => match lang {
                Lang::En => "Sleep".into(),
                Lang::PtBr => "Dormir".into(),
                Lang::Es => "Dormir".into(),
            },
            Msg::MenuWake => match lang {
                Lang::En => "Wake up".into(),
                Lang::PtBr => "Acordar".into(),
                Lang::Es => "Despertar".into(),
            },
            Msg::MenuClickThrough => match lang {
                Lang::En => "Mouse passes through the cat".into(),
                Lang::PtBr => "O mouse atravessa o gato".into(),
                Lang::Es => "El ratón atraviesa al gato".into(),
            },
            Msg::MenuLanguage => match lang {
                Lang::En => "Language".into(),
                Lang::PtBr => "Idioma".into(),
                Lang::Es => "Idioma".into(),
            },
            Msg::MenuQuit => match lang {
                Lang::En => "Quit".into(),
                Lang::PtBr => "Sair".into(),
                Lang::Es => "Salir".into(),
            },
            Msg::ActionSleep => match lang {
                Lang::En => "sleep/wake".into(),
                Lang::PtBr => "dormir/acordar".into(),
                Lang::Es => "dormir/despertar".into(),
            },
            Msg::ActionNextSkin => match lang {
                Lang::En => "next skin".into(),
                Lang::PtBr => "próxima skin".into(),
                Lang::Es => "siguiente skin".into(),
            },
            Msg::ActionClickThrough => "click-through".into(),
            Msg::ActionQuit => match lang {
                Lang::En => "quit".into(),
                Lang::PtBr => "sair".into(),
                Lang::Es => "salir".into(),
            },
            Msg::HotkeyUnavailable { combo, action } => match lang {
                Lang::En => format!("hotkey {combo} ({action}) is unavailable; use the tray menu"),
                Lang::PtBr => {
                    format!("atalho {combo} ({action}) indisponível; use o menu da bandeja")
                }
                Lang::Es => format!(
                    "el atajo {combo} ({action}) no está disponible; usa el menú de la bandeja"
                ),
            },
            Msg::HookUnavailable => match lang {
                Lang::En => "mouse hook unavailable, falling back to GetCursorPos".into(),
                Lang::PtBr => "hook de mouse indisponível, usando GetCursorPos".into(),
                Lang::Es => "hook de ratón no disponible, usando GetCursorPos".into(),
            },
            Msg::DibRecreateFailed { dpi } => match lang {
                Lang::En => format!("failed to recreate the DIB for DPI {dpi}"),
                Lang::PtBr => format!("falha ao recriar o DIB para DPI {dpi}"),
                Lang::Es => format!("no se pudo recrear el DIB para DPI {dpi}"),
            },
            Msg::ErrRegisterClass => match lang {
                Lang::En => "RegisterClassExW failed".into(),
                Lang::PtBr => "RegisterClassExW falhou".into(),
                Lang::Es => "RegisterClassExW falló".into(),
            },
            Msg::ErrGetDc => match lang {
                Lang::En => "GetDC failed".into(),
                Lang::PtBr => "GetDC falhou".into(),
                Lang::Es => "GetDC falló".into(),
            },
            Msg::ErrCreateCompatibleDc => match lang {
                Lang::En => "CreateCompatibleDC failed".into(),
                Lang::PtBr => "CreateCompatibleDC falhou".into(),
                Lang::Es => "CreateCompatibleDC falló".into(),
            },
            Msg::ErrCreateDibSection => match lang {
                Lang::En => "CreateDIBSection failed".into(),
                Lang::PtBr => "CreateDIBSection falhou".into(),
                Lang::Es => "CreateDIBSection falló".into(),
            },
            Msg::ErrCreateWindow => match lang {
                Lang::En => "CreateWindowExW failed".into(),
                Lang::PtBr => "CreateWindowExW falhou".into(),
                Lang::Es => "CreateWindowExW falló".into(),
            },
            Msg::StateSaveFailed { path, error } => match lang {
                Lang::En => format!("could not save settings to {path}: {error}"),
                Lang::PtBr => format!("não foi possível salvar as opções em {path}: {error}"),
                Lang::Es => format!("no se pudo guardar la configuración en {path}: {error}"),
            },
            Msg::UnknownSkin { value, using } => match lang {
                Lang::En => format!("unknown skin: {value} (using {using})"),
                Lang::PtBr => format!("skin desconhecida: {value} (usando {using})"),
                Lang::Es => format!("skin desconocida: {value} (usando {using})"),
            },
            Msg::MissingValue { flag } => match lang {
                Lang::En => format!("{flag} needs a value"),
                Lang::PtBr => format!("{flag} precisa de um valor"),
                Lang::Es => format!("{flag} necesita un valor"),
            },
            Msg::InvalidSpeed => match lang {
                Lang::En => "--speed expects a number between 0 and 64".into(),
                Lang::PtBr => "--speed espera um número entre 0 e 64".into(),
                Lang::Es => "--speed espera un número entre 0 y 64".into(),
            },
            Msg::InvalidInterval => match lang {
                Lang::En => "--interval expects milliseconds (16..=1000)".into(),
                Lang::PtBr => "--interval espera milissegundos (16..=1000)".into(),
                Lang::Es => "--interval espera milisegundos (16..=1000)".into(),
            },
            Msg::InvalidScale => match lang {
                Lang::En => "--scale expects a number between 0.5 and 4".into(),
                Lang::PtBr => "--scale espera um número entre 0.5 e 4".into(),
                Lang::Es => "--scale espera un número entre 0.5 y 4".into(),
            },
            Msg::InvalidHotkeys => match lang {
                Lang::En => "--hotkeys expects win-alt | shift | off".into(),
                Lang::PtBr => "--hotkeys espera win-alt | shift | off".into(),
                Lang::Es => "--hotkeys espera win-alt | shift | off".into(),
            },
            Msg::InvalidLang => match lang {
                Lang::En => "--lang expects en | pt-br | es".into(),
                Lang::PtBr => "--lang espera en | pt-br | es".into(),
                Lang::Es => "--lang espera en | pt-br | es".into(),
            },
            Msg::UnknownArg { arg } => match lang {
                Lang::En => format!("unknown argument: {arg}"),
                Lang::PtBr => format!("argumento desconhecido: {arg}"),
                Lang::Es => format!("argumento desconocido: {arg}"),
            },
            Msg::AutostartEnabled { path } => match lang {
                Lang::En => format!("autostart enabled: {path}"),
                Lang::PtBr => format!("inicialização automática ativada: {path}"),
                Lang::Es => format!("inicio automático activado: {path}"),
            },
            Msg::AutostartRemoved => match lang {
                Lang::En => "autostart removed".into(),
                Lang::PtBr => "inicialização automática removida".into(),
                Lang::Es => "inicio automático eliminado".into(),
            },
            Msg::AutostartOpenFailed { status } => match lang {
                Lang::En => format!("could not open the Run key (error {status})"),
                Lang::PtBr => format!("não foi possível abrir a chave Run (erro {status})"),
                Lang::Es => format!("no se pudo abrir la clave Run (error {status})"),
            },
            Msg::AutostartExeFailed { error } => match lang {
                Lang::En => format!("current_exe failed: {error}"),
                Lang::PtBr => format!("current_exe falhou: {error}"),
                Lang::Es => format!("current_exe falló: {error}"),
            },
            Msg::AutostartSetFailed { status } => match lang {
                Lang::En => format!("RegSetValueExW failed (error {status})"),
                Lang::PtBr => format!("RegSetValueExW falhou (erro {status})"),
                Lang::Es => format!("RegSetValueExW falló (error {status})"),
            },
            Msg::AutostartDeleteFailed { status } => match lang {
                Lang::En => format!("RegDeleteValueW failed (error {status})"),
                Lang::PtBr => format!("RegDeleteValueW falhou (erro {status})"),
                Lang::Es => format!("RegDeleteValueW falló (error {status})"),
            },
        }
    }
}

/// `--help` text, in the chosen language.
pub fn help(lang: Lang) -> &'static str {
    match lang {
        Lang::En => HELP_EN,
        Lang::PtBr => HELP_PT_BR,
        Lang::Es => HELP_ES,
    }
}

const HELP_EN: &str = "\
deskneko — the cat that chases the mouse on your desktop

USAGE:
  deskneko [options]

OPTIONS:
  -s, --skin <id>        classic | dog | tora | maia | vaporwave | pink
      --speed <px>       pixels per tick (default 10)
      --interval <ms>    tick interval (default 100)
      --scale <factor>   cat size (default: monitor DPI)
      --click-through    the mouse passes through the cat (default)
      --no-click-through the cat can be dragged and double-clicked again
      --hotkeys <mode>   win-alt (default) | shift | off
      --lang <code>      en (default) | pt-br | es
      --autostart        register the app to start with Windows
      --remove-autostart remove the startup entry
  -h, --help             show this help

GLOBAL HOTKEYS (default Win+Alt):
  Win+Alt+Z   sleep / wake up
  Win+Alt+X   next skin
  Win+Alt+C   toggle click-through
  Win+Alt+Q   quit

  `--hotkeys shift` goes back to Shift+Z/X/C/Q, but beware: those hotkeys
  swallow the typed capital letter in any app (Shift+Q would quit the cat
  while you type). `--hotkeys off` disables them; the tray icon still works.

TRAY ICON:
  right click   menu (skins, sleep, click-through, language, quit)
  double click  sleep / wake up
";

const HELP_PT_BR: &str = "\
deskneko — o gato que persegue o mouse na área de trabalho

USO:
  deskneko [opções]

OPÇÕES:
  -s, --skin <id>        classic | dog | tora | maia | vaporwave | pink
      --speed <px>       pixels por tick (padrão 10)
      --interval <ms>    intervalo do tick (padrão 100)
      --scale <fator>    tamanho do gato (padrão: DPI do monitor)
      --click-through    o mouse atravessa o gato (padrão)
      --no-click-through o gato volta a poder ser arrastado e clicado
      --hotkeys <modo>   win-alt (padrão) | shift | off
      --lang <código>    en (padrão) | pt-br | es
      --autostart        registra o app para abrir com o Windows
      --remove-autostart remove o registro de inicialização
  -h, --help             mostra esta ajuda

ATALHOS GLOBAIS (padrão Win+Alt):
  Win+Alt+Z   dormir / acordar
  Win+Alt+X   próxima skin
  Win+Alt+C   ligar/desligar click-through
  Win+Alt+Q   sair

  `--hotkeys shift` volta para Shift+Z/X/C/Q, mas cuidado: esses atalhos
  engolem a maiúscula digitada em qualquer app (Shift+Q fecharia o gato
  enquanto você escreve). `--hotkeys off` desliga tudo; a bandeja continua.

ÍCONE NA BANDEJA:
  clique direito   menu (skins, dormir, click-through, idioma, sair)
  duplo clique     dorme / acorda
";

const HELP_ES: &str = "\
deskneko — el gato que persigue el ratón en tu escritorio

USO:
  deskneko [opciones]

OPCIONES:
  -s, --skin <id>        classic | dog | tora | maia | vaporwave | pink
      --speed <px>       píxeles por tick (por defecto 10)
      --interval <ms>    intervalo del tick (por defecto 100)
      --scale <factor>   tamaño del gato (por defecto: DPI del monitor)
      --click-through    el ratón atraviesa al gato (por defecto)
      --no-click-through el gato se puede arrastrar y clicar de nuevo
      --hotkeys <modo>   win-alt (por defecto) | shift | off
      --lang <código>    en (por defecto) | pt-br | es
      --autostart        registra la app para iniciar con Windows
      --remove-autostart quita el registro de inicio
  -h, --help             muestra esta ayuda

ATAJOS GLOBALES (por defecto Win+Alt):
  Win+Alt+Z   dormir / despertar
  Win+Alt+X   siguiente skin
  Win+Alt+C   activar/desactivar click-through
  Win+Alt+Q   salir

  `--hotkeys shift` vuelve a Shift+Z/X/C/Q, pero cuidado: esos atajos se
  comen la mayúscula escrita en cualquier app (Shift+Q cerraría el gato
  mientras escribes). `--hotkeys off` los desactiva; la bandeja sigue.

ICONO DE LA BANDEJA:
  clic derecho   menú (skins, dormir, click-through, idioma, salir)
  doble clic     dormir / despertar
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_by_code() {
        assert_eq!(Lang::parse("en"), Some(Lang::En));
        assert_eq!(Lang::parse("PT-BR"), Some(Lang::PtBr));
        assert_eq!(Lang::parse("pt_br"), Some(Lang::PtBr));
        assert_eq!(Lang::parse("es"), Some(Lang::Es));
        assert_eq!(Lang::parse("fr"), None);
    }

    #[test]
    fn all_messages_have_non_empty_text() {
        let samples = [
            Msg::TrayTip,
            Msg::MenuSleep,
            Msg::MenuWake,
            Msg::MenuClickThrough,
            Msg::MenuLanguage,
            Msg::MenuQuit,
            Msg::HotkeyUnavailable {
                combo: "Win+Alt+Q".into(),
                action: "quit".into(),
            },
            Msg::HookUnavailable,
            Msg::UnknownSkin {
                value: "x".into(),
                using: "classic".into(),
            },
            Msg::StateSaveFailed {
                path: "p".into(),
                error: "e".into(),
            },
        ];
        for lang in Lang::ALL {
            assert!(!help(lang).is_empty());
            for msg in &samples {
                assert!(!msg.text(lang).is_empty());
            }
        }
    }

    #[test]
    fn help_changes_with_language() {
        assert!(help(Lang::En).contains("OPTIONS"));
        assert!(help(Lang::PtBr).contains("OPÇÕES"));
        assert!(help(Lang::Es).contains("OPCIONES"));
    }
}
