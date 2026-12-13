use crate::listing::Entry;

// Glyph names and codepoints follow Nerd Fonts 3.4.
const FOLDER: char = '\u{f07c}';
const LINK: char = '\u{f0c1}';
const FILE: char = '\u{f016}';

pub fn nerd_icon(entry: &Entry) -> char {
    if entry.is_link() {
        LINK
    } else if entry.is_dir() {
        FOLDER
    } else {
        by_filename(entry.basename_key()).unwrap_or_else(|| by_extension(&entry.extension))
    }
}

fn by_filename(name: &str) -> Option<char> {
    match name {
        // nf-dev-rust
        "cargo.toml"
        | "cargo.lock"
        | "rust-toolchain"
        | "rust-toolchain.toml"
        | "rustfmt.toml"
        | ".rustfmt.toml" => Some('\u{e7a8}'),
        // nf-dev-git
        ".gitignore" | ".gitattributes" | ".gitmodules" | ".gitconfig" | ".gitkeep" => {
            Some('\u{e702}')
        }
        // nf-seti-docker
        "dockerfile"
        | "containerfile"
        | ".dockerignore"
        | ".containerignore"
        | "compose.yml"
        | "compose.yaml"
        | "compose.override.yml"
        | "compose.override.yaml"
        | "docker-compose.yml"
        | "docker-compose.yaml"
        | "docker-compose.override.yml"
        | "docker-compose.override.yaml" => Some('\u{e650}'),
        // nf-dev-npm
        "package.json" | "package-lock.json" | "npm-shrinkwrap.json" | ".npmrc" | ".npmignore" => {
            Some('\u{e71e}')
        }
        // nf-dev-yarn
        "yarn.lock" | ".yarnrc" | ".yarnrc.yml" => Some('\u{e8ec}'),
        // nf-oct-package
        "pnpm-lock.yaml"
        | "pnpm-workspace.yaml"
        | "bun.lock"
        | "bun.lockb"
        | "gemfile"
        | "gemfile.lock" => Some('\u{f487}'),
        // nf-seti-typescript
        "tsconfig.json" => Some('\u{e628}'),
        // nf-dev-python
        "pyproject.toml" | "requirements.txt" | "pipfile" | "pipfile.lock" | "uv.lock"
        | "poetry.lock" => Some('\u{e73c}'),
        // nf-dev-cmake
        "cmakelists.txt" | "cmakepresets.json" | "cmakeuserpresets.json" => Some('\u{e794}'),
        // nf-dev-gradle
        "gradlew" | "gradlew.bat" => Some('\u{e7f2}'),
        // nf-dev-vscode
        ".vscodeignore" => Some('\u{e8da}'),
        // nf-dev-markdown
        "readme" | "changelog" | "contributing" | "authors" => Some('\u{e73e}'),
        // nf-oct-law
        "license" | "licence" | "copying" | "notice" | "license.txt" | "licence.txt"
        | "copying.txt" | "license.md" | "licence.md" | "copying.md" => Some('\u{f495}'),
        // nf-oct-key
        "id_rsa" | "id_ed25519" | "id_ecdsa" | "known_hosts" | "authorized_keys" => {
            Some('\u{f43d}')
        }
        // nf-md-cog
        ".editorconfig" | ".env" | ".envrc" | ".prettierrc" | ".eslintrc" | ".babelrc" => {
            Some('\u{f0493}')
        }
        // nf-oct-terminal
        ".profile" | ".bashrc" | ".bash_profile" | ".zshrc" | ".zprofile" | ".bash_history"
        | ".zsh_history" => Some('\u{f489}'),
        // nf-md-file_code
        "makefile" | "gnumakefile" | "justfile" | "rakefile" => Some('\u{f022e}'),
        name if name.starts_with("dockerfile.") || name.starts_with("containerfile.") => {
            Some('\u{e650}')
        }
        name if name.starts_with(".env.") => Some('\u{f0493}'),
        _ => None,
    }
}

