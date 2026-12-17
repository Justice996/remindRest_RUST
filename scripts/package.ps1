# Run with PowerShell 7 after cargo build --release --locked.
param([string]$OutputDirectory = (Join-Path $PSScriptRoot '..\dist'))

$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $json = cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw 'Could not read Cargo metadata.' }
    $metadata = $json | ConvertFrom-Json -AsHashtable
    $package = $metadata.packages | Where-Object { $_.id -eq $metadata.resolve.root }
    $version = $env:REMINDREST_VERSION ?? $package.version
    if ($version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') { throw 'Invalid release version.' }

    $exe = Get-Item -LiteralPath (Join-Path $metadata.target_directory 'release\RemindRest.exe')
    if ($exe.VersionInfo.ProductName -ne 'RemindRest' -or $exe.VersionInfo.FileVersion -ne $version) {
        throw "Bad executable metadata. Expected RemindRest $version, got $($exe.VersionInfo.FileVersion)."
    }

    $fonts = $metadata.packages | Where-Object { $_.name -eq 'epaint_default_fonts' }
    $licenses = Get-ChildItem -LiteralPath (Join-Path (Split-Path $fonts.manifest_path) 'fonts') -Filter '*.txt' -File
    if (-not $licenses) { throw 'Missing bundled font license files.' }

    $dir = New-Item -ItemType Directory -Force -Path $OutputDirectory
    $zipPath = Join-Path $dir.FullName "RemindRest-v$version-windows-x64.zip"
    $archive = [IO.Compression.ZipFile]::Open($zipPath, [IO.Compression.ZipArchiveMode]::Create)
    try {
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $exe.FullName, $exe.Name)
        foreach ($file in $licenses) {
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $file.FullName, "font-licenses/$($file.Name)")
        }
    } finally {
        $archive.Dispose()
    }
    Get-FileHash -LiteralPath $zipPath -Algorithm SHA256
} finally {
    Pop-Location
}
