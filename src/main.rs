mod cli;
mod icons;
mod listing;
mod preferences;
mod render;
mod windows;

use cli::{Command, Options};
use listing::{Entry, display_name};
use preferences::DisplayPreferences;
use render::Renderer;
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let command = match Options::parse(std::env::args_os().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            diagnostic(format_args!("{error}\nTry 'wlsd --help' for usage."));
            return ExitCode::from(2);
        }
    };

    match run(command) {
        Ok(failed) => ExitCode::from(u8::from(failed)),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            diagnostic(format_args!("cannot write output: {error}"));
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> io::Result<bool> {
    let stdout = io::stdout();
    let options = match command {
        Command::List(options) => options,
        Command::Help => {
            write!(stdout.lock(), "{}", cli::HELP)?;
            return Ok(false);
        }
        Command::Version => {
            writeln!(stdout.lock(), "wlsd {}", env!("CARGO_PKG_VERSION"))?;
            return Ok(false);
        }
    };
    let defaults = DisplayPreferences::load();
    let color_mode = options.color.unwrap_or(defaults.color);
    let icon_mode = options.icon.unwrap_or(defaults.icon);
    let terminal = stdout.is_terminal();
    let ansi = if terminal && !options.classic && color_mode.enabled(true) {
        windows::AnsiMode::enable(&stdout)
    } else {
        None
    };
    let auto_color = ansi.is_some()
        && std::env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
        && std::env::var_os("TERM").is_none_or(|value| value != "dumb");
    let color = !options.classic && color_mode.enabled(auto_color);
    let icons = !options.classic && icon_mode.enabled(terminal);
    let width = if terminal {
        windows::console_width(&stdout)
    } else {
        None
    };
    let renderer = Renderer::new(&options, color, icons, width);
    let mut listing = Listing {
        options: &options,
        renderer,
        failed: false,
    };
    let mut output = io::BufWriter::new(stdout.lock());
    listing.print(&mut output)?;
    output.flush()?;
    Ok(listing.failed)
}

struct Listing<'a> {
    options: &'a Options,
    renderer: Renderer<'a>,
    failed: bool,
}

impl Listing<'_> {
    fn print(&mut self, out: &mut impl Write) -> io::Result<()> {
        let multiple = self.options.paths.len() > 1;
        let mut wrote = false;
        let mut previous_heading = false;
        for path in &self.options.paths {
            let entry = match Entry::read(path.clone(), path.as_os_str().to_owned()) {
                Ok(entry) => entry,
                Err(error) => {
                    self.failed = true;
                    path_error(path, &error);
                    continue;
                }
            };
            let list_contents = entry.can_descend() && !self.options.directory_only;
            let heading = multiple && list_contents;
            if wrote && (self.options.tree || heading || previous_heading) {
                writeln!(out)?;
            }
            if self.options.tree {
                self.tree(out, &entry)?;
            } else if list_contents {
                if heading {
                    self.renderer.heading(out, path)?;
                }
                let children = self.children(path);
                self.renderer.directory(out, &children)?;
            } else {
                self.renderer.entry(out, &entry, "")?;
            }
            wrote = true;
            previous_heading = heading;
        }
        Ok(())
    }

    fn children(&mut self, path: &Path) -> Vec<Entry> {
        listing::children(path, self.options, |path, error| {
            self.failed = true;
            path_error(path, error);
        })
    }

    fn tree(&mut self, out: &mut impl Write, root: &Entry) -> io::Result<()> {
        self.renderer.entry(out, root, "")?;
        let max_depth = self.options.depth.unwrap_or(usize::MAX);
        if !root.can_descend() || max_depth == 0 {
            return Ok(());
        }

        let mut stack = vec![self.children(&root.path).into_iter().peekable()];
        let mut prefix = String::new();
        while let Some(siblings) = stack.last_mut() {
            let Some(entry) = siblings.next() else {
                stack.pop();
                continue;
            };
            let last = siblings.peek().is_none();
            let depth = stack.len();
            prefix.clear();
            for ancestors in &mut stack[..depth - 1] {
                prefix.push_str(if ancestors.peek().is_some() {
                    "│   "
                } else {
                    "    "
                });
            }
            prefix.push_str(if last { "└── " } else { "├── " });
            self.renderer.entry(out, &entry, &prefix)?;
            if entry.can_descend() && depth < max_depth {
                let children = self.children(&entry.path);
                stack.push(children.into_iter().peekable());
            }
        }
        Ok(())
    }
}

fn path_error(path: &Path, error: &io::Error) {
    diagnostic(format_args!("{}: {error}", display_name(path.as_os_str())));
}

fn diagnostic(message: std::fmt::Arguments<'_>) {
    let _ = writeln!(io::stderr().lock(), "wlsd: {message}");
}
