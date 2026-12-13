use crate::cli::When;

#[derive(Default)]
pub struct DisplayPreferences {
    pub color: When,
    pub icon: When,
}

impl DisplayPreferences {
    pub fn load() -> Self {
        let mut preferences = Self::default();
        let Some(contents) = std::env::current_exe()
            .ok()
            .and_then(|path| std::fs::read_to_string(path.with_file_name("wlsd.ini")).ok())
        else {
            return preferences;
        };
        let mut in_display_section = false;
        for line in contents
            .trim_start_matches('\u{feff}')
            .lines()
            .map(str::trim)
        {
            if line.starts_with('[') {
                in_display_section = line.eq_ignore_ascii_case("[display]");
            } else if in_display_section
                && let Some((key, value)) = line.split_once('=')
                && let Some(value) = When::parse(value.trim())
            {
                match key.trim() {
                    "color" => preferences.color = value,
                    "icon" => preferences.icon = value,
                    _ => {}
                }
            }
        }
        preferences
    }
}
