use crate::cli::{Group, Options, Sort};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};

const READONLY: u32 = 0x0001;
const HIDDEN: u32 = 0x0002;
const SYSTEM: u32 = 0x0004;
const DIRECTORY: u32 = 0x0010;
const ARCHIVE: u32 = 0x0020;

pub struct Entry {
    pub path: PathBuf,
    pub name: OsString,
    pub extension: String,
    pub size: u64,
    pub modified: u64,
    sort_name: String,
    attributes: u32,
    symlink: bool,
}

impl Entry {
    pub fn read(path: PathBuf, name: OsString) -> io::Result<Self> {
        let metadata = fs::symlink_metadata(&path)?;
        Ok(Self::from_metadata(path, name, metadata))
    }

    fn from_metadata(path: PathBuf, name: OsString, metadata: fs::Metadata) -> Self {
        let sort_name = path
            .file_name()
            .unwrap_or(&name)
            .to_string_lossy()
            .to_lowercase();
        let extension = path
            .extension()
            .map(|part| part.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        Self {
            path,
            sort_name,
            name,
            extension,
            size: metadata.file_size(),
            modified: metadata.last_write_time(),
            attributes: metadata.file_attributes(),
            symlink: metadata.file_type().is_symlink(),
        }
    }

    pub fn basename_key(&self) -> &str {
        &self.sort_name
    }

    pub fn is_dir(&self) -> bool {
        self.attributes & DIRECTORY != 0
    }

    pub fn is_link(&self) -> bool {
        // Windows file types include directory junctions among name-surrogate links.
        self.symlink
    }

    pub fn can_descend(&self) -> bool {
        self.is_dir() && !self.is_link()
    }

    pub fn is_hidden(&self) -> bool {
        self.attributes & (HIDDEN | SYSTEM) != 0 || self.sort_name.starts_with('.')
    }

    pub fn mode(&self) -> String {
        [
            if self.is_dir() { 'd' } else { '-' },
            if self.is_link() { 'l' } else { '-' },
            self.flag(ARCHIVE, 'a'),
            self.flag(READONLY, 'r'),
            self.flag(HIDDEN, 'h'),
            self.flag(SYSTEM, 's'),
        ]
        .into_iter()
        .collect()
    }

    fn flag(&self, attribute: u32, letter: char) -> char {
        if self.attributes & attribute == 0 {
            '-'
        } else {
            letter
        }
    }
}

pub fn children(
    parent: &Path,
    options: &Options,
    mut report: impl FnMut(&Path, &io::Error),
) -> Vec<Entry> {
    let mut entries = Vec::new();
    match fs::read_dir(parent) {
        Ok(directory) => {
            for item in directory {
                let item = match item {
                    Ok(item) => item,
                    Err(error) => {
                        report(parent, &error);
                        continue;
                    }
                };
                let path = item.path();
                let metadata = match item.metadata() {
                    Ok(metadata) => metadata,
                    Err(error) => {
                        report(&path, &error);
                        continue;
                    }
                };
                let entry = Entry::from_metadata(path, item.file_name(), metadata);
                if (options.all || !entry.is_hidden())
                    && (!options.directory_only || entry.is_dir())
                {
                    entries.push(entry);
                }
            }
        }
        Err(error) => report(parent, &error),
    }
    entries.sort_unstable_by(|a, b| {
        let group = match options.group {
            Group::None => std::cmp::Ordering::Equal,
            Group::First => b.is_dir().cmp(&a.is_dir()),
            Group::Last => a.is_dir().cmp(&b.is_dir()),
        };
        group.then_with(|| {
            let primary = match options.sort {
                Sort::Name => std::cmp::Ordering::Equal,
                Sort::Size => b.size.cmp(&a.size),
                Sort::Time => b.modified.cmp(&a.modified),
                Sort::Extension => a.extension.cmp(&b.extension),
            };
            let order = primary
                .then_with(|| a.sort_name.cmp(&b.sort_name))
                .then_with(|| a.name.cmp(&b.name));
            if options.reverse {
                order.reverse()
            } else {
                order
            }
        })
    });
    entries
}

pub fn display_name(name: &OsStr) -> String {
    let mut result = String::new();
    for letter in name.to_string_lossy().chars() {
        if letter.is_control() {
            result.extend(letter.escape_default());
        } else {
            result.push(letter);
        }
    }
    result
}
