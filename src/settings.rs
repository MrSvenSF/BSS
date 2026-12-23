use crate::model::{FIELDS, HOMES, LISTS, STEPS};
use std::{fs, path::PathBuf};
#[derive(Clone, PartialEq, Debug)]
pub struct Settings {
    pub selected: [usize; 2],
    pub enabled: [bool; 4],
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            selected: [0, 0],
            enabled: [true; 4],
        }
    }
}
impl Settings {
    pub fn path() -> Option<PathBuf> {
        Some(
            PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
                .join("BSS")
                .join("settings.txt"),
        )
    }
    pub fn parse(text: &str) -> Self {
        let mut settings = Self::default();
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            if let Some(i) = ["Field", "Home"].iter().position(|k| *k == key) {
                settings.selected[i] = LISTS[i]
                    .iter()
                    .position(|v| *v == value)
                    .unwrap_or_default();
            } else if let Some(i) = STEPS.iter().position(|k| *k == key) {
                if let Ok(checked) = value.parse() {
                    settings.enabled[i] = checked;
                }
            }
        }
        settings
    }
    pub fn load() -> Self {
        Self::path()
            .and_then(|p| {
                let old = p.parent()?.parent()?.join("BSS-SF").join("settings.txt");
                fs::read_to_string(p)
                    .or_else(|_| fs::read_to_string(old))
                    .ok()
            })
            .map(|s| Self::parse(&s))
            .unwrap_or_default()
    }
    fn serialize(&self) -> String {
        let mut data = format!(
            "Field={}\nHome={}\n",
            FIELDS[self.selected[0]], HOMES[self.selected[1]]
        );
        for (name, on) in STEPS.iter().zip(self.enabled) {
            data.push_str(&format!("{name}={on}\n"));
        }
        data
    }
    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::path().ok_or(std::io::ErrorKind::NotFound)?;
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, self.serialize())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        for field in 0..FIELDS.len() {
            for home in 0..HOMES.len() {
                let cfg = Settings {
                    selected: [field, home],
                    enabled: [false, true, false, true],
                };
                assert_eq!(cfg, Settings::parse(&cfg.serialize()));
            }
        }
        assert_eq!(
            Settings::parse("Field=invalid\nHome=Home 9"),
            Settings::default()
        );
    }
}
