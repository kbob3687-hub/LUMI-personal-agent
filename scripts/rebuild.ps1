# Rebuild from exactly the supplied ZIPs. Requires Python 3.11+ and Rust.
# Extracts go under .qa and independent compiler artifacts under target.
# No installed user profile, system CARGO_HOME, or previous target directory is used.
[CmdletBinding()]
param([switch]$RequireIdentical)
. (Join-Path $PSScriptRoot 'common.ps1')
$previousTarget = $env:CARGO_TARGET_DIR
Push-Location -LiteralPath $Project
try {
    Initialize-LumiRust -Offline
    & python (Join-Path $PSScriptRoot 'verify-release.py')
    if ($LASTEXITCODE -ne 0) { throw 'Invalid release. Check the packages before rebuilding.' }
    $dist = Join-Path $Project 'dist'
    $version = (Get-Item -LiteralPath (Join-Path $Project 'LUMI.exe')).VersionInfo.ProductVersion
    $base = "LUMI-$version"
    $entries = Get-Content -LiteralPath (Join-Path $dist 'SHA256SUMS.txt')
    $packages = @("$base-source.zip", "$base-dependencies.zip", "$base-windows-x64.zip")
    foreach ($name in $packages) {
        if (-not ($entries | Where-Object { $_.EndsWith("  $name") })) {
            throw 'Create all archives with scripts\package.ps1 -IncludeDependencies first.'
        }
    }
    $tag = [guid]::NewGuid().ToString('N').Substring(0,12)
    $work = Join-Path $Project ('.qa\离线 复核-' + $tag)
    if (Test-Path -LiteralPath $work) { throw 'Use a new working folder.' }
    [void][IO.Directory]::CreateDirectory($work)
    Write-Output "Extracting verified archives into $work"
    foreach ($name in $packages) {
        [IO.Compression.ZipFile]::ExtractToDirectory((Join-Path $dist $name), $work)
    }
    $source = Join-Path $work "$base-source"
    $release = Join-Path $work "$base\LUMI.exe"
    $env:CARGO_HOME = Join-Path $work 'empty-cache'
    # Keep both independent outputs under the same target parent. MinGW LLD
    # sorts imports by library path. With ThinLTO, the temporary std archive
    # lives in the output tree, so moving it across the sysroot's sort order
    # changes the import table even with the same source and timestamp.
    $env:CARGO_TARGET_DIR = Join-Path $Project ("target\rebuild-" + $tag)
    if (Test-Path -LiteralPath $env:CARGO_TARGET_DIR) { throw 'Use a fresh target directory.' }
    if (Test-Path -LiteralPath $env:CARGO_HOME) { throw 'This test needs a new Cargo cache.' }
    & (Join-Path $source 'scripts\check.ps1') -Offline
    $rebuilt = Join-Path $env:CARGO_TARGET_DIR 'release\lumi.exe'
    & python (Join-Path $source 'scripts\verify-release.py') --exe $rebuilt
    if ($LASTEXITCODE -ne 0) { throw 'The rebuilt application did not pass PE checks.' }
    $before = (Get-FileHash -LiteralPath $release -Algorithm SHA256).Hash
    $after = (Get-FileHash -LiteralPath $rebuilt -Algorithm SHA256).Hash
    Write-Output "Supplied EXE   $before"
    Write-Output "Rebuilt EXE    $after"
    if ($before -ne $after) {
        $reason = 'Different binaries. Check Rust version, target, build flags and toolchain.'
        if ($RequireIdentical) { throw $reason }
        Write-Warning $reason
    } else {
        Write-Output 'Offline rebuild matches the supplied EXE.'
    }
} finally {
    $env:CARGO_TARGET_DIR = $previousTarget
    Restore-LumiEnvironment
    Pop-Location
}

