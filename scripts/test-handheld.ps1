# Regression checks for the portable profiles and timing analysis. Needs no game or network.
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'handheld.ps1')
$route = Join-Path $PSScriptRoot 'test-route.ps1'
if (-not (Test-Path -LiteralPath $route -PathType Leaf)) {
    $route = Join-Path (Split-Path -Parent $PSScriptRoot) 'test-route.ps1'
}
foreach ($cap in '45', '50', '60') {
    $portable = Get-PortableLaunch $cap '' @{}
    if ($portable.Console -ne 'series-x') { throw 'Boreal must default to Series X.' }
}
if ((Get-PortableLaunch '45' '' @{ FrameRate = 55 }).Options.LARP_BOREAL_TARGET_FPS -ne '0') { throw 'Unexpected adaptive cap.' }
$middle = Get-HandheldOptions 50
if ($middle.LARP_BOREAL_TARGET_FPS -ne '50' -or $middle.LARP_DRAW_SCALE -ne '40%' -or $middle.LARP_TRAFFIC_DENSITY -ne '25%') { throw '50 FPS workload mismatch.' }
$slow = Get-HandheldOptions 45
$fast = Get-HandheldOptions 60
foreach ($preset in $slow, $fast) {
    if ($preset.LARP_LAZY_PIPELINES -ne '1') { throw 'Eager pipeline compilation enabled.' }
    if ($preset.LARP_FRAME_GENERATION -ne 'off' -or $preset.LARP_XESS_FG -ne '0') { throw 'Frame generation was enabled.' }
    if ($preset.LARP_SUBRENDER_WORKERS -ne '5' -or $preset.LARP_UPSCALER -ne 'fsr' -or $preset.LARP_FSR_VERSION -ne '3.1') { throw 'Unexpected renderer.' }
}
if ($slow.LARP_UPSCALER_SCALE -ne '0.58' -or $fast.LARP_UPSCALER_SCALE -ne '0.5') { throw 'Unexpected render scale.' }
if ($slow.LARP_DRAW_SCALE -ne '50%' -or $fast.LARP_DRAW_SCALE -ne '40%') { throw 'Unexpected draw distance.' }
if ($slow.LARP_BOREAL_TARGET_FPS -ne '45' -or $fast.LARP_BOREAL_TARGET_FPS -ne '60') { throw 'Population target mismatch.' }
if ($slow.LARP_TRAFFIC_DENSITY -ne '40%' -or $fast.LARP_CROWD_DENSITY -ne '25%') { throw 'Unexpected density.' }
foreach ($h in '1080p', '1200p', '1440p', '1600p', '2160p', '2400p') {
    $w = if ($h -in '1080p','1200p') { '1920' } elseif ($h -in '1440p','1600p') { '2560' } else { '3840' }
    foreach ($rate in 45, 50, 60) {
        $profile = Get-PortableLaunch '' $h @{ FrameRate = $rate }
        if ($profile.Console -ne 'series-x' -or $profile.Resolution -ne ($w + 'x' + $h.TrimEnd('p')) -or $profile.Rate -ne $rate) { throw 'Wrong output or cap.' }
        $opt = $profile.Options
        if ($opt.LARP_BOREAL_TARGET_FPS -ne [string]$rate) { throw 'Wrong native population target.' }
        if ($opt.LARP_LAZY_PIPELINES -ne '1') { throw 'Native profile compiles all pipelines.' }
        if ($opt.LARP_UPSCALER -ne 'off' -or $opt.Contains('LARP_UPSCALER_SCALE') -or $opt.LARP_FRAME_GENERATION -ne 'off' -or $opt.LARP_XESS_FG -ne '0') { throw 'Native enabled a scaling or FG path.' }
    }
}
if ((Get-PortableLaunch '' '1080p' @{}).Rate -ne 45) { throw 'Unsafe initial cap.' }
foreach ($conflict in @(@{ FrameRate = 55 }, @{ Console = 'series-s' }, @{ Resolution = '1280x720' })) {
    $rejected = $false
    try { Get-PortableLaunch '' '1200p' $conflict } catch { $rejected = $_.Exception.Message -like 'Native requires*' }
    if (-not $rejected) { throw 'Inconsistent native parameters accepted.' }
}
$dir = [IO.Path]::Combine([IO.Path]::GetTempPath(), [IO.Path]::GetRandomFileName())
try {
    Set-NativeTitleSettings $dir
    $ini = [IO.Path]::Combine($dir, '7952987A', 'settings.ini')
    if ([IO.File]::ReadAllText($ini) -notmatch '\[picture\]\s+scaling_mode = 1/1\s+taa = 1') { throw 'Missing native defaults.' }
    $encoding = [Text.UTF8Encoding]::new($false, $true)
    $original = "$([char]0xFEFF)[picture]`r`nscaling_mode = 1/2 ; old`r`nfirst_person = on`r`nscaling_mode=2/3`r`ntaa=0#keep"
    $expected = $original.Replace('1/2', '1/1').Replace('2/3', '1/1').Replace('taa=0', 'taa=1')
    [IO.File]::WriteAllText($ini, $original, $encoding)
    Set-NativeTitleSettings $dir
    Set-NativeTitleSettings $dir
    if ($encoding.GetString([IO.File]::ReadAllBytes($ini)) -cne $expected) { throw 'INI rewrite lost unrelated settings, comments or formatting.' }
    [IO.File]::WriteAllText($ini, "[picture]`nfirst_person = off`n", $encoding)
    Set-NativeTitleSettings $dir
    if ([IO.File]::ReadAllText($ini) -cne "[picture]`nscaling_mode = 1/1`ntaa = 1`nfirst_person = off`n") { throw 'Bad INI insertion.' }
    if ($encoding.GetString([IO.File]::ReadAllBytes("$ini.before-native")) -cne $original) { throw 'Lost first backup.' }
    [IO.File]::WriteAllBytes($ini, [byte[]]@(255, 254, 0))
    $rejected = $false
    try { Set-NativeTitleSettings $dir } catch { $rejected = $true }
    if (-not $rejected -or [IO.File]::ReadAllBytes($ini).Length -ne 3) { throw 'Corrupt settings were overwritten.' }
} finally {
    if ([IO.Directory]::Exists($dir)) { [IO.Directory]::Delete($dir, $true) }
}
$path = [IO.Path]::GetTempFileName()
try {
    $samples = @('1000000', '# city', 'NaN', 'Infinity', '-1', '0', 'invalid') + @('16667') * 98 + @('22222','51000')
    [IO.File]::WriteAllLines($path, [string[]]$samples)
    $segments = @(& $route -Analyze $path)
    if ($segments.Count -ne 2 -or $segments[0].Frames -ne 1 -or $segments[1].Segment -ne 'city') { throw 'Lost segment boundary.' }
    $city = $segments[1]
    if ($city.Frames -ne 100 -or $city.P99Ms -ne 22.222 -or $city.Low1Fps -ne 45 -or $city.Low01Fps -ne 19.6) { throw 'Incorrect percentile rank or unit.' }
    if ($city.Over45Pct -ne 1 -or $city.Over60Pct -ne 2 -or $city.Over50ms -ne 1) { throw 'Incorrect budget counters.' }
    if ($city.LatePct -ne 2 -or $city.HitchesPerMin -ne [math]::Round(6e7 / (16667 * 98 + 22222 + 51000), 2)) { throw 'Incorrect hitch or lateness measurement.' }
    $at45 = @(& $route -Analyze $path -FrameRate 45)
    if ($at45[1].LatePct -ne 1) { throw 'Late frames did not use the requested cap.' }
    [IO.File]::WriteAllLines($path, [string[]]@('16667','20000','20001','22222','22223'))
    $at50 = @(& $route -Analyze $path -FrameRate 50)
    if ($at50[0].Over50Pct -ne 60 -or $at50[0].Over50ms -ne 0 -or $at50[0].Over45Pct -ne 20) { throw 'Incorrect 50 FPS threshold.' }
    [IO.File]::WriteAllText($path, "0")
    $failed = $false
    try { & $route -Analyze $path } catch { $failed = $_.Exception.Message -like '*No positive*' }
    if (-not $failed) { throw 'An empty capture must not produce a measurement.' }
} finally {
    [IO.File]::Delete($path)
}
Write-Output 'Portable profiles and timing checks passed.'

