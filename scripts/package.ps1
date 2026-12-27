# PowerShell 7+. No installer, network publication, upload, or change to the registry.
[CmdletBinding()]
param([switch]$Offline, [switch]$SkipBuild, [switch]$SkipRootCopy, [switch]$IncludeDependencies)
. (Join-Path $PSScriptRoot 'notices.ps1')
Push-Location -LiteralPath $Project

function Get-LumiHash {
    param([string]$File)
    return (Get-FileHash -LiteralPath $File -Algorithm SHA256).Hash.ToLowerInvariant()
}
function New-LumiArchive {
    param([string]$Path,[string]$Top,[System.Collections.IDictionary]$Files)
    # Fixed time and ordering make repeated archives of the same input stable.
    $date = [DateTimeOffset]::new(2000,1,1,0,0,0,[TimeSpan]::Zero)
    $stream = [IO.File]::Open($Path,[IO.FileMode]::Create,[IO.FileAccess]::ReadWrite,[IO.FileShare]::None)
    try {
        $zip = [IO.Compression.ZipArchive]::new($stream,[IO.Compression.ZipArchiveMode]::Create,$true)
        try {
            foreach ($name in ($Files.Keys | Sort-Object -CaseSensitive)) {
                $source = Get-Item -LiteralPath $Files[$name]
                if ($source.PSIsContainer -or ($source.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                    throw "Archive input must be a regular file. $name"
                }
                $entry = $zip.CreateEntry("$Top/$name",[IO.Compression.CompressionLevel]::Optimal)
                $entry.LastWriteTime = $date
                $inputFile = [IO.File]::OpenRead($source.FullName)
                try {
                    $outputFile = $entry.Open()
                    try { $inputFile.CopyTo($outputFile) } finally { $outputFile.Dispose() }
                } finally { $inputFile.Dispose() }
            }
        } finally { $zip.Dispose() }
    } finally { $stream.Dispose() }
    $check = [IO.Compression.ZipFile]::OpenRead($Path)
    try {
        if ($check.Entries.Count -ne $Files.Count) {throw "Archive count mismatch in $Path"}
        foreach ($entry in $check.Entries) {
            $name = $entry.FullName.Substring($Top.Length+1)
            if (-not $Files.Contains($name)) {throw "Unexpected item $name"}
            $sourceDigest = Get-LumiHash -File $Files[$name]
            $inputFile = $entry.Open()
            try {
                $digest = (Get-FileHash -InputStream $inputFile -Algorithm SHA256).Hash.ToLowerInvariant()
                if ($digest -ne $sourceDigest) { throw "Archive verification failed for $name" }
            } finally { $inputFile.Dispose() }
        }
    } finally { $check.Dispose() }
}
try {
    Initialize-LumiRust -Offline:$Offline
    if (-not $SkipBuild) { Invoke-LumiCargo @('build','--release','--locked') }
    $metadata = Get-LumiMetadata
    $version = ($metadata.packages | Where-Object name -EQ 'lumi').version
    $exe = Join-Path $metadata.target_directory 'release\lumi.exe'
    if ((Get-Item -LiteralPath $exe).VersionInfo.ProductVersion -ne $version) {
        throw "Executable version does not match $version."
    }
    $dist = Join-Path $Project 'dist'
    [void][IO.Directory]::CreateDirectory($dist)
    Write-LumiNotices $metadata (Join-Path $Project 'THIRD_PARTY_NOTICES.txt')
    $app = [ordered]@{'LUMI.exe'=$exe}
    foreach ($name in @('QUICKSTART.txt','LICENSE','THIRD_PARTY_NOTICES.txt','docs/privacy.md','docs/models.md')) {
        $app[$name]=Join-Path $Project $name
    }
    $src = [ordered]@{}
    $src['.cargo/config.toml'] = Join-Path $Project '.cargo\config.toml'
    foreach ($name in @('licenses/rust-MIT.txt','licenses/rust-1.101.0-library.html')) {
        $app[$name]=Join-Path $Project $name
        $src[$name]=Join-Path $Project $name
    }
    foreach ($name in @('.gitattributes','.gitignore','.editorconfig','Cargo.toml','Cargo.lock','build.rs','README.md','LICENSE','QUICKSTART.txt','SECURITY.md','CONTRIBUTING.md','CHANGELOG.md','THIRD_PARTY_NOTICES.txt')) {
        $src[$name]=Join-Path $Project $name
    }
    foreach ($folder in @('assets','docs','examples','scripts','src','tests')) {
        $files = Get-ChildItem -LiteralPath (Join-Path $Project $folder) -Recurse -File -Force
        foreach ($file in $files) {
            $name=[IO.Path]::GetRelativePath($Project,$file.FullName).Replace('\','/')
            if ($name -notmatch '^(assets/[\w-]+\.(ico|png|manifest)|docs/[\w-]+\.md|docs/media/[\w-]+\.(png|gif)|docs/measurements/(?:soak(?:-initial-panels)?|desktop-120)\.csv|scripts/[\w-]+\.(ps1|py)|scripts/film\.cs|(?:examples|src|tests)/(?:[\w-]+/)*[\w-]+\.rs)$') {
                throw "Unexpected input under a source directory. Review $name before packaging."
            }
            $src[$name]=$file.FullName
        }
    }
    $base="LUMI-$version"
    $portable=Join-Path $dist "$base-windows-x64.zip"
    $source=Join-Path $dist "$base-source.zip"
    New-LumiArchive -Path $portable -Top $base -Files $app
    New-LumiArchive -Path $source -Top "$base-source" -Files $src
    $digest = Get-LumiHash -File $exe
    if (-not $SkipRootCopy) {
        $copy=Join-Path $Project 'LUMI.exe'
        if (-not (Test-Path -LiteralPath $copy) -or (Get-LumiHash -File $copy) -ne $digest) {
            Copy-Item -LiteralPath $exe -Destination $copy -Force
        }
        if ((Get-LumiHash -File $copy) -ne $digest) { throw 'Executable copy verification failed.' }
    }
    $sums = @("$digest  LUMI.exe")
    $archives = @($portable,$source)
    if ($IncludeDependencies) {
        & python (Join-Path $PSScriptRoot 'bundle-deps.py')
        if ($LASTEXITCODE -ne 0) { throw 'Unable to prepare offline dependencies.' }
        $archives += Join-Path $dist "$base-dependencies.zip"
    }
    foreach ($path in $archives) {
        $sums += "$(Get-LumiHash -File $path)  $([IO.Path]::GetFileName($path))"
    }
    [IO.File]::WriteAllLines((Join-Path $dist 'SHA256SUMS.txt'),[string[]]$sums,[Text.UTF8Encoding]::new($false))
    Write-Output $sums
    Write-Output "Verified $($app.Count) portable and $($src.Count) source files."
} finally {
    Restore-LumiEnvironment
    Pop-Location
}

