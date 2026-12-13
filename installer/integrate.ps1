param(
    [Parameter(Mandatory)]
    [ValidateSet('EnableAlias', 'DisableAlias', 'Uninstall')]
    [string]$Mode
)

$ErrorActionPreference = 'Stop'

function Update-ProfileAlias([string]$Path, [bool]$Enabled) {
    $aliasLine = 'Set-Alias -Name ls -Value wlsd.exe -Option AllScope -Force # wlsd installer alias'
    $original = ''
    $encoding = [Text.UTF8Encoding]::new($false)
    if ([IO.File]::Exists($Path)) {
        # An encoding that maps every byte lets us round-trip BOM-less profiles.
        # StreamReader detects and preserves the encoding of profiles with a BOM.
        $reader = [IO.StreamReader]::new($Path, [Text.Encoding]::GetEncoding(28591), $true)
        try {
            $original = $reader.ReadToEnd()
            $encoding = $reader.CurrentEncoding
        } finally {
            $reader.Dispose()
        }
    } elseif (!$Enabled) {
        return
    }

    $newline = if ($original -match '(?<!\r)\n') { "`n" } else { "`r`n" }
    $pattern = '(?m)^Set-Alias -Name ls -Value wlsd\.exe -Option AllScope -Force # wlsd installer alias(?:\r?\n|\z)'
    $updated = [regex]::Replace($original, $pattern, '')
    if ($Enabled) {
        if ($updated.Length -gt 0 -and !$updated.EndsWith("`n")) {
            $updated += $newline
        }
        $updated += $aliasLine + $newline
    }
    if ($updated -cne $original) {
        [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($Path))
        [IO.File]::WriteAllText($Path, $updated, $encoding)
    }
}

function Update-UserPath([bool]$Removing) {
    $marker = Join-Path $PSScriptRoot '.path-managed'
    $environment = [Microsoft.Win32.Registry]::CurrentUser.CreateSubKey('Environment')
    try {
        $rawPath = $environment.GetValue('Path', $null,
            [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
        $kind = if ($null -eq $rawPath) {
            [Microsoft.Win32.RegistryValueKind]::ExpandString
        } else {
            $environment.GetValueKind('Path')
        }
        if ($Removing) {
            if ([IO.File]::Exists($marker)) {
                if ($null -ne $rawPath) {
                    $parts = @($rawPath.Split(';') | Where-Object { $_ -ine $PSScriptRoot })
                    $environment.SetValue('Path', ($parts -join ';'), $kind)
                }
                [IO.File]::Delete($marker)
            }
            return
        }

        foreach ($part in ([string]$rawPath).Split(';')) {
            $expanded = [Environment]::ExpandEnvironmentVariables($part.Trim().Trim('"'))
            if ($expanded.TrimEnd('\') -ieq $PSScriptRoot.TrimEnd('\')) {
                return
            }
        }
        [IO.File]::WriteAllText($marker, '')
        $newPath = if ([string]::IsNullOrEmpty($rawPath)) {
            $PSScriptRoot
        } else {
            "$rawPath;$PSScriptRoot"
        }
        $environment.SetValue('Path', $newPath, $kind)
    } finally {
        $environment.Dispose()
    }
}

$failure = $false
try {
    Update-UserPath -Removing ($Mode -eq 'Uninstall')
} catch {
    [Console]::Error.WriteLine($_)
    $failure = $true
}

$documents = [Environment]::GetFolderPath('MyDocuments', 'DoNotVerify')
if ($documents) {
    foreach ($edition in @('PowerShell', 'WindowsPowerShell')) {
        try {
            $profilePath = Join-Path $documents "$edition\profile.ps1"
            Update-ProfileAlias -Path $profilePath -Enabled ($Mode -eq 'EnableAlias')
        } catch {
            [Console]::Error.WriteLine($_)
            $failure = $true
        }
    }
} elseif ($Mode -eq 'EnableAlias') {
    [Console]::Error.WriteLine('Could not locate the Documents folder for PowerShell profiles.')
    $failure = $true
}
exit [int]$failure
