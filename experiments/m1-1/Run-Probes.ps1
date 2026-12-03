param(
    [Parameter(Mandatory)]
    [ValidateSet('Minecraft', 'Direct3D', 'Inventory', 'Benchmark')]
    [string]$Mode
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$principal = [Security.Principal.WindowsPrincipal]::new($identity)
if ($principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    throw 'Use a non-elevated interactive Windows token.'
}
$artifacts = Join-Path $PSScriptRoot '..\..\artifacts\m1-1'
$artifacts = (Resolve-Path -LiteralPath $artifacts).Path
$probe = Join-Path $artifacts 'telemetry_probe.exe'
$workload = Join-Path $artifacts 'd3d_workload.exe'
$presentMon = Join-Path $artifacts 'PresentMon-2.3.1-x64.exe'

function Invoke-FrameCapture([int]$TargetId, [string]$Name, [string]$Version) {
    $csv = Join-Path $artifacts "$Name-presentmon.csv"
    $stdout = Join-Path $artifacts "$Name-presentmon.stdout.txt"
    $stderr = Join-Path $artifacts "$Name-presentmon.stderr.txt"
    $stats = Join-Path $artifacts "$Name-system.jsonl"
    if (Test-Path -LiteralPath $csv) { throw "Existing capture output would be overwritten: $csv" }
    $observer = Start-Process -FilePath $probe -ArgumentList 'sample', $TargetId, 6 -WindowStyle Hidden -PassThru `
        -RedirectStandardOutput $stats -RedirectStandardError (Join-Path $artifacts "$Name-system.stderr.txt")
    $arguments = @('--process_id', $TargetId, '--timed', '10', '--terminate_after_timed', '--no_console_stats',
        '--qpc_time', '--output_file', ('"' + $csv + '"'), '--session_name', "MissingSemester-M11-$Name")
    Write-Output ("Capture target $Name PID=$TargetId, version=$Version")
    Write-Output ('PresentMon arguments ' + ($arguments -join ' '))
    $capture = Start-Process -FilePath $presentMon -ArgumentList $arguments -WindowStyle Hidden -PassThru `
        -RedirectStandardOutput $stdout -RedirectStandardError $stderr

    if (-not $capture.WaitForExit(24000)) {
        throw "$Name PresentMon exceeded its bounded capture window. Inspect its owned trace before retrying."
    }
    $observerFinished = $observer.WaitForExit(12000)
    $rows = if (Test-Path -LiteralPath $csv) { @(Import-Csv -LiteralPath $csv).Count } else { $null }
    [pscustomobject]@{
        target = $Name
        pid = $TargetId
        version = $Version
        capture_exit = $capture.ExitCode
        frame_rows = $rows
        independent_observer_exit = if ($observerFinished) { $observer.ExitCode } else { $null }
        independent_observer_samples = @(Get-Content -LiteralPath $stats | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object kind -eq 'system').Count
    } | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $artifacts "$Name-result.json") -Encoding utf8
    Get-Content -LiteralPath (Join-Path $artifacts "$Name-result.json"), $stdout, $stderr
}

function Start-ReferenceWorkload([int]$Seconds, [string]$Name) {
    $reference = Join-Path $artifacts "$Name-reference.csv"
    Start-Process -FilePath $workload -ArgumentList $Seconds, ('"' + $reference + '"') -WindowStyle Hidden -PassThru `
        -RedirectStandardOutput (Join-Path $artifacts "$Name-workload.stdout.txt") `
        -RedirectStandardError (Join-Path $artifacts "$Name-workload.stderr.txt")
}

