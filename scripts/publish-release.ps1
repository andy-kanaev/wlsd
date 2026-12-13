param(
    [Parameter(Mandatory)]
    [ValidatePattern('^\d+\.\d+\.\d+$')]
    [string]$Version
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$tag = "v$Version"
$repo = $env:GITHUB_REPOSITORY
$commit = git rev-parse HEAD
if (!$repo -or $commit -cne $env:GITHUB_SHA) {
    throw 'The publish step must run in the checkout for the GitHub Actions commit.'
}

$assets = @("source_code-$Version.zip", 'wlsd.exe', "wlsd-setup-$Version-windows-x64.exe", 'LICENSE') |
    ForEach-Object { (Resolve-Path -LiteralPath "target/release-assets/$_").Path }

if ((git tag --list $tag) -ceq $tag) {
    if ((git rev-parse "$tag^{commit}") -cne $commit) {
        throw "Tag $tag already points to a different commit."
    }
} else {
    gh api --method POST "repos/$repo/git/refs" -f "ref=refs/tags/$tag" -f "sha=$commit" --silent
}

# A failed upload leaves a draft. A retry can complete that draft without replacing
# the files in an already published release.
$PSNativeCommandUseErrorActionPreference = $false
$result = gh release view $tag --repo $repo --json isDraft,assets 2>$null
$viewExit = $LASTEXITCODE
$PSNativeCommandUseErrorActionPreference = $true
if ($viewExit -ne 0) {
    gh release create $tag --repo $repo --verify-tag --draft --title $tag --generate-notes
} else {
    $release = $result | ConvertFrom-Json
    if (!$release.isDraft) {
        $missing = $assets | Where-Object { [IO.Path]::GetFileName($_) -cnotin $release.assets.name }
        if ($missing) {
            throw "Published release $tag is missing assets: $($missing -join ', ')."
        }
        Write-Host "Release $tag is already published."
        exit 0
    }
}

gh release upload $tag @assets --clobber --repo $repo
$higherTag = git tag --sort=-version:refname |
    Where-Object { $_ -cmatch '^v\d+\.\d+\.\d+$' } |
    Select-Object -First 1
$latest = if ($higherTag -and [version]$higherTag.Substring(1) -gt [version]$Version) {
    'false'
} else {
    'true'
}
gh release edit $tag --draft=false "--latest=$latest" --repo $repo
