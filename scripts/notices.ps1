# Generate notices from the actual locked, target-filtered crate sources.
. (Join-Path $PSScriptRoot 'common.ps1')
function Write-LumiNotices {
    param([Parameter(Mandatory)]$Metadata, [Parameter(Mandatory)][string]$OutFile)
    $lines = [System.Collections.Generic.List[string]]::new()
    $lines.Add('LUMI  |  Third-party notices')
    $lines.Add('')
    $lines.Add('The following crate licenses are reproduced for the Windows x64 build,')
    $lines.Add('including development dependencies used by the examples and tests.')
    $lines.Add('Where a crate offers a choice, the MIT license is used when available.')
    $lines.Add('Additional Unicode terms are included for unicode-ident.')
    $lines.Add('Rust standard library notices for the supplied release are in licenses/.')
    $lines.Add('The operating system and external model services are not distributed.')
    foreach ($pkg in ($Metadata.packages | Sort-Object name,version)) {
        if ($pkg.name -eq 'lumi') { continue }
        $root = Split-Path -Parent $pkg.manifest_path
        $files = Get-ChildItem -LiteralPath $root -File | Where-Object {
            $_.Name -match '^LICENSE(-MIT|-UNICODE)?(\.md|\.txt)?$'
        }
        if ($pkg.license -match 'MIT') {
            $mit = @($files | Where-Object { $_.Name -match '^LICENSE-MIT' })
            if ($mit.Count -gt 0) {
                $files = @($files | Where-Object { $_.Name -match '^LICENSE-(MIT|UNICODE)' })
            }
        }
        if (-not $files) { throw "No license found for $($pkg.name) $($pkg.version)" }
        $lines.Add('')
        $lines.Add(('=' * 72))
        $lines.Add("$($pkg.name) $($pkg.version)  |  $($pkg.license)")
        $lines.Add("https://crates.io/crates/$($pkg.name)/$($pkg.version)")
        foreach ($item in $files) {
            $lines.Add('')
            $lines.Add($item.Name)
            $lines.Add([IO.File]::ReadAllText($item.FullName).Trim().Replace(([char]13).ToString(),''))
        }
    }
    [IO.File]::WriteAllText($OutFile, ($lines -join [char]10) + [char]10, [Text.UTF8Encoding]::new($false))
}

