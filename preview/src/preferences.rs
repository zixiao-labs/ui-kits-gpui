//! Only the preview owns preferences. A library consumer never touches this file.
use super::{Mode, Preview, Style, Theme, palette::Custom};
use gpui::{App, Rgba, Window};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use ui::hex;

#[derive(Serialize, Deserialize)]
struct Preferences {
    style: String,
    local: Option<String>,
    mode: String,
    colors: Option<Colors>,
}

#[derive(Serialize, Deserialize)]
struct Colors {
    primary: String,
    secondary: String,
    radius: u8,
}

impl Colors {
    fn resolve(self) -> Option<Custom> {
        if self.radius > 32 {
            return None;
        }
        Some(Custom {
            primary: Rgba::try_from(self.primary.as_str()).ok()?.into(),
            secondary: Rgba::try_from(self.secondary.as_str()).ok()?.into(),
            radius: self.radius,
        })
    }
}

impl Preferences {
    fn load(path: &Path) -> io::Result<Self> {
        Ok(serde_json::from_slice(&fs::read(path)?)?)
    }

    fn save(&self, path: &Path) -> io::Result<()> {
        let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        fs::create_dir_all(dir)?;
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer_pretty(&mut file, self)?;
        file.persist(path)?;
        Ok(())
    }
}

impl Preview {
    pub fn restore(&mut self, path: PathBuf, window: &Window, cx: &mut App) {
        let saved = Preferences::load(&path);
        self.preferences = Some(path);
        let Ok(saved) = saved else {
            return;
        };
        let find = |id: &str| Style::ALL.into_iter().find(|style| style.id() == id);
        let Some(style) = find(&saved.style) else {
            return;
        };
        let mode = match saved.mode.as_str() {
            "dark" => Mode::Dark,
            "system" => window.appearance().into(),
            _ => Mode::Light,
        };
        self.follow_system = saved.mode == "system";
        self.playground.local = saved.local.as_deref().and_then(find);
        self.custom = saved.colors.and_then(Colors::resolve);
        self.apply_theme(style, mode, cx);
    }

    pub fn remember(&self, cx: &App) {
        let Some(path) = &self.preferences else {
            return;
        };
        let theme = Theme::current(cx);
        let prefs = Preferences {
            style: theme.style.id().into(),
            local: self.playground.local.map(|style| style.id().into()),
            mode: match (self.follow_system, theme.mode) {
                (true, _) => "system",
                (_, Mode::Dark) => "dark",
                (_, Mode::Light) => "light",
            }
            .into(),
            colors: self.custom.map(|c| Colors {
                primary: hex(c.primary),
                secondary: hex(c.secondary),
                radius: c.radius,
            }),
        };
        if let Err(err) = prefs.save(path) {
            eprintln!("无法保存主题偏好：{err}");
        }
    }
}
