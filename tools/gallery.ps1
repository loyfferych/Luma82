# Run in a Windows x64 developer shell with Rust and FFmpeg on PATH.
param([switch]$EncodeOnly)
$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    if (!$EncodeOnly) {
        cargo test --offline --locked --release gallery::render_docs -- --ignored --exact
        if ($LASTEXITCODE) { throw 'Documentation render failed' }
    }
    $frames = 'target/gallery'
    $images = 'docs/images'
    New-Item -ItemType Directory -Force $images | Out-Null
    foreach ($name in 'lighting','keys','macros','tester','automation') {
        Copy-Item -LiteralPath "$frames/$name.png" -Destination $images -Force
    }
    Copy-Item -LiteralPath "$frames/signal110.png" -Destination "$images/music.png" -Force
    $graph = @(
        '[0:v]crop=904:360:223:103,scale=600:240:flags=lanczos,pad=616:250:0:0:color=0x101217[k]',
        '[1:v]split[ui][bars]',
        '[bars]crop=516:94:225:585,scale=600:110:flags=lanczos,pad=616:110:0:0:color=0x101217[b]',
        '[k][b]vstack=inputs=2[left]',
        '[ui]crop=520:360:223:103[right]',
        '[left][right]hstack=inputs=2,pad=1160:380:12:0:color=0x101217[body]',
        '[2:v]crop=1160:80:0:0[title]',
        '[title][body]vstack=inputs=2:shortest=1,framestep=2,scale=928:-2:flags=lanczos,setsar=1,split[video][colors]',
        '[colors]palettegen=max_colors=160:stats_mode=full[p]',
        '[video][p]paletteuse=dither=none:diff_mode=rectangle'
    ) -join ';'
    ffmpeg -hide_banner -loglevel error -y -framerate 25 -i "$frames/board%03d.png" -framerate 25 -i "$frames/signal%03d.png" -loop 1 -framerate 25 -i "$frames/header.png" -filter_complex $graph -frames:v 100 -loop 0 "$images/music.gif"
    if ($LASTEXITCODE) { throw 'GIF encoding failed' }
} finally {
    Pop-Location
}