fn by_extension(extension: &str) -> char {
    match extension {
        // nf-dev-rust
        "rs" => '\u{e7a8}',
        // nf-seti-powershell
        "ps1" | "psm1" | "psd1" | "ps1xml" | "pssc" | "psrc" => '\u{e683}',
        // nf-dev-javascript
        "js" | "mjs" | "cjs" => '\u{e781}',
        // nf-seti-typescript
        "ts" | "mts" | "cts" => '\u{e628}',
        // nf-dev-react
        "jsx" | "tsx" => '\u{e7ba}',
        // nf-dev-python
        "py" | "pyw" | "pyi" | "pyc" | "pyo" | "pyx" => '\u{e73c}',
        // nf-dev-c
        "c" | "h" => '\u{e771}',
        // nf-dev-cplusplus
        "cc" | "cpp" | "cxx" | "c++" | "hh" | "hpp" | "hxx" | "inl" | "ixx" => '\u{e7a3}',
        // nf-dev-csharp
        "cs" | "csx" | "csproj" => '\u{e7b2}',
        // nf-dev-go
        "go" => '\u{e724}',
        // nf-dev-java
        "java" | "class" | "jar" | "war" | "ear" => '\u{e738}',
        // nf-dev-kotlin
        "kt" | "kts" => '\u{e81b}',
        // nf-dev-swift
        "swift" => '\u{e755}',
        // nf-dev-ruby
        "rb" | "erb" | "gem" => '\u{e739}',
        // nf-dev-php
        "php" | "php3" | "php4" | "php5" | "phtml" | "phar" => '\u{e73d}',
        // nf-dev-lua
        "lua" | "luau" => '\u{e826}',
        // nf-dev-dart
        "dart" => '\u{e798}',
        // nf-seti-zig
        "zig" | "zon" => '\u{e6a9}',
        // nf-dev-elixir
        "ex" | "exs" | "heex" => '\u{e7cd}',
        // nf-dev-scala
        "scala" | "sc" => '\u{e737}',
        // nf-dev-haskell
        "hs" | "lhs" => '\u{e777}',
        // nf-dev-rstudio
        "r" | "rmd" | "qmd" => '\u{e895}',
        // nf-dev-perl
        "pl" | "pm" | "pod" => '\u{e769}',
        // nf-dev-html5
        "htm" | "html" | "xhtml" => '\u{e736}',
        // nf-dev-css3
        "css" => '\u{e749}',
        // nf-dev-sass
        "sass" | "scss" => '\u{e74b}',
        // nf-dev-less
        "less" => '\u{e758}',
        // nf-dev-vuejs
        "vue" => '\u{e8dc}',
        // nf-dev-svelte
        "svelte" => '\u{e8b7}',
        // nf-dev-graphql
        "graphql" | "graphqls" | "gql" => '\u{e7f4}',
        // nf-dev-gradle
        "gradle" => '\u{e7f2}',
        // nf-dev-cmake
        "cmake" => '\u{e794}',
        // nf-dev-vscode
        "code-workspace" | "vsix" => '\u{e8da}',
        // nf-dev-terraform
        "tf" | "tfvars" | "hcl" => '\u{e8bd}',
        // nf-seti-docker
        "dockerfile" | "containerfile" => '\u{e650}',
        // nf-oct-terminal
        "sh" | "bash" | "zsh" | "fish" | "ksh" | "csh" | "bat" | "cmd" => '\u{f489}',
        // nf-md-microsoft_visual_studio
        "sln" | "slnx" | "vcproj" | "vcxproj" | "fsproj" | "vbproj" => '\u{f0610}',
        // nf-md-file_code
        "asm" | "s" | "nasm" | "v" | "vhdl" | "sv" | "svh" | "fs" | "fsi" | "fsx" | "vb"
        | "vbs" | "vba" | "bas" | "f" | "f90" | "f95" | "ada" | "adb" | "ads" | "cob" | "clj"
        | "cljs" | "cljc" | "edn" | "ml" | "mli" | "m" | "m4" | "mm" | "nim" | "pas" | "pp"
        | "proto" | "sol" | "groovy" | "tcl" | "coffee" | "erl" | "hrl" | "raku" | "rakumod"
        | "rbw" | "vim" | "vimrc" => '\u{f022e}',
        // nf-dev-json
        "json" | "jsonc" | "json5" | "jsonl" | "ndjson" | "har" | "geojson" => '\u{e80b}',
        // nf-seti-yml
        "yaml" | "yml" => '\u{e6a8}',
        // nf-md-code_braces
        "xml" | "xsd" | "xsl" | "xslt" | "dtd" | "plist" | "xaml" | "xlf" | "xliff" | "wasm" => {
            '\u{f0169}'
        }
        // nf-md-cog
        "toml" | "ini" | "inf" | "reg" | "cfg" | "conf" | "config" | "cnf" | "properties"
        | "prefs" | "env" | "desktop" | "service" | "rc" => '\u{f0493}',
        // nf-dev-markdown
        "md" | "markdown" | "mdx" | "mkd" => '\u{e73e}',
        // nf-md-file_document
        "txt" | "text" | "rst" | "adoc" | "asciidoc" | "tex" | "org" | "nfo" | "diz" => '\u{f0219}',
        // nf-md-file_pdf_box
        "pdf" => '\u{f0226}',
        // nf-md-file_word
        "doc" | "docx" | "docm" | "dot" | "dotx" | "dotm" | "odt" | "rtf" | "pages" | "wp"
        | "wpd" => '\u{f022c}',
        // nf-md-file_excel
        "xls" | "xlsx" | "xlsm" | "xlsb" | "xlt" | "xltx" | "ods" | "numbers" => '\u{f021b}',
        // nf-md-file_powerpoint
        "ppt" | "pptx" | "pptm" | "pps" | "ppsx" | "potx" | "odp" | "key" => '\u{f0227}',
        // nf-md-file_delimited
        "csv" | "tsv" | "psv" => '\u{f0218}',
        // nf-md-book_open_variant
        "epub" | "mobi" | "azw" | "azw3" | "fb2" | "djvu" | "chm" => '\u{f14f7}',
        // nf-md-notebook
        "ipynb" | "one" | "onetoc2" => '\u{f082e}',
        // nf-md-clipboard_text_outline
        "log" | "etl" | "evtx" => '\u{f0a38}',
        // nf-oct-database
        "db" | "db3" | "sqlite" | "sqlite3" | "sql" | "sqlitedb" | "mdb" | "accdb" | "dbf"
        | "duckdb" | "rdb" | "ldf" | "mdf" | "parquet" | "avro" | "orc" | "arrow" | "feather" => {
            '\u{f472}'
        }
        // nf-md-file_image
        "png" | "apng" | "bmp" | "dib" | "gif" | "ico" | "icns" | "jpg" | "jpeg" | "jpe"
        | "jfif" | "heic" | "heif" | "avif" | "webp" | "tiff" | "tif" | "dng" | "raw" | "cr2"
        | "cr3" | "nef" | "arw" | "raf" | "orf" | "rw2" | "psd" | "xcf" | "ai" | "eps" | "svg"
        | "svgz" | "ppm" | "pbm" | "pgm" | "tga" | "exr" | "jxl" => '\u{f021f}',
        // nf-md-file_music
        "mp3" | "aac" | "m4a" | "m4b" | "ogg" | "oga" | "opus" | "flac" | "wav" | "wave"
        | "wma" | "aif" | "aiff" | "ape" | "alac" | "mid" | "midi" | "mka" | "amr" | "ac3"
        | "adts" => '\u{f0223}',
        // nf-md-file_video
        "mp4" | "m4v" | "mkv" | "avi" | "mov" | "webm" | "mpg" | "mpeg" | "m2v" | "m2ts"
        | "wmv" | "flv" | "vob" | "3gp" | "3g2" | "rm" | "rmvb" | "ogv" | "asf" => '\u{f022b}',
        // nf-md-subtitles_outline
        "srt" | "ass" | "ssa" | "vtt" | "sub" | "idx" => '\u{f0a17}',
        // nf-md-folder_zip
        "zip" | "zipx" | "7z" | "rar" | "tar" | "gz" | "gzip" | "bz" | "bz2" | "bzip2" | "xz"
        | "txz" | "tgz" | "tbz" | "tbz2" | "lz" | "lz4" | "lzma" | "zst" | "zstd" | "z" | "cab"
        | "arj" | "ace" | "sit" | "sitx" | "cpio" | "br" | "lzh" => '\u{f06eb}',
        // nf-md-disc
        "iso" | "img" | "wim" | "esd" | "swm" | "vhd" | "vhdx" | "vmdk" | "vdi" | "qcow"
        | "qcow2" | "dmg" | "bin" | "cue" | "nrg" => '\u{f05ee}',
        // nf-md-application
        "exe" | "com" | "scr" => '\u{f08c6}',
        // nf-oct-package
        "msi" | "msp" | "msix" | "msixbundle" | "appx" | "appxbundle" | "appinstaller" | "apk"
        | "aab" | "ipa" | "deb" | "rpm" | "nupkg" | "snupkg" | "pkg" | "snap" | "flatpak"
        | "flatpakref" | "whl" => '\u{f487}',
        // nf-md-microsoft_windows
        "dll" | "sys" | "ocx" | "mui" | "drv" | "cpl" | "pyd" | "tlb" | "ax" => '\u{f05b3}',
        // nf-fa-link
        "lnk" | "url" | "webloc" => '\u{f0c1}',
        // nf-md-format_font
        "ttf" | "otf" | "woff" | "woff2" | "ttc" | "otc" | "fon" | "fnt" | "eot" | "bdf" => {
            '\u{f06d6}'
        }
        // nf-md-certificate
        "crt" | "cer" | "cert" | "der" | "csr" | "p7b" | "p7c" | "spc" => '\u{f0124}',
        // nf-oct-key
        "pem" | "pfx" | "p12" | "kdbx" | "gpg" | "pgp" | "asc" | "sig" | "pub" | "snk" | "ppk" => {
            '\u{f43d}'
        }
        // nf-oct-lock
        "lock" | "enc" | "age" => '\u{f456}',
        // nf-md-email_outline
        "eml" | "emlx" | "msg" | "mbox" | "pst" | "ost" => '\u{f01f0}',
        // nf-md-calendar
        "ics" | "ical" | "vcs" => '\u{f00ed}',
        // nf-md-earth
        "mht" | "mhtml" | "warc" => '\u{f01e7}',
        // nf-md-map_outline
        "kml" | "kmz" | "gpx" | "shp" | "shx" | "gpkg" => '\u{f0982}',
        // nf-md-drawing
        "dwg" | "dxf" | "dwt" | "step" | "stp" | "igs" | "iges" => '\u{f01de}',
        // nf-md-cube_outline
        "obj" | "stl" | "fbx" | "dae" | "blend" | "glb" | "gltf" | "3ds" | "3mf" | "usdz" => {
            '\u{f01a7}'
        }
        // nf-md-gamepad_variant
        "nes" | "snes" | "sfc" | "smc" | "gb" | "gbc" | "gba" | "nds" | "n64" | "z64" | "rom" => {
            '\u{f0297}'
        }
        // nf-md-puzzle
        "xpi" | "crx" => '\u{f0431}',
        // nf-md-cloud_download_outline
        "torrent" | "part" | "crdownload" | "download" => '\u{f0b7d}',
        _ => FILE,
    }
}