foreach ($version in '3.1','4') {
    foreach ($rate in '45','50','60') {
        $fsr = Get-FsrBenchmark $version 'UltraQuality' $rate '1'
        if ($fsr.LARP_FSR_VERSION -ne $version -or $fsr.LARP_UPSCALER_SCALE -ne '0.77' -or
            $fsr.LARP_TEXTURE_DETAIL -ne '1' -or $fsr.LARP_FRAME_GENERATION -ne 'off' -or
            $fsr.LARP_XESS_FG -ne '0' -or $fsr.LARP_BOREAL_TARGET_FPS -ne $rate) { throw 'Incorrect FSR workload.' }
    }
}
foreach ($mode in 'Keep50','Keep75','Fixed','Adaptive') {
    foreach ($rate in '45','50','60') {
        foreach ($o in (Get-HandheldOptions $rate -Native), (Get-FsrBenchmark '3.1' 'Quality' $rate '0')) {
            $density = switch ($mode) { 'Keep50' { '50%' } 'Keep75' { '75%' } default { $o.LARP_CROWD_DENSITY } }
            $target = if ($mode -eq 'Fixed') { '0' } else { $rate }
            $keep = if ($mode -like 'Keep*') { '1' } else { '0' }
            $image = $o.LARP_UPSCALER, $o.LARP_TEXTURE_DETAIL, $o.LARP_DRAW_SCALE
            Set-RoutePopulation $o $mode
            if ($o.LARP_CROWD_DENSITY -ne $density -or $o.LARP_TRAFFIC_DENSITY -ne $density -or
                $o.LARP_IN_WORLD_PIPELINE_WORKERS -ne '2' -or $o.LARP_BOREAL_KEEP_POPULATION -ne $keep -or
                $o.LARP_BOREAL_TARGET_FPS -ne $target -or $o.LARP_FRAME_GENERATION -ne 'off' -or
                ($image -join '/') -ne (($o.LARP_UPSCALER, $o.LARP_TEXTURE_DETAIL, $o.LARP_DRAW_SCALE) -join '/')) {
                throw "Wrong population workload for $mode at $rate FPS."
            }
        }
    }
}
Write-Host 'Native and FSR route population checks passed.'
if (Get-FsrProvider "FSR: upscaler version picked version=4.1.2") { throw 'A request is not a running provider.' }
$esc = [char]27
$context = "FSR: the title's upscaler context made flags=0x1 ${esc}[3mruns${esc}[0m=`"3.1.10`""
if ((Get-FsrProvider $context) -ne '3.1.10') { throw 'Provider not recognized.' }
if (Get-FsrProvider "FSR: the title's upscaler context made runs=?") { throw 'Unknown version accepted.' }
Write-Host 'FSR benchmark profiles and provider checks passed.'

$sample = [IO.Path]::GetTempFileName()
try {
    $empty = & $route -AnalyzeLog $sample
    if ($empty.LoggedHitches -ne 0 -or $null -ne $empty.LongestLoggedMs -or
        $null -ne $empty.LowestLoggedPercent) { throw 'No log data must not imply a measured zero.' }
    $esc = [char]27
    [IO.File]::WriteAllLines($sample, [string[]]@(
        "WARN hitch: frame interval exceeded threshold ${esc}[2mdt_ms${esc}[0m=72.6 pso_wait_ms=2.0 tex_make_ms=4.5 gpu_wait_ms=9.0"
        'WARN hitch: frame interval exceeded threshold dt_ms=90.2 pso_wait_ms=1.9 tex_make_ms=3.9 gpu_wait_ms=3.9'
        'WARN hitch: frame interval exceeded threshold dt_ms=unknown'
        'INFO Boreal: ambient population relative to preset fps=60 percent=65'
        'INFO Boreal: ambient population relative to preset fps=60 percent=80'
        'WARN hook: none for this build (population): crowd/traffic sliders do nothing'
        'WARN hook: traffic population hooks incomplete (1 of 2 placed)'
        'unrelated message dt_ms=300.0 percent=50'
    ))
    $summary = & $route -AnalyzeLog $sample
    if ($summary.LoggedHitches -ne 2 -or $summary.LongestLoggedMs -ne 90.2 -or
        $summary.WithPipelineWait -ne 1 -or $summary.WithTextureCreation -ne 1 -or
        $summary.WithGpuWait -ne 1 -or $summary.PopulationChanges -ne 2 -or
        $summary.CrowdHookWarnings -ne 1 -or $summary.TrafficHookWarnings -ne 2 -or
        $summary.LowestLoggedPercent -ne 65) { throw 'Log wait signals or population changes are wrong.' }
} finally { [IO.File]::Delete($sample) }
Write-Host 'Hitch log and population checks passed.'

foreach ($extra in @(@{}, @{ Native = '1080p'; StaticProfile = $true }, @{ Fsr = '4'; Record = $true }, @{ Native = '1200p'; Freeze = $true })) {
    $rejected = $false
    try { & $route -Pack 'unused' -Population Fixed @extra } catch { $rejected = $_.Exception.Message -like 'Population comparison requires*' }
    if (-not $rejected) { throw 'Inconsistent population comparison options accepted.' }
}
'Population comparison option checks passed.'