switch ($Mode) {
    'Minecraft' {
        $session = (Get-Process -Id $PID).SessionId
        $games = @(Get-Process -Name javaw,java -ErrorAction SilentlyContinue | Where-Object {
            $_.SessionId -eq $session -and $_.MainWindowHandle -ne 0 -and $_.MainWindowTitle -match '^Minecraft(?:\s|\*)'
        })
        if ($games.Count -ne 1) {
            throw "Expected one visible Minecraft Java game window in this session, found $($games.Count)."
        }
        $game = $games[0]
        $matchedVersion = [regex]::Match($game.MainWindowTitle, '^Minecraft\s+([0-9]+(?:\.[0-9]+)+)')
        $version = if ($matchedVersion.Success) { $matchedVersion.Groups[1].Value } else { 'unknown' }
        Invoke-FrameCapture $game.Id 'minecraft-java' $version
    }
    'Direct3D' {
        $direct3d = Start-ReferenceWorkload 16 'direct3d'
        Start-Sleep -Milliseconds 1100
        if ($direct3d.HasExited) { throw "Reference workload exited early with code $($direct3d.ExitCode)." }
        Invoke-FrameCapture $direct3d.Id 'direct3d' 'Direct3D 11'
        if (-not $direct3d.WaitForExit(20000) -or $direct3d.ExitCode -ne 0) {
            throw 'Direct3D reference workload did not shut down cleanly.'
        }
        $referenceRows = @(Import-Csv -LiteralPath (Join-Path $artifacts 'direct3d-reference.csv')).Count
        if ($referenceRows -lt 10) { throw 'Direct3D workload emitted no useful reference intervals.' }
        Write-Output "Direct3D independent reference recorded $referenceRows presents."
    }
    'Inventory' {
        & $probe inventory | Tee-Object -FilePath (Join-Path $artifacts 'inventory.jsonl')
        if ($LASTEXITCODE -ne 0) { throw "Inventory probe failed with exit $LASTEXITCODE." }
        & $probe reliability | Tee-Object -FilePath (Join-Path $artifacts 'reliability.jsonl')
        if ($LASTEXITCODE -ne 0) { throw "Reliability probe failed with exit $LASTEXITCODE." }
        & $probe sample 4294967295 1 | Set-Content -LiteralPath (Join-Path $artifacts 'invalid-process.jsonl') -Encoding utf8
        typeperf.exe -q 'GPU Engine' 2>&1 | Set-Content -LiteralPath (Join-Path $artifacts 'typeperf.txt') -Encoding utf8
        Write-Output ('typeperf exit=' + $LASTEXITCODE)
        try {
            Get-Counter -ListSet 'GPU Engine' -ErrorAction Stop | ForEach-Object CounterSetName
        } catch { Write-Output ('Get-Counter GPU Engine: ' + $_.Exception.Message) }
        try {
            Get-Counter -Counter '\Processor(_Total)\% Processor Time' -ErrorAction Stop | ForEach-Object {
                $_.CounterSamples | Select-Object -ExpandProperty CookedValue
            }
        } catch { Write-Output ('Get-Counter Processor: ' + $_.Exception.Message) }
        $nvidiaCli = Get-Command nvidia-smi.exe -ErrorAction SilentlyContinue
        if ($nvidiaCli) {
            & $nvidiaCli.Source --query-gpu=name,driver_version,driver_model.current,utilization.gpu,memory.total,memory.used,temperature.gpu,power.draw,clocks.gr --format=csv |
                Tee-Object -FilePath (Join-Path $artifacts 'nvidia-cli.csv')
            Write-Output ('nvidia-smi exit=' + $LASTEXITCODE)
        }
    }
    'Benchmark' {
        $run = 0
        foreach ($role in @('baseline', 'monitor', 'monitor', 'baseline')) {
            $run++
            $name = "benchmark-$run-$role"
            $direct3d = Start-ReferenceWorkload 19 $name
            Start-Sleep -Seconds 3
            if ($direct3d.HasExited) { throw "Reference workload failed before sample window in $name." }
            $samples = Join-Path $artifacts "$name.jsonl"
            if ($role -eq 'baseline') {
                & $probe sample $direct3d.Id 1 | Set-Content -LiteralPath $samples -Encoding utf8
                if ($LASTEXITCODE -ne 0) { throw 'Baseline first sample failed.' }
                Start-Sleep -Seconds 12
                & $probe sample $direct3d.Id 1 | Add-Content -LiteralPath $samples -Encoding utf8
            } else {
                & $probe sample $direct3d.Id 13 nvml | Set-Content -LiteralPath $samples -Encoding utf8
            }
            if ($LASTEXITCODE -ne 0 -or -not $direct3d.WaitForExit(12000) -or $direct3d.ExitCode -ne 0) {
                throw "The benchmark or its workload failed in $name."
            }
            Write-Output "Completed $name with a 12-second measurement window."
        }
    }
}
