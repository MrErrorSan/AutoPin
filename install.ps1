# Installs or updates AutoPin: downloads the latest release's setup, checks it, installs it and opens AutoPin.
#
#   irm https://raw.githubusercontent.com/MrErrorSan/AutoPin/main/install.ps1 | iex

# In a script block, so nothing leaks into the session that runs this, and a cut-off download runs nothing.
& {
    $ErrorActionPreference = 'Stop'
    $ProgressPreference = 'SilentlyContinue'   # Windows PowerShell downloads far slower with its progress bar
    $repo = 'MrErrorSan/AutoPin'

    if ([Environment]::OSVersion.Version.Build -lt 26100) { throw 'AutoPin needs Windows 11 version 24H2 or later.' }
    $version = (Invoke-RestMethod "https://api.github.com/repos/$repo/releases/latest").tag_name -replace '^v', ''
    if (-not $version) { throw "Couldn't find the latest release. See https://github.com/$repo/releases" }

    $name = "AutoPin-Setup-$version.exe"
    $folder = Join-Path ([IO.Path]::GetTempPath()) "autopin-$([guid]::NewGuid())"
    New-Item -ItemType Directory $folder | Out-Null
    try {
        Write-Host "Downloading AutoPin $version"
        foreach ($file in $name, 'SHA256SUMS.txt') {
            try {
                Invoke-WebRequest -UseBasicParsing "https://github.com/$repo/releases/download/v$version/$file" -OutFile "$folder\$file"
            } catch {
                # Not its own text, which can be GitHub's whole error page.
                throw "Couldn't download $file for version $version. Nothing was installed."
            }
        }

        $line = Get-Content "$folder\SHA256SUMS.txt" | Where-Object { $_ -match "^[0-9a-f]{64} [ *]$([regex]::Escape($name))$" }
        if (-not $line) { throw "The release has no checksum for $name. Nothing was installed." }
        if ((Get-FileHash -Algorithm SHA256 "$folder\$name").Hash -ne $line.Substring(0, 64)) {
            throw "The download doesn't match its checksum. Nothing was installed; try again."
        }

        Write-Host 'Installing'
        # Not -Wait: that would also wait for the app the setup starts.
        $setup = Start-Process "$folder\$name" '/SILENT' -PassThru
        $setup.WaitForExit()
        if ($setup.ExitCode) { throw "The setup didn't finish (code $($setup.ExitCode))." }

        # The setup's AppId, in packaging/windows/AutoPin.iss.
        $key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{B2D1A5C7-3F0E-4B8E-9A64-7C1E5D20F9A3}_is1'
        Start-Process (Join-Path (Get-ItemProperty $key).InstallLocation 'autopin.exe')
        Write-Host "AutoPin $version is installed."
    } finally {
        Remove-Item -Recurse -Force $folder -ErrorAction Ignore
    }
}
