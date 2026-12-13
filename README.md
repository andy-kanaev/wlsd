# wlsd

`wlsd` is a Rust directory listing tool for Windows and PowerShell, inspired by [LS Deluxe](https://github.com/lsd-rs/lsd). Use it to scan a folder with colors and file-type icons, see what's changed in a detailed list, or explore a project as a tree.

## Install

On the repository's **Releases** page, download `wlsd-setup-X.Y.Z-windows-x64.exe` for Windows 10 or later. The installer runs for your Windows account and adds `wlsd` to your user `PATH`. The **Select Additional Tasks** page lets you choose whether to use `ls` as an alias and whether to show colors and icons in interactive sessions. Open a new PowerShell session after installation.

For a portable copy, download `wlsd.exe` and the accompanying `LICENSE` from the same release. You can run the executable directly or put it in a directory on your `PATH`.

### Build from source

Open PowerShell in the repository or extract the release's `source_code-X.Y.Z.zip`. You'll need Rust 1.88 or later and the Windows linker for your Rust toolchain. The build has no third-party Rust dependencies.

```powershell
cargo install --path . --locked
wlsd --version
```

If PowerShell can't find `wlsd`, check that Cargo's bin directory (usually `$env:USERPROFILE\.cargo\bin`) is on your `PATH`.

To try it from the checkout:

```powershell
cargo build --release --locked
.\target\release\wlsd.exe --help
```

## Usage

```powershell
wlsd                                      # List the current directory
wlsd -alS                                 # Include hidden files and sort by size
wlsd -lt --group-dirs=first                 # Show recent changes, with directories first
wlsd --tree --depth 2 'C:\My Projects'     # Show two levels of a directory tree
wlsd --tree -d                             # Show just the directories in a tree
wlsd -1 | Select-String '\.rs$'            # Find Rust files in the listing
```

The long view (`-l`) shows file sizes, local modification times, and Windows attributes. Its attribute column uses `d` for directories, `l` for links, `a` for archive, `r` for read-only, `h` for hidden, and `s` for system. Add `--size=bytes` for exact byte counts.

Use `-a` or `-A` to include hidden and system entries, as well as names that start with a dot. Trees display symlinks and directory junctions as leaves. Use `--` before a path that starts with a dash, for example `wlsd -- '-notes'`.

Run `wlsd --help` for the full option list. For scripts, the exit codes are `0` for success, `1` for an I/O error, and `2` for invalid arguments.

## Icons and colors

Interactive output uses color and [Nerd Font](https://www.nerdfonts.com/font-downloads) icons by default. Choose a Nerd Font 3.4 or newer with **Nerd Font Mono** in its name in your terminal profile so icons align in columns. `wlsd` recognizes common extensions and special names such as `Cargo.toml`, `Dockerfile`, and `.gitignore`. Unknown file types get a generic file icon.

Use `--icon-theme=unicode` with a regular terminal font, or `--classic` for plain output. Set `NO_COLOR` to a nonempty value to turn off automatic color. Pipes and redirected output use one entry per line and default to plain text. Explicit `--color` and `--icon` flags override your installer choices. Use `--color=always --icon=always` to keep styling when the output is redirected.

## Use wlsd as ls in PowerShell

```powershell
Set-Alias -Name ls -Value wlsd -Option AllScope -Force
```

Add the same line to `$PROFILE` to load it in future sessions. The alias returns text lines. Use `Get-ChildItem` when you need file and directory objects in a PowerShell pipeline.

When you select the alias in the installer, it adds a managed line to the current user's all-hosts profiles for PowerShell 7 and Windows PowerShell. Rerun the installer with the alias unchecked to remove that line, or uninstall `wlsd` from Windows Settings.

## Releases

GitHub Actions publishes one release per pushed tip of `main`. The first release starts at the version in `Cargo.toml`. Later releases increment the patch component, unless the manifest specifies a higher version. Retrying a tagged commit reuses its version. The Git tag uses the `vX.Y.Z` format.

Each release contains the Windows x64 executable, the installer, the source ZIP, and the MIT license. The installer and the executable use the same release version. The workflow uses GitHub's built-in token with permission to write repository contents.

## License

`wlsd` is released under the [MIT License](LICENSE). You can use, modify, and redistribute it. Keep the copyright and permission notices with any copy or substantial portion you distribute.
