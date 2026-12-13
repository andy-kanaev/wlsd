use std::ffi::OsString;
use std::path::PathBuf;

pub const HELP: &str = "\
wlsd — colorful directory listings for PowerShell

Usage: wlsd [OPTIONS] [--] [PATH ...]

  -a, --all                   Show hidden, system, and dot-prefixed entries
  -A, --almost-all            Same as --all (no implied . and .. entries)
  -l, --long                  Show Windows attributes, size, and local modified time
  -1, --oneline               List one entry per line
      --tree                  Show a directory tree
      --depth N               Limit tree depth (0 shows only the root)
  -d, --directory-only        List paths themselves, or only directories in a tree
  -F, --classify              Append / to directories and @ to links
  -S, --sizesort              Sort largest first
  -t, --timesort              Sort most recently modified first
  -X, --extensionsort         Sort by extension
  -r, --reverse               Reverse the sort within each directory group
      --sort KEY              name, size, time, extension
      --group-dirs MODE       none, first, last (default: none)
      --color WHEN            auto, always, never (default: auto)
      --icon WHEN             auto, always, never (default: auto)
      --icon-theme THEME      nerd, unicode (default: nerd)
      --size FORMAT           default, short, bytes
  -h, --human-readable        Use human-readable sizes (default)
      --classic               Disable colors and icons
      --help                  Show this help
  -V, --version               Show the version

Short flags can be combined, for example wlsd -alS.
";

#[derive(Clone, Copy, Default)]
pub enum When {
    #[default]
    Auto,
    Always,
    Never,
}

impl When {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "auto" => Some(Self::Auto),
            "always" => Some(Self::Always),
            "never" => Some(Self::Never),
            _ => None,
        }
    }

    pub fn enabled(self, automatic: bool) -> bool {
        match self {
            Self::Auto => automatic,
            Self::Always => true,
            Self::Never => false,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub enum Sort {
    #[default]
    Name,
    Size,
    Time,
    Extension,
}

#[derive(Clone, Copy, Default)]
pub enum Group {
    #[default]
    None,
    First,
    Last,
}

#[derive(Clone, Copy, Default)]
pub enum Size {
    #[default]
    Default,
    Short,
    Bytes,
}

#[derive(Default)]
pub struct Options {
    pub paths: Vec<PathBuf>,
    pub all: bool,
    pub long: bool,
    pub oneline: bool,
    pub tree: bool,
    pub depth: Option<usize>,
    pub directory_only: bool,
    pub classify: bool,
    pub reverse: bool,
    pub classic: bool,
    pub icon_theme: IconTheme,
    pub sort: Sort,
    pub group: Group,
    pub color: Option<When>,
    pub icon: Option<When>,
    pub size: Size,
}

#[derive(Clone, Copy, Default)]
pub enum IconTheme {
    #[default]
    Nerd,
    Unicode,
}

pub enum Command {
    List(Options),
    Help,
    Version,
}

impl Options {
    pub fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
        let mut args = args.into_iter();
        let mut options = Self::default();
        let mut positional = false;

        while let Some(arg) = args.next() {
            let Some(flag) = arg.to_str().filter(|s| !positional && s.len() > 1) else {
                options.paths.push(arg.into());
                continue;
            };
            if flag == "--" {
                positional = true;
            } else if let Some(flag) = flag.strip_prefix("--") {
                let (name, inline) = flag
                    .split_once('=')
                    .map_or((flag, None), |(name, value)| (name, Some(value)));
                if matches!(
                    name,
                    "depth" | "sort" | "group-dirs" | "color" | "icon" | "icon-theme" | "size"
                ) {
                    let value = inline
                        .map(str::to_owned)
                        .or_else(|| args.next().and_then(|arg| arg.into_string().ok()))
                        .filter(|value| !value.is_empty() && !value.starts_with("--"))
                        .ok_or_else(|| format!("--{name} requires a value"))?;
                    options.set_value(name, &value)?;
                    continue;
                }
                if inline.is_some() {
                    return Err(format!("unexpected value for --{name}"));
                }
                match name {
                    "help" => return Ok(Command::Help),
                    "version" => return Ok(Command::Version),
                    "all" | "almost-all" => options.all = true,
                    "long" => options.long = true,
                    "oneline" => options.oneline = true,
                    "tree" => options.tree = true,
                    "directory-only" => options.directory_only = true,
                    "classify" => options.classify = true,
                    "sizesort" => options.sort = Sort::Size,
                    "timesort" => options.sort = Sort::Time,
                    "extensionsort" => options.sort = Sort::Extension,
                    "reverse" => options.reverse = true,
                    "classic" => options.classic = true,
                    "human-readable" => options.size = Size::Default,
                    _ => return Err(format!("unknown option --{name}")),
                }
            } else if let Some(short) = flag.strip_prefix('-') {
                for flag in short.chars() {
                    match flag {
                        'V' => return Ok(Command::Version),
                        'a' | 'A' => options.all = true,
                        'l' => options.long = true,
                        '1' => options.oneline = true,
                        'd' => options.directory_only = true,
                        'F' => options.classify = true,
                        'S' => options.sort = Sort::Size,
                        't' => options.sort = Sort::Time,
                        'X' => options.sort = Sort::Extension,
                        'r' => options.reverse = true,
                        'h' => options.size = Size::Default,
                        _ => return Err(format!("unknown option -{flag}")),
                    }
                }
            } else {
                options.paths.push(arg.into());
            }
        }

        if options.depth.is_some() && !options.tree {
            return Err("--depth requires --tree".into());
        }
        if options.paths.is_empty() {
            options.paths.push(PathBuf::from("."));
        }
        Ok(Command::List(options))
    }

    fn set_value(&mut self, name: &str, value: &str) -> Result<(), String> {
        let invalid =
            |expected: &str| format!("invalid value {value:?} for --{name}; expected {expected}");
        match name {
            "depth" => {
                self.depth = Some(
                    value
                        .parse()
                        .map_err(|_| invalid("a non-negative integer"))?,
                );
            }
            "sort" => {
                self.sort = match value {
                    "name" => Sort::Name,
                    "size" => Sort::Size,
                    "time" => Sort::Time,
                    "extension" => Sort::Extension,
                    _ => return Err(invalid("name, size, time, or extension")),
                };
            }
            "group-dirs" => {
                self.group = match value {
                    "none" => Group::None,
                    "first" => Group::First,
                    "last" => Group::Last,
                    _ => return Err(invalid("none, first, or last")),
                };
            }
            "color" | "icon" => {
                let when =
                    Some(When::parse(value).ok_or_else(|| invalid("auto, always, or never"))?);
                if name == "color" {
                    self.color = when;
                } else {
                    self.icon = when;
                }
            }
            "icon-theme" => {
                self.icon_theme = match value {
                    "nerd" => IconTheme::Nerd,
                    "unicode" => IconTheme::Unicode,
                    _ => return Err(invalid("nerd or unicode")),
                };
            }
            "size" => {
                self.size = match value {
                    "default" => Size::Default,
                    "short" => Size::Short,
                    "bytes" => Size::Bytes,
                    _ => return Err(invalid("default, short, or bytes")),
                };
            }
            _ => unreachable!("value option was checked by the parser"),
        }
        Ok(())
    }
}
