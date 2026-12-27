# Build an optional presentation from this project's own isolated test DIBs.
# The desktop executable never invokes this script. See docs/film.md.
[CmdletBinding()]
param(
    [string]$FFmpeg = 'ffmpeg.exe',
    [string]$Music,
    [string]$Output,
    [switch]$Offline,
    [switch]$ReuseFrames,
    [switch]$Draft,
    [int[]]$Review
)
. (Join-Path $PSScriptRoot 'common.ps1')
Push-Location -LiteralPath $Project
try {
    Initialize-LumiRust -Offline:$Offline
    $compiler = Join-Path $env:SystemRoot 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
    if (-not (Test-Path -LiteralPath $compiler)) {throw 'Install .NET Framework 4.8 first.'}
    $stage = Join-Path $Project '.qa\film'
    [void][IO.Directory]::CreateDirectory($stage)
    if (-not $Review) {
        $encoder = (Get-Command -Name $FFmpeg -CommandType Application -ErrorAction Stop).Source
        if ($Music) { $track = (Resolve-Path -LiteralPath $Music).Path }
        if (-not $Output) {
            $Output = Join-Path $stage ('intro-' + [guid]::NewGuid().ToString('N') + '.mp4')
        }
        $Output = [IO.Path]::GetFullPath($Output)
        if (Test-Path -LiteralPath $Output) {throw 'Choose a fresh output path.'}
    }
    if (-not $ReuseFrames) {
        Invoke-LumiCargo @('test','--locked','--bin','lumi','desktop_film','--','--ignored','--nocapture')
    }
    $director = Join-Path $stage 'film.exe'
    & $compiler /nologo /target:exe /platform:x64 /optimize+ /codepage:65001 /r:System.Drawing.dll "/out:$director" .\scripts\film.cs
    if ($LASTEXITCODE -ne 0) { throw 'Could not compile the film compositor.' }
    if ($Review) {
        & $director review @Review
        if ($LASTEXITCODE -ne 0) { throw 'Could not render review frames.' }
        Write-Output "Frames in $stage"
        return
    }
    $video = if ($Music) {Join-Path $stage ('silent-' + [guid]::NewGuid().ToString('N') + '.mp4')} else {$Output}
    $mode = if ($Draft) {'draft'} else {'render'}
    & $director $mode $encoder $video
    if ($LASTEXITCODE -ne 0) { throw 'Could not render the video.' }
    if ($Music) {
        & $encoder -nostdin -n -hide_banner -loglevel error -i $video -i $track -map 0:v:0 -map 1:a:0 -c:v copy -c:a aac -b:a 192k -ar 48000 -af 'atempo=0.944,volume=6dB,afade=t=out:st=58:d=1.93' -t 60 -metadata 'title=LUMI · 住在桌面边上的小狐狸' -metadata 'comment=Windows 产品介绍 · 原生图层、脚本交互、合成背景与测试数据' -movflags +faststart $Output
        if ($LASTEXITCODE -ne 0) { throw 'Could not add the soundtrack.' }
    }
    & $encoder -v error -xerror -nostdin -i $Output -f null -
    if ($LASTEXITCODE -ne 0) {throw 'Presentation did not decode cleanly.'}
    Get-FileHash -LiteralPath $Output -Algorithm SHA256
} finally {
    Restore-LumiEnvironment
    Pop-Location
}

