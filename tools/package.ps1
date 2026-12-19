# Package the release with an explicit allowlist. Never copy a live LumaData folder.
param([string]$Tag = '')
$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $metadata = cargo metadata --format-version 1 --no-deps --locked --offline | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read Cargo metadata' }
    $version = $metadata.packages[0].version
    if ($version -notmatch '^\d+\.\d+\.\d+$' -or ($Tag -and $Tag -cne "v$version")) {
        throw 'Tag must match v<version> from Cargo.toml'
    }
    $binary = Get-Item -LiteralPath 'target/release/Luma82.exe'
    if ($binary.VersionInfo.ProductVersion -ne $version) { throw 'Rebuild with matching resource version' }
    if (!(Test-Path -LiteralPath "release-notes/v$version.md")) { throw 'Release notes missing' }
    $out = New-Item -ItemType Directory -Force "dist/v$version"
    $zip = Join-Path $out.FullName "Luma82-$version-windows-x64.zip"
    $exe = Join-Path $out.FullName 'Luma82.exe'
    Copy-Item -LiteralPath $binary.FullName -Destination $exe -Force
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $files = [ordered]@{
        'Luma82.exe' = $exe
        'README.md' = 'docs/QUICKSTART.md'
        'README.ru.md' = 'README.ru.md'
        'TECHNICAL.md' = 'TECHNICAL.md'
        'NOTICE.md' = 'NOTICE.md'
    }
    $stream = [IO.File]::Create($zip)
    try {
        $archive = [IO.Compression.ZipArchive]::new($stream,[IO.Compression.ZipArchiveMode]::Create)
        try {
            foreach ($item in $files.GetEnumerator()) {
                $path = (Resolve-Path -LiteralPath $item.Value).Path
                [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive,$path,"Luma82/$($item.Key)")
            }
        } finally { $archive.Dispose() }
    } finally { $stream.Dispose() }
    $hashes = foreach ($asset in $exe, $zip) {
        $hash = (Get-FileHash -LiteralPath $asset -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $([IO.Path]::GetFileName($asset))"
    }
    Set-Content -LiteralPath (Join-Path $out.FullName 'SHA256SUMS.txt') -Encoding ascii -Value $hashes
    Write-Output $hashes
} finally {
    Pop-Location
}
