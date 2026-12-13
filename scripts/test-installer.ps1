param(
    [Parameter(Mandatory)]
    [ValidatePattern('^\d+\.\d+\.\d+$')]
    [string]$Version
)

$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -cne 'true' -or !$env:RUNNER_TEMP) {
    throw 'The installer smoke test changes PATH and profiles on a disposable GitHub runner.'
}

$setup = (Resolve-Path -LiteralPath "target/release-assets/wlsd-setup-$Version-windows-x64.exe").Path
$destination = Join-Path $env:RUNNER_TEMP "wlsd smoke test $([guid]::NewGuid().ToString('N'))"
$documents = [Environment]::GetFolderPath('MyDocuments', 'DoNotVerify')
$profiles = @('PowerShell', 'WindowsPowerShell') | ForEach-Object {
    Join-Path $documents "$_/profile.ps1"
}

function Invoke-SetupProcess([string]$File, [string[]]$Arguments, [string]$Phase) {
    $log = Join-Path $env:RUNNER_TEMP "wlsd-$Phase.log"
    $process = Start-Process -FilePath $File -ArgumentList (
        @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/LOG=`"$log`"") + $Arguments
    ) -WindowStyle Hidden -Wait -PassThru
    if ($process.ExitCode -ne 0) {
        if (Test-Path -LiteralPath $log) { Get-Content -LiteralPath $log }
        throw "Setup phase '$Phase' returned $($process.ExitCode)."
    }
}

function Assert-Installation([string]$Mode, [bool]$AliasEnabled) {
    $settings = Get-Content -Raw -LiteralPath (Join-Path $destination 'wlsd.ini')
    if ($settings -notmatch "(?m)^color=$Mode\r?$" -or $settings -notmatch "(?m)^icon=$Mode\r?$") {
        throw "The installer did not save both display preferences as '$Mode'."
    }
    foreach ($profilePath in $profiles) {
        $count = if (Test-Path -LiteralPath $profilePath) {
            @(Select-String -LiteralPath $profilePath -SimpleMatch '# wlsd installer alias').Count
        } else {
            0
        }
        if ($count -ne [int]$AliasEnabled) { throw "Unexpected alias state in $profilePath." }
    }
}

$targetArg = "/DIR=`"$destination`""
try {
    Invoke-SetupProcess $setup @($targetArg, '/TASKS=alias,color,icons') 'enable'
    Assert-Installation 'auto' $true
    if ((& (Join-Path $destination 'wlsd.exe') --version) -cne "wlsd $Version") {
        throw 'The installed executable has the wrong version.'
    }
    if ($destination -notin ([Environment]::GetEnvironmentVariable('Path', 'User') -split ';')) {
        throw 'The installer did not add its directory to the user PATH.'
    }

    Invoke-SetupProcess $setup @($targetArg, '/MERGETASKS=!alias,!color,!icons') 'disable'
    Assert-Installation 'never' $false
} finally {
    $uninstaller = Join-Path $destination 'unins000.exe'
    if (Test-Path -LiteralPath $uninstaller) {
        Invoke-SetupProcess $uninstaller @() 'uninstall'
        if ((Test-Path -LiteralPath (Join-Path $destination 'wlsd.exe')) -or
            $destination -in ([Environment]::GetEnvironmentVariable('Path', 'User') -split ';')) {
            throw 'The uninstaller left the executable or the managed PATH entry behind.'
        }
    }
}
