# Run using PowerShell 7+ on Windows. .\scripts\check.ps1 [-Offline] [-Studio] [-Native]
[CmdletBinding()]
param([switch]$Offline, [switch]$Studio, [switch]$Native)
. (Join-Path $PSScriptRoot 'common.ps1')
Push-Location -LiteralPath $Project
try {
    Initialize-LumiRust -Offline:$Offline
    if ($Studio) { $env:LUMI_STUDIO = '1' }
    Invoke-LumiCargo @('fmt','--all','--','--check')
    Invoke-LumiCargo @('clippy','--all-targets','--locked','--','-D','warnings')
    Invoke-LumiCargo @('test','--all-targets','--locked')
    Invoke-LumiCargo @('test','--doc','--locked')
    Invoke-LumiCargo @('run','--locked','--example','learning_lab')
    Invoke-LumiCargo @('build','--release','--locked')
    if ($Studio) {
        foreach ($example in 'gestures','studio','showcase','postcards','render_cost','life_lab','year','attention_lab') {
            Invoke-LumiCargo @('run','--locked','--release','--example',$example)
        }
    }
    if ($Native) {
        $meta = Get-LumiMetadata
        $file = Join-Path $meta.target_directory 'release\lumi.exe'
        $process = Start-Process -FilePath $file -ArgumentList '--verify' -Wait -PassThru -WindowStyle Hidden -WorkingDirectory $Project
        if ($process.ExitCode -ne 0) { throw 'Native checks failed. See .qa/verification-error.txt.' }
        $result = Get-Content -Raw -LiteralPath '.qa\verification.json' | ConvertFrom-Json
        if (-not $result.complete -or $result.real_profile -or $result.default_learning) {
            throw 'Native checks incomplete or entered a real profile.'
        }
        Write-Output "Native desktop checks passed. $($result.stages) stages at $($result.dpi) DPI."
    }
} finally {
    Restore-LumiEnvironment
    Pop-Location
}

