param([string]$IsccPath)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$repo = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$target = 'x86_64-pc-windows-msvc'

if (!$IsccPath) {
    $compiler = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    $IsccPath = if ($compiler) {
        $compiler.Source
    } else {
        Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'
    }
}
$IsccPath = (Resolve-Path -LiteralPath $IsccPath).Path

Push-Location $repo
try {
    $manifestVersion = (cargo metadata --locked --offline --no-deps --format-version 1 |
        ConvertFrom-Json).packages[0].version
    $stableTag = '^v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$'
    if ("v$manifestVersion" -notmatch $stableTag) {
        throw "Expected a stable version in Cargo.toml, got $manifestVersion."
    }

    $headTags = @(git tag --points-at HEAD --sort=-version:refname | Where-Object { $_ -cmatch $stableTag })
    $allTags = @(git tag --sort=-version:refname | Where-Object { $_ -cmatch $stableTag })
    $version = $manifestVersion
    if ($headTags.Count -gt 0) {
        # A retry reuses the version already reserved for this exact commit.
        $version = $headTags[0].Substring(1)
    } elseif ($allTags.Count -gt 0) {
        $previous = [version]$allTags[0].Substring(1)
        if ([version]$version -le $previous) {
            $version = "$($previous.Major).$($previous.Minor).$($previous.Build + 1)"
        }
    }

    $bundle = Join-Path $repo 'target/release-assets'
    $stage = Join-Path $repo "target/release-source-$([guid]::NewGuid().ToString('N'))"
    [void][IO.Directory]::CreateDirectory($bundle)
    $archive = Join-Path $bundle "source_code-$version.zip"
    $prefix = "wlsd-$version/"
    git archive --format=zip "--output=$archive" "--prefix=$prefix" HEAD
    [IO.Compression.ZipFile]::ExtractToDirectory($archive, $stage)
    $source = Join-Path $stage $prefix

    Push-Location $source
    try {
        if ($version -ne $manifestVersion) {
            $manifest = Get-Content -Raw -LiteralPath 'Cargo.toml'
            $manifest = $manifest -replace '(?m)^version\s*=\s*"[^"\r\n]+"', "version = `"$version`""
            [IO.File]::WriteAllText((Join-Path $source 'Cargo.toml'), $manifest)
            cargo generate-lockfile --offline
            $zip = [IO.Compression.ZipFile]::Open($archive, [IO.Compression.ZipArchiveMode]::Update)
            try {
                foreach ($name in @('Cargo.toml', 'Cargo.lock')) {
                    $entryName = "$prefix$name"
                    $zip.GetEntry($entryName).Delete()
                    [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                        $zip, (Join-Path $source $name), $entryName)
                }
            } finally {
                $zip.Dispose()
            }
        }

        cargo build --release --locked --offline --target $target --target-dir (Join-Path $source 'target')
        $exe = Join-Path $source "target/$target/release/wlsd.exe"
        if ((& $exe --version) -cne "wlsd $version") {
            throw 'The executable version does not match the release version.'
        }
        Copy-Item -LiteralPath $exe -Destination (Join-Path $bundle 'wlsd.exe')
        Copy-Item -LiteralPath 'LICENSE' -Destination (Join-Path $bundle 'LICENSE')
        & $IsccPath "/DAppVersion=$version" "/O$bundle" 'installer/wlsd.iss'

        $installer = Join-Path $bundle "wlsd-setup-$version-windows-x64.exe"
        if (!(Test-Path -LiteralPath $installer -PathType Leaf)) {
            throw 'Inno Setup did not produce the expected installer.'
        }
    } finally {
        Pop-Location
    }

    if ($env:GITHUB_OUTPUT) {
        Add-Content -LiteralPath $env:GITHUB_OUTPUT -Value "version=$version"
    }
    Write-Host "Release $version packaged in $bundle"
} finally {
    Pop-Location
}
