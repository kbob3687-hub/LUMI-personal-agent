# Verify two real GUI launches with a throw-away LOCALAPPDATA under .qa.
# Never close an existing pet or send commands to a foreign window.
[CmdletBinding()]
param(
    [string]$Executable,
    [string]$Previous,
    [switch]$CheckQuick,
    [ValidateRange(0,120)][int]$SampleSeconds = 0
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$project = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))
if (-not $Executable) { $Executable = Join-Path $project 'LUMI.exe' }
$Executable = (Resolve-Path -LiteralPath $Executable).Path
if ((Get-Item -LiteralPath $Executable).VersionInfo.ProductName -ne 'LUMI') {
    throw 'Expected a LUMI desktop release.'
}
if ($Previous) {
    $Previous = (Resolve-Path -LiteralPath $Previous).Path
    if ((Get-Item -LiteralPath $Previous).VersionInfo.ProductName -ne 'LUMI') {
        throw 'Expected a previous LUMI desktop release.'
    }
}
if ($PSVersionTable.PSVersion -lt [version]'7.4') {
    throw 'PowerShell 7.4+ is needed for isolated child environment variables.'
}
if (-not ('LumiOwnedWindow' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class LumiOwnedWindow {
    [DllImport("user32.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
    private static extern IntPtr FindWindowW(string className, IntPtr unused);
    public static IntPtr Find(string className) {
        return FindWindowW(className,IntPtr.Zero);
    }
    [DllImport("user32.dll")]
    public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")]
    private static extern uint GetWindowThreadProcessId(IntPtr h,out uint id);
    [DllImport("user32.dll")]
    private static extern bool PostMessageW(IntPtr h,uint msg,UIntPtr w,IntPtr l);
    [DllImport("user32.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
    private static extern IntPtr FindWindowExW(IntPtr parent,IntPtr after,string name,IntPtr title);
    [DllImport("user32.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
    private static extern IntPtr SendMessageW(IntPtr h,uint msg,UIntPtr w,string value);
    public static bool TapOurs(IntPtr h,int pid) {
        if(!Owned(h,pid))return false;
        // Queue two messages only on our own isolated window. No system input.
        IntPtr pt = (IntPtr)((85 << 16) | 75);
        return PostMessageW(h,0x201,(UIntPtr)1,pt) && PostMessageW(h,0x202,UIntPtr.Zero,pt);
    }
    public static bool SubmitOurs(IntPtr h,int pid) {
        if(!Owned(h,pid))return false;
        IntPtr edit=FindWindowExW(h,IntPtr.Zero,"Edit",IntPtr.Zero);
        return Owned(edit,pid) && SendMessageW(edit,0x000c,UIntPtr.Zero,"陪我散步")!=IntPtr.Zero
               && PostMessageW(edit,0x0100,(UIntPtr)13,IntPtr.Zero);
    }
    public static bool Owned(IntPtr h,int pid) {
        uint id;
        return h!=IntPtr.Zero && GetWindowThreadProcessId(h,out id)!=0 && id==pid;
    }
    public static bool CloseOurs(IntPtr h,int pid) {
        return Owned(h,pid) && PostMessageW(h,0x0010,UIntPtr.Zero,IntPtr.Zero);
    }
}
'@
}
$petClass='LUMI.Desktop.Companion.v1'
$bookClass='LUMI.Notebook.v1'
if ([LumiOwnedWindow]::Find($petClass) -ne [IntPtr]::Zero) {
    throw 'An interactive LUMI is already running. The test will leave it alone.'
}
$work=Join-Path $project ('.qa\session-'+[guid]::NewGuid().ToString('N'))
[void][IO.Directory]::CreateDirectory($work)
function Start-LumiTestInstance {
    param([string]$Program)
    $options=@{
        FilePath=$Program
        WorkingDirectory=$work
        Environment=@{LOCALAPPDATA=$work}
        WindowStyle='Hidden'
        PassThru=$true
    }
    Start-Process @options
}
function Wait-LumiVisibleWindow {
    param([string]$ClassName, [Diagnostics.Process]$App)
    $watch=[Diagnostics.Stopwatch]::StartNew()
    do {
        $h=[LumiOwnedWindow]::Find($ClassName)
        if ([LumiOwnedWindow]::Owned($h,$App.Id) -and [LumiOwnedWindow]::IsWindowVisible($h)) {
            return $h
        }
        if ($App.HasExited) {throw "First instance exited unexpectedly. $($App.ExitCode)"}
        Start-Sleep -Milliseconds 80
    } while ($watch.Elapsed.TotalSeconds -lt 8)
    throw "LUMI did not display its $ClassName window."
}

$save=Join-Path $work 'LUMI\life.lumi'
$programs = @($Executable,$Executable)
if ($Previous) { $programs = @($Previous) + $programs }
$run = 0
$sampled = $false
foreach ($program in $programs) {
    $run++
    $app=Start-LumiTestInstance -Program $program
    try {
        $pet=Wait-LumiVisibleWindow -ClassName $petClass -App $app
        if ($SampleSeconds -gt 0 -and -not $sampled -and $program -eq $Executable) {
            # Only this test-owned process. Do not inspect any desktop image
            # or read the names, paths or text of other windows.
            $sampled = $true
            $app.Refresh()
            $offset=$app.TotalProcessorTime.TotalSeconds
            $samples=[Collections.Generic.List[object]]::new()
            $timer=[Diagnostics.Stopwatch]::StartNew()
            do {
                $app.Refresh()
                if ($app.HasExited) {throw 'The desktop app closed unexpectedly.'}
                $samples.Add([ordered]@{
                    seconds=$timer.Elapsed.TotalSeconds
                    cpu_seconds=($app.TotalProcessorTime.TotalSeconds - $offset)
                    visible=[LumiOwnedWindow]::IsWindowVisible($pet)
                    working_set_bytes=$app.WorkingSet64
                    handles=$app.HandleCount
                })
                if ($timer.Elapsed.TotalSeconds -ge $SampleSeconds) {break}
                Start-Sleep -Milliseconds 1000
            } while ($true)
            $last=$samples[$samples.Count-1]
            $percent=100*$last.cpu_seconds/$last.seconds/[Environment]::ProcessorCount
            $result=[ordered]@{
                version=(Get-Item -LiteralPath $program).VersionInfo.ProductVersion
                sha256=(Get-FileHash -LiteralPath $program).Hash
                logical_cpus=[Environment]::ProcessorCount
                seconds=$last.seconds
                cpu_percent_of_machine=$percent
                visible_count=@($samples | Where-Object visible).Count
                peak_mib=($samples | ForEach-Object {$_.working_set_bytes/1MB} | Measure-Object -Maximum).Maximum
                end_mib=$last.working_set_bytes/1MB
            }
            $result | ConvertTo-Json -Compress | Write-Output
            $result.samples=$samples
            $result | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $work 'desktop-sample.json') -Encoding utf8
        }
        if ($CheckQuick -and $program -eq $Executable) {
            $book=[LumiOwnedWindow]::Find($bookClass)
            if ([LumiOwnedWindow]::IsWindowVisible($book)) {throw 'Unexpected management window at startup.'}
            if (-not [LumiOwnedWindow]::TapOurs($pet,$app.Id)) {throw 'Could not queue owned click.'}
            $quick=Wait-LumiVisibleWindow -ClassName 'LUMI.Quick.v1' -App $app
            if ([LumiOwnedWindow]::IsWindowVisible($book)) {throw 'Click opened the management panel.'}
            if (-not [LumiOwnedWindow]::SubmitOurs($quick,$app.Id)) {throw 'Could not submit a local message.'}
            $watch=[Diagnostics.Stopwatch]::StartNew()
            while ([LumiOwnedWindow]::IsWindowVisible($quick) -and $watch.Elapsed.TotalSeconds -lt 4) {
                Start-Sleep -Milliseconds 40
            }
            if ([LumiOwnedWindow]::IsWindowVisible($quick)) {throw 'Quick input did not collapse.'}
            [void](Wait-LumiVisibleWindow -ClassName 'LUMI.Speech.v1' -App $app)
            if ([LumiOwnedWindow]::IsWindowVisible($book)) {throw 'Local reply opened the panel.'}
            Write-Output 'Desktop-only launch, tap, native Edit, Return, bubble and closed input verified.'
        }
        $other=Start-LumiTestInstance -Program $program
        if (-not $other.WaitForExit(8000) -or $other.ExitCode -ne 0) {
            $second=[LumiOwnedWindow]::Find($petClass)
            [void][LumiOwnedWindow]::CloseOurs($second,$other.Id)
            throw 'Duplicate launch did not delegate to the existing pet.'
        }
        $book=Wait-LumiVisibleWindow -ClassName $bookClass -App $app
        if (-not [LumiOwnedWindow]::Owned($book,$app.Id)) {throw 'Unexpected panel owner.'}
    } finally {
        if (-not $app.HasExited) {
            $ours=[LumiOwnedWindow]::Find($petClass)
            [void][LumiOwnedWindow]::CloseOurs($ours,$app.Id)
            if (-not $app.WaitForExit(8000)) {throw "Test process $($app.Id) did not close."}
        }
    }
    if ($app.ExitCode -ne 0 -or -not (Test-Path -LiteralPath $save -PathType Leaf)) {
        throw 'The isolated app did not finish and save cleanly.'
    }
    if (Test-Path -LiteralPath (Join-Path $work 'LUMI\life.pending')) {
        throw 'Pending save was not committed.'
    }
    $digest = (Get-FileHash -LiteralPath $save).Hash
    if ($run -gt 1 -and $initial -eq $digest) {throw 'Save not refreshed.'}
    $initial = $digest
    $version = (Get-Item -LiteralPath $program).VersionInfo.ProductVersion
    Write-Output "Run $run ($version) passed. Visible pet, duplicate opened the same panel, clean exit, isolated protected save."
}

