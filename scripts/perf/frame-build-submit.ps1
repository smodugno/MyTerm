# Reports the GPUI frame durations printed to stderr when MyTerm runs with ZED_MEASUREMENTS=1.
# Each "frame duration" line is gpui_util::measure around Window::draw + advance_scene_animations + Window::present,
# so it covers the GPUI frame build (render, layout, prepaint, paint) and present (submit) call.
# Usage: .\scripts\perf\frame-build-submit.ps1 -Log frame.log [-Skip 20]
param(
    [Parameter(Mandatory = $true)][string]$Log,
    [int]$Skip = 20
)

$lines = @(Get-Content -Path $Log -Encoding UTF8 | Where-Object { $_ -match 'frame duration: ' })
if ($lines.Count -le $Skip) {
    Write-Error "not enough frame duration lines ($($lines.Count)); file lines=[$(@(Get-Content -Path $Log -ErrorAction SilentlyContinue).Count)]; check that ZED_MEASUREMENTS=1 reached MyTerm and stderr was redirected"
    exit 1
}

$micro = [string][char]0x00B5
$samples = @()
foreach ($line in $lines) {
    $line = $line.Replace($micro + 's', 'us')
    if ($line -match 'frame duration: ([0-9.]+)\s*(ns|us|ms|s)') {
        $v = [double]$matches[1]
        $ms = switch ($matches[2]) {
            'ns' { $v / 1e6 }
            'us' { $v / 1e3 }
            'ms' { $v }
            's' { $v * 1e3 }
        }
        $samples += $ms
    }
}

# The first frames after start-up are not representative.
$samples = @($samples | Select-Object -Skip $Skip)
$sorted = @($samples | Sort-Object)
$n = $sorted.Count
if ($n -eq 0) {
    Write-Error 'no samples'
    exit 1
}
$p50 = $sorted[[int][math]::Floor(($n - 1) * 0.50)]
$p99 = $sorted[[int][math]::Floor(($n - 1) * 0.99)]
$max = $sorted[$n - 1]
$over = @($sorted | Where-Object { $_ -gt 16.7 }).Count * 100.0 / $n
Write-Output ("frames={0} p50={1:F3} ms p99={2:F3} ms max={3:F3} ms over_16.7ms={4:F2}%" -f $n, $p50, $p99, $max, $over)
