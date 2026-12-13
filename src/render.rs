use crate::cli::{IconTheme, Options, Size};
use crate::icons;
use crate::listing::{Entry, display_name};
use crate::windows;
use std::io::{self, Write};
use std::path::Path;

pub struct Renderer<'a> {
    options: &'a Options,
    color: bool,
    icons: bool,
    width: Option<usize>,
}

impl<'a> Renderer<'a> {
    pub fn new(options: &'a Options, color: bool, icons: bool, width: Option<usize>) -> Self {
        Self {
            options,
            color,
            icons,
            width,
        }
    }

    pub fn heading(&self, out: &mut impl Write, path: &Path) -> io::Result<()> {
        writeln!(out, "{}:", display_name(path.as_os_str()))
    }

    pub fn directory(&self, out: &mut impl Write, entries: &[Entry]) -> io::Result<()> {
        let names: Vec<_> = entries.iter().map(|entry| self.label(entry)).collect();
        let columns = self.columns(entries, &names);
        let cell_width = names.iter().map(|name| name.width).max().unwrap_or(0) + 2;
        for (index, (entry, name)) in entries.iter().zip(names).enumerate() {
            if columns == 1 {
                self.line(out, entry, &name, "")?;
            } else {
                self.styled_label(out, entry, &name.text)?;
                if (index + 1) % columns == 0 || index + 1 == entries.len() {
                    writeln!(out)?;
                } else {
                    write!(out, "{:width$}", "", width = cell_width - name.width)?;
                }
            }
        }
        Ok(())
    }

    fn columns(&self, entries: &[Entry], names: &[Label]) -> usize {
        let Some(width) = self.width else {
            return 1;
        };
        // Unicode names can occupy a different number of cells than their byte length.
        if self.options.long
            || self.options.oneline
            || entries
                .iter()
                .any(|entry| !entry.name.as_encoded_bytes().is_ascii())
        {
            return 1;
        }
        let max_width = names.iter().map(|name| name.width).max().unwrap_or(0);
        // Leave the last screen column free to avoid the console wrapping a full row.
        ((width + 1) / (max_width + 2)).max(1)
    }

    pub fn entry(&self, out: &mut impl Write, entry: &Entry, prefix: &str) -> io::Result<()> {
        self.line(out, entry, &self.label(entry), prefix)
    }

    fn line(
        &self,
        out: &mut impl Write,
        entry: &Entry,
        name: &Label,
        prefix: &str,
    ) -> io::Result<()> {
        if self.options.long {
            let size = if entry.is_dir() {
                "-".to_owned()
            } else {
                format_size(entry.size, self.options.size)
            };
            let size_width = match self.options.size {
                Size::Bytes => 20,
                Size::Default => 10,
                Size::Short => 7,
            };
            let modified =
                windows::local_modified_time(entry.modified).unwrap_or_else(|| "-".to_owned());
            write!(
                out,
                "{}  {size:>size_width$}  {modified:>16}  ",
                entry.mode()
            )?;
        }
        write!(out, "{prefix}")?;
        self.styled_label(out, entry, &name.text)?;
        if self.options.long
            && entry.is_link()
            && let Ok(target) = std::fs::read_link(&entry.path)
        {
            write!(out, " -> {}", display_name(target.as_os_str()))?;
        }
        writeln!(out)
    }

    fn styled_label(&self, out: &mut impl Write, entry: &Entry, label: &str) -> io::Result<()> {
        if self.color {
            write!(out, "\x1b[{}m{label}\x1b[0m", Kind::from(entry).color())
        } else {
            write!(out, "{label}")
        }
    }

    fn label(&self, entry: &Entry) -> Label {
        let mut text = display_name(&entry.name);
        if self.options.classify {
            if entry.is_link() {
                text.push('@');
            } else if entry.is_dir() {
                text.push('/');
            }
        }
        let mut width = text.len();
        if self.icons {
            let icon = match self.options.icon_theme {
                IconTheme::Nerd => icons::nerd_icon(entry),
                IconTheme::Unicode => Kind::from(entry).unicode_icon(),
            };
            text = format!("{icon} {text}");
            width += 2;
        }
        Label { text, width }
    }
}

struct Label {
    text: String,
    width: usize,
}

enum Kind {
    Directory,
    Link,
    Executable,
    Source,
    Media,
    Archive,
    File,
}

impl Kind {
    fn from(entry: &Entry) -> Self {
        if entry.is_link() {
            return Self::Link;
        }
        if entry.is_dir() {
            return Self::Directory;
        }
        match entry.extension.as_str() {
            "exe" | "com" | "bat" | "cmd" | "msi" => Self::Executable,
            "rs" | "ps1" | "psm1" | "psd1" | "js" | "ts" | "py" | "cs" | "c" | "cpp" | "h"
            | "go" | "java" | "html" | "css" | "json" | "toml" | "yaml" | "yml" => Self::Source,
            "png" | "jpg" | "jpeg" | "svg" | "gif" | "webp" | "mp3" | "mp4" | "wav" | "mkv" => {
                Self::Media
            }
            "zip" | "7z" | "rar" | "gz" | "xz" | "tar" => Self::Archive,
            _ => Self::File,
        }
    }

    fn color(&self) -> &'static str {
        match self {
            Self::Directory => "1;94",
            Self::Link => "96",
            Self::Executable => "1;92",
            Self::Source => "92",
            Self::Media => "95",
            Self::Archive => "93",
            Self::File => "39",
        }
    }

    fn unicode_icon(&self) -> char {
        match self {
            Self::Directory => '▸',
            Self::Link => '↪',
            Self::Executable => '›',
            Self::Source => '≡',
            Self::Media => '♪',
            Self::Archive => '◆',
            Self::File => '·',
        }
    }
}

fn format_size(bytes: u64, mode: Size) -> String {
    if matches!(mode, Size::Bytes) {
        return bytes.to_string();
    }
    let units = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    let mut unit = 0;
    let mut value = bytes as f64;
    // Promote rounded values that would otherwise display as 1024 of the lower unit.
    while value >= 1023.95 && unit + 1 < units.len() {
        value /= 1024.0;
        unit += 1;
    }
    let number = if unit == 0 {
        bytes.to_string()
    } else {
        format!("{value:.1}")
    };
    match mode {
        Size::Default => format!("{number} {}", units[unit]),
        Size::Short => format!("{number}{}", &units[unit][..1]),
        Size::Bytes => unreachable!(),
    }
}
