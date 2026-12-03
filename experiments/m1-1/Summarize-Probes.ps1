$ErrorActionPreference = 'Stop'
$artifactRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..\..\artifacts\m1-1')).Path

function Read-JsonLines([string]$Path) {
    Get-Content -LiteralPath $Path | ForEach-Object { $_ | ConvertFrom-Json }
}

function Get-Percentile([double[]]$Values, [double]$Fraction) {
    if ($Values.Count -eq 0) { return $null }
    $sorted = @($Values | Sort-Object)
    $sorted[[math]::Ceiling($Fraction * $sorted.Count) - 1]
}

$reference = @(Import-Csv -LiteralPath (Join-Path $artifactRoot 'direct3d-reference.csv'))
$firstReference = $reference[0]
$intervalsByPhase = @{ '16.667' = [Collections.Generic.List[double]]::new(); '33.333' = [Collections.Generic.List[double]]::new() }
$nonMonotonic = 0
$maxClockOffset = 0.0
for ($index = 1; $index -lt $reference.Count; $index++) {
    $row = $reference[$index]
    $previous = $reference[$index - 1]
    $toPrevious = 1000 * ([long]$row.qpc_before - [long]$previous.qpc_before) / [double]$row.qpc_hz
    if ($toPrevious -le 0) { $nonMonotonic++ }
    $qpcElapsed = 1000 * ([long]$row.qpc_before - [long]$firstReference.qpc_before) / [double]$row.qpc_hz
    $utcElapsed = [long]$row.ts_ms - [long]$firstReference.ts_ms
    $maxClockOffset = [math]::Max($maxClockOffset, [math]::Abs($qpcElapsed - $utcElapsed))
    if ($row.phase_ms -eq $previous.phase_ms -and $row.present_hresult -eq '0' -and $previous.present_hresult -eq '0') {
        $intervalsByPhase[$row.phase_ms].Add($toPrevious)
    }
}
$referenceSummary = [ordered]@{
    total_presents = $reference.Count
    pid = [int]$firstReference.pid
    qpc_hz = [long]$firstReference.qpc_hz
    non_monotonic_intervals = $nonMonotonic
    non_ok_presents = @($reference | Where-Object present_hresult -ne '0').Count
    max_qpc_vs_utc_elapsed_ms = [math]::Round($maxClockOffset, 3)
    phases = @(foreach ($phase in '16.667', '33.333') {
        $intervals = $intervalsByPhase[$phase].ToArray()
        [ordered]@{
            target_ms = [double]$phase
            intervals = $intervals.Length
            median_ms = [math]::Round((Get-Percentile $intervals .5), 3)
            p95_ms = [math]::Round((Get-Percentile $intervals .95), 3)
        }
    })
}

$runs = @(foreach ($file in Get-ChildItem -LiteralPath $artifactRoot -Filter 'benchmark-*-*.jsonl' | Sort-Object Name) {
    $records = @(Read-JsonLines $file.FullName)
    $samples = @($records | Where-Object kind -eq 'system')
    $observers = @($records | Where-Object kind -eq 'observer')
    $nvml = @($records | Where-Object kind -eq 'nvml_device')
    $firstSample = $samples[0]
    $lastSample = $samples[-1]
    if ($samples.Count -lt 2 -or $null -eq $firstSample.idle_100ns -or $null -eq $lastSample.idle_100ns -or
        $null -eq $firstSample.process -or $null -eq $lastSample.process -or
        $firstSample.process.creation_ts_ms -ne $lastSample.process.creation_ts_ms) {
        throw "Missing or inconsistent paired CPU observations in $($file.Name)."
    }
    $wall = $lastSample.ts_ms - $firstSample.ts_ms
    $total = ($lastSample.kernel_100ns - $firstSample.kernel_100ns) + ($lastSample.user_100ns - $firstSample.user_100ns)
    $idle = $lastSample.idle_100ns - $firstSample.idle_100ns
    if ($wall -le 0 -or $total -le 0) { throw "Invalid CPU interval in $($file.Name)." }
    if (@($observers | Where-Object { $null -eq $_.cpu_100ns -or $null -eq $_.peak_working_set_bytes }).Count) {
        throw "Missing observer metrics in $($file.Name)."
    }
    $logical = $observers[0].logical_processors
    $cpuCapacity = $wall * 10000 * $logical
    $hostRam = $samples | ForEach-Object {
        if ($null -eq $_.physical_available_bytes -or $null -eq $_.physical_total_bytes) { throw 'Missing host RAM metric.' }
        $_.physical_total_bytes - $_.physical_available_bytes
    }
    [ordered]@{
        run = $file.BaseName
        elapsed_ms = $wall
        system_samples = $samples.Count
        host_cpu_pct = [math]::Round(100 * ($total - $idle) / $total, 3)
        workload_cpu_pct = [math]::Round(100 * ($lastSample.process.cpu_100ns - $firstSample.process.cpu_100ns) / $cpuCapacity, 3)
        observer_cpu_pct = [math]::Round(100 * ($observers | Measure-Object -Property cpu_100ns -Sum).Sum / $cpuCapacity, 3)
        observer_peak_working_set_mib = [math]::Round(($observers | Measure-Object -Property peak_working_set_bytes -Maximum).Maximum / 1MB, 2)
        host_ram_used_mib = [math]::Round(($hostRam | Measure-Object -Average).Average / 1MB, 1)
        nvml_device_samples = $nvml.Count
        nvml_power_mw = @($nvml | ForEach-Object power_mw)
    }
})

[ordered]@{ direct3d_reference = $referenceSummary; benchmarks = $runs } |
    ConvertTo-Json -Depth 6 | Tee-Object -FilePath (Join-Path $artifactRoot 'summary.json')
