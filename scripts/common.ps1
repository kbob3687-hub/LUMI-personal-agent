# PowerShell 7+ on x64 Windows. Toolchain changes are confined to this process.
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$Project = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
$LumiVendorConfig = Join-Path $Project '.cargo\offline.toml'
$LumiOriginalEnvironment = @{
    Path = $env:Path
    CargoHome = $env:CARGO_HOME
    Offline = $env:CARGO_NET_OFFLINE
    Studio = $env:LUMI_STUDIO
}
function Restore-LumiEnvironment {
    $env:Path = $LumiOriginalEnvironment.Path
    $env:CARGO_HOME = $LumiOriginalEnvironment.CargoHome
    $env:CARGO_NET_OFFLINE = $LumiOriginalEnvironment.Offline
    $env:LUMI_STUDIO = $LumiOriginalEnvironment.Studio
}
function Initialize-LumiRust {
    param([switch]$Offline)
    if (-not $IsWindows -or -not [Environment]::Is64BitOperatingSystem) {
        throw 'Use 64-bit Windows to build the desktop application.'
    }
    if (-not (Get-Command -Name cargo -CommandType Application -ErrorAction SilentlyContinue)) {
        $isolated = Join-Path $Project '.tools\rust'
        if (-not (Test-Path -LiteralPath (Join-Path $isolated 'bin\cargo.exe'))) {
            throw 'Install Rust stable with Cargo, rustfmt and Clippy. See README.md.'
        }
        $compiler = Join-Path $isolated 'bin'
        $linker = Join-Path $isolated 'lib\rustlib\x86_64-pc-windows-gnu\bin'
        $env:Path = "$compiler;$linker;$env:Path"
        $env:CARGO_HOME = Join-Path $Project '.tools\cargo'
    }
    if ($Offline) {
        $env:CARGO_NET_OFFLINE = 'true'
    }
}
function Invoke-LumiCargo {
    param([string[]]$Arguments)
    $epoch = $env:SOURCE_DATE_EPOCH
    $encoded = $env:CARGO_ENCODED_RUSTFLAGS
    try {
        if ($Arguments -contains '--release') {
            # MinGW honors SOURCE_DATE_EPOCH for PE headers. Rust embeds paths
            # to library sources in panic locations even after symbol stripping.
            if (-not $epoch) { $env:SOURCE_DATE_EPOCH='946684800' }
            if (-not $encoded -and -not $env:RUSTFLAGS) {
                $cache = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
                $cache = [IO.Path]::GetFullPath($cache)
                # A local .tools/cargo may be under the project. Rust uses the
                # last matching prefix. Separate flags with ASCII unit separators.
                $flags = @(
                    "--remap-path-prefix=$Project=project",
                    "--remap-path-prefix=$cache=cargo",
                    "--remap-path-prefix=$Project\vendor=crates",
                    '--remap-path-prefix=vendor=crates'
                )
                foreach ($registry in (Get-ChildItem -LiteralPath (Join-Path $cache 'registry\src') -Directory -ErrorAction SilentlyContinue)) {
                    $flags += "--remap-path-prefix=$($registry.FullName)=crates"
                }
                if (rustc -vV | Where-Object { $_ -eq 'host: x86_64-pc-windows-gnu' }) {
                    # Use the toolchain's linker. GNU ld can vary .idata order
                    # with random temporary import names across clean builds.
                    $flags += @('-Clinker=rust-lld','-Clinker-flavor=ld.lld','-Clink-self-contained=yes')
                }
                $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]31
            }
        }
        if ($Arguments[0] -ne 'fmt' -and (Test-Path -LiteralPath $LumiVendorConfig -PathType Leaf)) {
            $Arguments = @($Arguments[0], '--config', $LumiVendorConfig) + @($Arguments | Select-Object -Skip 1)
        }
        & cargo @Arguments
        if ($LASTEXITCODE -ne 0) {
            throw "cargo $($Arguments -join ' ') failed with code $LASTEXITCODE."
        }
    } finally {
        $env:SOURCE_DATE_EPOCH = $epoch
        $env:CARGO_ENCODED_RUSTFLAGS = $encoded
    }
}
function Get-LumiMetadata {
    $hostLine = rustc -vV | Where-Object { $_ -like 'host: *' }
    $triple = ($hostLine -replace '^host:\s+', '').Trim()
    if ($triple -notin 'x86_64-pc-windows-gnu','x86_64-pc-windows-msvc') {
        throw "Unsupported Rust target $triple."
    }
    $options = @()
    if (Test-Path -LiteralPath $LumiVendorConfig -PathType Leaf) {
        $options = @('--config', $LumiVendorConfig)
    }
    $raw = & cargo metadata @options --locked --format-version 1 --filter-platform $triple
    if ($LASTEXITCODE -ne 0) { throw 'Unable to resolve the locked dependency set.' }
    return ($raw | ConvertFrom-Json -Depth 100)
}

