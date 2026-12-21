# Regression checks for the portable profiles and timing analysis. Needs no game or network.
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'handheld.ps1')
$route = Join-Path $PSScriptRoot 'test-route.ps1'
if (-not (Test-Path -LiteralPath $route -PathType Leaf)) {
    $route = Join-Path (Split-Path -Parent $PSScriptRoot) 'test-route.ps1'
}
$slow = Get-HandheldOptions 45
$fast = Get-HandheldOptions 60
foreach ($preset in $slow, $fast) {
    if ($preset.LARP_FRAME_GENERATION -ne 'off' -or $preset.LARP_XESS_FG -ne '0') { throw 'Frame generation was enabled.' }
    if ($preset.LARP_SUBRENDER_WORKERS -ne '5' -or $preset.LARP_UPSCALER -ne 'fsr' -or $preset.LARP_FSR_VERSION -ne '3.1') { throw 'Unexpected renderer.' }
}
if ($slow.LARP_UPSCALER_SCALE -ne '0.58' -or $fast.LARP_UPSCALER_SCALE -ne '0.5') { throw 'Unexpected render scale.' }
if ($slow.LARP_TRAFFIC_DENSITY -ne '50%' -or $fast.LARP_CROWD_DENSITY -ne '40%') { throw 'Unexpected density.' }
$path = [IO.Path]::GetTempFileName()
try {
    $samples = @('1000000', '# city', 'NaN', 'Infinity', '-1', '0', 'invalid') + @('16667') * 98 + @('22222','51000')
    [IO.File]::WriteAllLines($path, [string[]]$samples)
    $segments = @(& $route -Analyze $path)
    if ($segments.Count -ne 2 -or $segments[0].Frames -ne 1 -or $segments[1].Segment -ne 'city') { throw 'Lost segment boundary.' }
    $city = $segments[1]
    if ($city.Frames -ne 100 -or $city.P99Ms -ne 22.222 -or $city.Low1Fps -ne 45 -or $city.Low01Fps -ne 19.6) { throw 'Incorrect percentile rank or unit.' }
    if ($city.Over45Pct -ne 1 -or $city.Over60Pct -ne 2 -or $city.Over50ms -ne 1) { throw 'Incorrect budget counters.' }
    [IO.File]::WriteAllText($path, "0")
    $failed = $false
    try { & $route -Analyze $path } catch { $failed = $_.Exception.Message -like '*No positive*' }
    if (-not $failed) { throw 'An empty capture must not produce a measurement.' }
} finally {
    [IO.File]::Delete($path)
}
Write-Output 'Portable profiles and timing checks passed.'
