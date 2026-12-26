<#
.SYNOPSIS
Runs test scenes the same way every time: same save, same route, same screenshots, frame times
per segment.
.DESCRIPTION
A scene is a folder in the pack:

  <Pack>\<scene>\data\       a frozen copy of the data folder, saved at the start spot (-Freeze)
  <Pack>\<scene>\route.txt   the input script: recorded (-Record) or written by hand
  <Pack>\<scene>\scene.ini   optional: NAME=value lines, environment for this scene only

Each run copies data\ to a fresh folder (so autosaves never move the start), uses the selected portable
densities (zero crowds and traffic without a portable profile), starts vodka.exe with the route as LARP_INPUT_SCRIPT, waits for the route's `done`
step (or the time limit), closes the game and keeps the results in
<Pack>\results\<time>\<scene>-<run>\: frametimes.txt, the route's shots, log.txt, crashes.log
when there is one, and summary.txt. <Pack>\results\<time>\summary.csv has every run's segments
(the route's `mark` steps) and compare.txt this batch beside the one before.

Run play.ps1 (or the launcher) once first: this script uses the game it remembers, the
runtimes it downloaded and the same caches.
.PARAMETER Analyze
Read a frametimes.txt file without launching the game. Report each marked segment separately.
.PARAMETER Pack
The folder of scenes. Results go in its results\ folder.
.PARAMETER Scene
Scene names, or all (default): every folder in the pack with a data\ folder.
.PARAMETER Runs
Runs of each scene. Default 1.
.PARAMETER Record
Plays the scene's save once with the start screen passed for you, and records your controller
into the scene's route.txt (the old one is kept as route.txt.bak). Play the route, then quit the
game. Keyboard and mouse are not recorded: use a controller.
.PARAMETER Freeze
Copies your current data folder (the launcher's) into the scene's data\. Save in the game at the
start spot first, then close the game.
.PARAMETER TimeLimit
Seconds a run may take, start included, before it is closed. Default 1800 (the first start
compiles for a long time).
.PARAMETER Analyze
Read a saved frametimes.txt and return one timing report per marked segment. No launch or game files needed.
.PARAMETER AnalyzeLog
Read an exported text log without running the game. Count overlapping wait signals
and population changes across the whole file, including loading and menus.
.PARAMETER Population
Fixed, Adaptive (Auto), Keep50 (40-50%) or Keep75 (60-75%). Keep two background
pipeline workers on both runs. Requires -Native or -Fsr, without -StaticProfile.
.PARAMETER StaticProfile
Disable adaptive population and the handheld background compilation cap for A/B runs.
.PARAMETER Fsr
Benchmark FSR 3.1 or 4 without generated frames. Use -FsrMode NativeAA,
UltraQuality (default), Quality, Balanced or Performance, -Resolution from 1920x1080
to 3840x2400 and -FrameRate 45, 50 or 60. -TextureDrop is 0 for full, 1 for half
and 2 for quarter size. Unconfirmed or different providers are excluded from means.
.PARAMETER Native
1080p, 1200p, 1440p, 1600p, 2160p or 2400p. Series X, the title's 1/1 scale with TAA and no frame generation.
Use -FrameRate 45 (default), 50 or 60. This writes scaling_mode and taa to the data folder.
.PARAMETER Handheld
45, 50 or 60. Series X at 1280x720 with FSR 3.1 and frame generation off.
Explicit Console, Resolution and FrameRate arguments override these defaults.
.PARAMETER Game
The game's folder or executable. Default: the one play.ps1 remembers (play.txt).
.EXAMPLE
.\test-route.ps1 -Pack D:\vr-tests -Scene day-street -Freeze
.EXAMPLE
.\test-route.ps1 -Pack D:\vr-tests -Scene day-street -Record
.EXAMPLE
.\test-route.ps1 -Pack D:\vr-tests -Runs 3
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory, ParameterSetName = 'Run')] [string]$Pack,
    [Parameter(Mandatory, ParameterSetName = 'Analyze')] [string]$Analyze,
    [Parameter(Mandatory, ParameterSetName = 'Log')] [string]$AnalyzeLog,
    [string[]]$Scene = @('all'),
    [ValidateRange(1, 100)] [int]$Runs = 1,
    [switch]$Record,
    [switch]$Freeze,
    [switch]$StaticProfile,
    [Parameter(ParameterSetName = 'Run')] [ValidateSet('Fixed','Adaptive','Keep50','Keep75')] [string]$Population,
    [ValidateRange(60, 86400)] [int]$TimeLimit = 1800,
    [string]$Game,
    [ValidateSet('45', '50', '60')] [string]$Handheld,
    [ValidateSet('1080p', '1200p', '1440p', '1600p', '2160p', '2400p')] [string]$Native,
    [Parameter(ParameterSetName = 'Run')] [ValidateSet('3.1','4')] [string]$Fsr,
    [Parameter(ParameterSetName = 'Run')] [ValidateSet('NativeAA','UltraQuality','Quality','Balanced','Performance')] [string]$FsrMode = 'UltraQuality',
    [Parameter(ParameterSetName = 'Run')] [ValidateSet('0','1','2')] [string]$TextureDrop = '2',
    [ValidateSet('series-x', 'series-s')] [string]$Console = 'series-x',
    [string]$Resolution,
    [ValidateRange(20, 240)] [int]$FrameRate = 60
)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$exe = Join-Path $here 'vodka.exe'
$portable = @{}
if (-not $Fsr -and ($PSBoundParameters.ContainsKey('FsrMode') -or $PSBoundParameters.ContainsKey('TextureDrop'))) {
    throw 'Specify -Fsr 3.1 or -Fsr 4 for this benchmark.'
}
if ($Population -and ($StaticProfile -or $Freeze -or $Record -or (-not $Native -and -not $Fsr))) {
    throw 'Population comparison requires a replay with -Native or -Fsr. Omit -StaticProfile, -Freeze and -Record.'
}
if ($Handheld -or $Native -or $Fsr) {
    $helper = Join-Path $here 'scripts\handheld.ps1'
    if (-not (Test-Path -LiteralPath $helper -PathType Leaf)) { $helper = Join-Path $here 'handheld.ps1' }
    . $helper
    if ($Fsr) {
        if (-not $Resolution) { $Resolution = '1920x1080' }
        if (-not $PSBoundParameters.ContainsKey('FrameRate')) { $FrameRate = 45 }
        if ($Native -or $Handheld -or $Console -ne 'series-x' -or $Resolution -notin $BorealOutputs.Values -or $FrameRate -notin 45,50,60) {
            throw 'FSR requires Series X, a supported 16:9 or 16:10 output and 45, 50 or 60 FPS. Omit -Handheld and -Native.'
        }
        $portable = Get-FsrBenchmark $Fsr $FsrMode $FrameRate $TextureDrop
    } else {
        $profileOptions = Get-PortableLaunch $Handheld $Native $PSBoundParameters
        $portable = $profileOptions.Options
        $Resolution = $profileOptions.Resolution
        $Console = $profileOptions.Console
        $FrameRate = $profileOptions.Rate
    }
    if ($Population) { Set-RoutePopulation $portable $Population }
    if ($StaticProfile) { $portable.LARP_BOREAL_TARGET_FPS = '0' }
}

# --- Paths shared with play.ps1 -------------------------------------------------------------

function Resolve-Game([string]$given) {
    $note = Join-Path $here 'play.txt'
    if (-not $given -and (Test-Path -LiteralPath $note)) { $given = (Get-Content -LiteralPath $note -TotalCount 1).Trim() }
    if (-not $given) { throw 'No game: give -Game, or run play.ps1 once (it remembers the game in play.txt).' }
    if (Test-Path -LiteralPath $given -PathType Container) {
        $manifest = Join-Path $given 'MicrosoftGame.config'
        if (-not (Test-Path -LiteralPath $manifest -PathType Leaf)) { throw "No MicrosoftGame.config in '$given'." }
        $named = [regex]::Match((Get-Content -LiteralPath $manifest -Raw), '<Executable\s[^>]*?Name\s*=\s*["'']([^"''/\\:]+\.exe)["'']', 'IgnoreCase')
        if (-not $named.Success) { throw "MicrosoftGame.config in '$given' names no executable." }
        $given = Join-Path $given $named.Groups[1].Value
    }
    if (-not (Test-Path -LiteralPath $given -PathType Leaf)) { throw "No game at '$given'." }
    (Get-Item -LiteralPath $given).FullName
}

# The launcher's data and cache folders, as play.ps1 finds them.
function Get-LauncherFolders([string]$gameExe) {
    $base = if (Test-Path -LiteralPath 'F:\UserData' -PathType Container) { 'F:\UserData\vodka-rdna-launcher' } else { Join-Path $env:APPDATA 'app.vglalala.vodka-rdna' }
    $paths = $null
    foreach ($cfg in @((Join-Path $here 'launcher-config.json'), (Join-Path $base 'launcher-config.json'))) {
        if (Test-Path -LiteralPath $cfg -PathType Leaf) {
            $base = Split-Path -LiteralPath $cfg
            try { $paths = (Get-Content -LiteralPath $cfg -Raw -Encoding UTF8 | ConvertFrom-Json).paths } catch { }
            break
        }
    }
    $gameData = Join-Path (Split-Path -LiteralPath $gameExe) 'data'
    $data = if ($paths -and $paths.dataDir) { $paths.dataDir } elseif (Test-Path -LiteralPath $gameData -PathType Container) { $gameData } else { Join-Path $base 'data' }
    $cache = if ($paths -and $paths.cacheDir) { $paths.cacheDir } else { Join-Path $base 'cache' }
    if ($env:LARP_DATA_DIR) { $data = $env:LARP_DATA_DIR }
    if ($env:LARP_CACHE_DIR) { $cache = $env:LARP_CACHE_DIR }
    [pscustomobject]@{ Data = $data; Cache = $cache }
}

# A copy of a data folder without what is not save or setting: the pass recorder's recordings
# (record-toggle-*, up to a GiB each) and old crash logs.
function Copy-DataFolder([string]$from, [string]$to) {
    $sep = [IO.Path]::DirectorySeparatorChar
    $srcPath = [IO.Path]::GetFullPath($from).TrimEnd($sep) + $sep
    $dstPath = [IO.Path]::GetFullPath($to).TrimEnd($sep) + $sep
    if ($srcPath.StartsWith($dstPath, [StringComparison]::OrdinalIgnoreCase) -or
        $dstPath.StartsWith($srcPath, [StringComparison]::OrdinalIgnoreCase)) {
        throw 'Keep the route pack and the live data folder separate.'
    }
    if (Test-Path -LiteralPath $to) { Remove-Item -LiteralPath $to -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $to | Out-Null
    foreach ($item in Get-ChildItem -LiteralPath $from -Force) {
        if ($item.Name -like 'record-toggle-*' -or $item.Name -eq 'crashes.log') { continue }
        if ($item.PSIsContainer) {
            Copy-DataFolder $item.FullName (Join-Path $to $item.Name)
        } else {
            Copy-Item -LiteralPath $item.FullName -Destination (Join-Path $to $item.Name) -Force
        }
    }
}

# --- Frame times ----------------------------------------------------------------------------

# Segments of a LARP_FRAMETIMES file: the times after each `# <label>` line; the ones before
# the first label are `start` (compiling, loading).
function Read-Segments([string]$path) {
    $segments = [System.Collections.Generic.List[object]]::new()
    $current = [pscustomobject]@{ Label = 'start'; Times = [System.Collections.Generic.List[double]]::new() }
    if (Test-Path -LiteralPath $path -PathType Leaf) {
        foreach ($line in [System.IO.File]::ReadLines($path)) {
            if ($line.StartsWith('#')) {
                if ($current.Times.Count -gt 0) { $segments.Add($current) }
                $current = [pscustomobject]@{ Label = $line.Substring(1).Trim(); Times = [System.Collections.Generic.List[double]]::new() }
            } elseif ($line.Trim()) {
                $us = 0.0
                if ([double]::TryParse($line.Trim(), [System.Globalization.NumberStyles]::Float, [cultureinfo]::InvariantCulture, [ref]$us) -and $us -gt 0 -and -not [double]::IsInfinity($us)) {
                    $current.Times.Add($us)
                }
            }
        }
    }
    if ($current.Times.Count -gt 0) { $segments.Add($current) }
    $segments
}

# Average fps, 1% and 0.1% low (the fps of the 99th and 99.9th percentile frame time) and the
# longest frame of a segment.
function Measure-Segment($segment, [double]$Cap = $FrameRate) {
    $sorted = $segment.Times.ToArray()
    [array]::Sort($sorted)
    $n = $sorted.Length
    $mean = ($sorted | Measure-Object -Average).Average
    # Nearest rank. Count against the same rounded microsecond budget as frame.rs.
    $at = { param($q) $sorted[[int][math]::Ceiling($q * $n) - 1] }
    $slow45 = 0
    $slow50 = 0
    $slow60 = 0
    $hitches = 0
    $late = 0
    foreach ($us in $sorted) {
        if ($us -gt 22222) { $slow45++ }
        if ($us -gt 20000) { $slow50++ }
        if ($us -gt 16667) { $slow60++ }
        if ($us * $Cap -gt 1100000) { $late++ }
        if ($us -gt 50000) { $hitches++ }
    }
    $f = { param($us) if ($us -gt 0) { [math]::Round(1e6 / $us, 1) } else { 0 } }
    [pscustomobject]@{
        Segment   = $segment.Label
        Frames    = $n
        AvgFps    = & $f $mean
        Low1Fps   = & $f (& $at 0.99)
        Low01Fps  = & $f (& $at 0.999)
        P99Ms     = [math]::Round((& $at 0.99) / 1000, 3)
        Over45Pct = [math]::Round(100.0 * $slow45 / $n, 2)
        Over50Pct = [math]::Round(100.0 * $slow50 / $n, 2)
        Over60Pct = [math]::Round(100.0 * $slow60 / $n, 2)
        Over50ms  = $hitches
        LatePct   = [math]::Round(100.0 * $late / $n, 2)
        HitchesPerMin = [math]::Round(6e7 * $hitches / ($mean * $n), 2)
        LongestMs = [math]::Round($sorted[$n - 1] / 1000, 1)
    }
}

# --- Scenes ---------------------------------------------------------------------------------

function Get-Scenes {
    if (-not (Test-Path -LiteralPath $Pack -PathType Container)) { throw "No pack folder '$Pack'." }
    if ($Scene.Count -eq 1 -and $Scene[0] -eq 'all') {
        $found = Get-ChildItem -LiteralPath $Pack -Directory | Where-Object { $_.Name -ne 'results' -and (Test-Path -LiteralPath (Join-Path $_.FullName 'data') -PathType Container) }
        if (-not $found) { throw "No scenes in '$Pack' (folders with a data\ folder). Make one with -Scene <name> -Freeze." }
        return $found | ForEach-Object { $_.Name }
    }
    $Scene
}

# NAME=value lines of a scene's scene.ini (# starts a comment).
function Read-SceneEnv([string]$dir) {
    $vars = [ordered]@{}
    $ini = Join-Path $dir 'scene.ini'
    if (Test-Path -LiteralPath $ini -PathType Leaf) {
        foreach ($line in Get-Content -LiteralPath $ini) {
            $line = ($line -split '#', 2)[0].Trim()
            if (-not $line) { continue }
            $kv = $line -split '=', 2
            if ($kv.Count -ne 2 -or -not $kv[0].Trim()) { throw "scene.ini in '$dir': '$line' is not NAME=value." }
            $vars[$kv[0].Trim()] = $kv[1].Trim()
        }
    }
    $vars
}

# The base variables, then the scene's, then the run's own.
function Join-Vars($base, $scene, $run) {
    $all = [ordered]@{}
    foreach ($table in @($base, $scene, $run)) { foreach ($e in $table.GetEnumerator()) { $all[$e.Key] = $e.Value } }
    if ($Native -or $Fsr) {
        # A stale scene.ini must not silently change the tested resolution or cap.
        foreach ($k in $base.Keys) {
            if ($scene.Contains($k) -and $scene[$k] -ne $base[$k]) {
                throw "scene.ini setting $k conflicts with the selected benchmark."
            }
        }
        if ($Native) { Set-NativeTitleSettings $run.LARP_DATA_DIR }
    }
    $all
}

# Sets the environment for one run; returns what was there, for Restore-Env.
function Set-Env($vars) {
    $saved = @{}
    foreach ($k in $vars.Keys) {
        $saved[$k] = [Environment]::GetEnvironmentVariable($k, 'Process')
        [Environment]::SetEnvironmentVariable($k, [string]$vars[$k], 'Process')
    }
    $saved
}

function Restore-Env($saved) {
    foreach ($k in $saved.Keys) { [Environment]::SetEnvironmentVariable($k, $saved[$k], 'Process') }
}

# Starts the game and waits: for <out>\done (then a few seconds, so the last frame times are
# written), for the game to end, or for the time limit. Returns how it ended.
function Invoke-Game([string]$gameExe, [string]$out, [int]$limit, [bool]$waitForDone) {
    $arguments = @('run', "`"$gameExe`"", '--execute', '--console', $Console)
    $p = Start-Process -FilePath $exe -ArgumentList $arguments -WorkingDirectory $here -PassThru `
        -RedirectStandardError (Join-Path $out 'log.txt') -RedirectStandardOutput (Join-Path $out 'stdout.txt')
    $started = Get-Date
    $done = Join-Path $out 'done'
    while ($true) {
        if ($p.HasExited) {
            $p.WaitForExit()
            if ($p.ExitCode -eq 0 -and $waitForDone -and (Test-Path -LiteralPath $done)) { return 'done' }
            return "exited ($($p.ExitCode))"
        }
        if ($waitForDone -and (Test-Path -LiteralPath $done)) {
            Start-Sleep -Seconds 3
            if ($p.HasExited) {
                $p.WaitForExit()
                if ($p.ExitCode -ne 0) { return "exited ($($p.ExitCode))" }
            } else {
                Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
                if (-not $p.WaitForExit(15000)) { throw 'Game still running after the route ended.' }
            }
            return 'done'
        }
        if (((Get-Date) - $started).TotalSeconds -gt $limit) {
            Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
            if (-not $p.WaitForExit(15000)) { throw 'Game still running after timeout.' }
            return 'timeout'
        }
        Start-Sleep -Milliseconds 500
    }
}

# --- Main -----------------------------------------------------------------------------------

function Measure-BorealLog([string]$Path) {
    if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) { throw "Missing log '$Path'." }
    # Keep no file paths, game data or raw lines in the report. These timings
    # can overlap on several threads. Do not assign each stall to a single cause.
    $counts = [ordered]@{
        LoggedHitches = 0; LongestLoggedMs = $null
        WithPipelineWait = 0; WithTextureCreation = 0; WithGpuWait = 0
        PopulationChanges = 0; LowestLoggedPercent = $null
        CrowdHookWarnings = 0; TrafficHookWarnings = 0
    }
    $culture = [Globalization.CultureInfo]::InvariantCulture
    foreach ($raw in [IO.File]::ReadLines((Get-Item -LiteralPath $Path).FullName)) {
        if ($raw.Contains('none for this build (population)')) {
            $counts.CrowdHookWarnings++
            $counts.TrafficHookWarnings++
        } elseif ($raw.Contains('crowd population hooks incomplete')) {
            $counts.CrowdHookWarnings++
        } elseif ($raw.Contains('traffic population hooks incomplete')) {
            $counts.TrafficHookWarnings++
        } elseif ($raw.Contains('hitch: frame interval exceeded threshold')) {
            $line = $raw -replace '\x1b\[[0-9;]*m',''
            if ($line -notmatch '\bdt_ms\s*=\s*(\d+(?:\.\d+)?)(?:\s|$|,)') { continue }
            $dt = [double]::Parse($Matches[1], $culture)
            if ($dt -le 0) { continue }
            $counts.LoggedHitches++
            if ($dt -gt $counts.LongestLoggedMs) { $counts.LongestLoggedMs = $dt }
            if ($line -match '\bpso_wait_ms\s*=\s*(\d+(?:\.\d+)?)(?:\s|$|,)' -and
                [double]::Parse($Matches[1], $culture) -ge 2) { $counts.WithPipelineWait++ }
            if ($line -match '\btex_make_ms\s*=\s*(\d+(?:\.\d+)?)(?:\s|$|,)' -and
                [double]::Parse($Matches[1], $culture) -ge 4) { $counts.WithTextureCreation++ }
            if ($line -match '\bgpu_wait_ms\s*=\s*(\d+(?:\.\d+)?)(?:\s|$|,)' -and
                [double]::Parse($Matches[1], $culture) -ge 4) { $counts.WithGpuWait++ }
        } elseif ($raw.Contains('Boreal: ambient population relative to preset')) {
            $line = $raw -replace '\x1b\[[0-9;]*m',''
            if ($line -match '\bpercent\s*=\s*(50|65|80|100)\b') {
                $pct = [int]$Matches[1]
                $counts.PopulationChanges++
                if ($null -eq $counts.LowestLoggedPercent -or $pct -lt $counts.LowestLoggedPercent) {
                    $counts.LowestLoggedPercent = $pct
                }
            }
        }
    }
    [pscustomobject]$counts
}

if ($AnalyzeLog) {
    Measure-BorealLog $AnalyzeLog
    return
}
if ($Analyze) {
    if (-not (Test-Path -LiteralPath $Analyze -PathType Leaf)) { throw "Missing frame-time file '$Analyze'." }
    $segments = @(Read-Segments (Get-Item -LiteralPath $Analyze).FullName)
    if (-not $segments.Count) { throw 'No positive frame times were recorded.' }
    $segments | ForEach-Object { Measure-Segment $_ }
    return
}
$Pack = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Pack)
foreach ($name in $Scene) {
    if (-not $name.Trim() -or $name -in '.', '..', 'results' -or $name -match '[\\/:]') {
        throw 'Use a single folder name for each scene.'
    }
}
if ($Record -and $Freeze) { throw 'Give -Record or -Freeze, not both.' }
if (($Record -or $Freeze) -and ($Scene.Count -ne 1 -or $Scene[0] -eq 'all')) { throw '-Record and -Freeze take one -Scene name.' }
$gameExe = Resolve-Game $Game
$folders = Get-LauncherFolders $gameExe

if ($Freeze) {
    $dir = Join-Path $Pack $Scene[0]
    if (Get-Process -Name 'vodka', 'vodka-znver5' -ErrorAction SilentlyContinue) { throw 'Close the game first: its saves are still being written.' }
    if (-not (Test-Path -LiteralPath $folders.Data -PathType Container)) { throw "No data folder at '$($folders.Data)'." }
    Copy-DataFolder $folders.Data (Join-Path $dir 'data')
    Write-Host "Froze '$($folders.Data)' as scene '$($Scene[0])' ($dir\data)."
    if (-not (Test-Path -LiteralPath (Join-Path $dir 'route.txt'))) { Write-Host "Next: .\test-route.ps1 -Pack '$Pack' -Scene $($Scene[0]) -Record" }
    exit 0
}

if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "vodka.exe is not beside this script ($here)." }
if (-not (Test-Path -LiteralPath (Join-Path $here 'D3D12\D3D12Core.dll'))) { throw 'The runtimes are missing: run play.ps1 (or the launcher) once first.' }

$base = [ordered]@{
    LARP_FSR_PATH        = (Join-Path $here 'fsr')
    LARP_FRAME_RATE      = "$FrameRate"
    LARP_CACHE_DIR       = $folders.Cache
    LARP_CROWD_DENSITY   = '0'
    LARP_TRAFFIC_DENSITY = '0'
    LARP_INPUT_RECORD    = ''
}
foreach ($k in $portable.Keys) { $base[$k] = $portable[$k] }
if ($Resolution) { $base['LARP_RESOLUTION'] = $Resolution }
$work = Join-Path ([System.IO.Path]::GetTempPath()) ("vodka-test-route-" + [guid]::NewGuid().ToString('N'))

if ($Record) {
    $dir = Join-Path $Pack $Scene[0]
    if (-not (Test-Path -LiteralPath (Join-Path $dir 'data') -PathType Container)) { throw "Scene '$($Scene[0])' has no data\ yet: save at the start spot, close the game, then -Freeze." }
    $destination = Join-Path $dir 'route.txt'
    $out = Join-Path $work 'record'
    $route = Join-Path $out 'route.txt'
    if (Test-Path -LiteralPath $out) { Remove-Item -LiteralPath $out -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $out | Out-Null
    $start = Join-Path $out 'start.txt'
    Set-Content -LiteralPath $start -Value '0s until-world a 1500' -Encoding ascii
    $data = Join-Path $out 'data'
    Copy-DataFolder (Join-Path $dir 'data') $data
    $vars = Join-Vars $base (Read-SceneEnv $dir) ([ordered]@{
            LARP_DATA_DIR = $data; LARP_INPUT_SCRIPT = $start; LARP_INPUT_SCRIPT_OUT = $out
            LARP_INPUT_RECORD = $route; LARP_FRAMETIMES = ''
        })
    Write-Host "Recording '$($Scene[0])'. The start screen is passed for you; play the route with a controller, then quit the game."
    $saved = Set-Env $vars
    try { $how = Invoke-Game $gameExe $out 86400 $false } finally { Restore-Env $saved }
    if ($how -ne 'exited (0)' -or -not (Test-Path -LiteralPath $route -PathType Leaf) -or (Get-Item -LiteralPath $route).Length -eq 0) {
        throw "Recording failed ($how). See $out"
    }
    # The recording ends with `done` a moment after its last step.
    $last = 0.0
    foreach ($line in Get-Content -LiteralPath $route) {
        $m = [regex]::Match($line, '^w([0-9.]+)\s')
        if ($m.Success) { $last = [math]::Max($last, [double]::Parse($m.Groups[1].Value, [cultureinfo]::InvariantCulture)) }
    }
    Add-Content -LiteralPath $route -Value ('w{0} done' -f ([math]::Round($last + 2, 3)).ToString([cultureinfo]::InvariantCulture)) -Encoding ascii
    if (Test-Path -LiteralPath $destination) { Copy-Item -LiteralPath $destination -Destination "$destination.bak" -Force }
    Copy-Item -LiteralPath $route -Destination $destination -Force
    Write-Host "Recorded to $destination ($how). Add 'w<seconds> mark <label>' and 'w<seconds> shot <name>' lines where you want segments and screenshots."
    Remove-Item -LiteralPath $out -Recurse -Force -ErrorAction SilentlyContinue
    if (-not (Get-ChildItem -LiteralPath $work -Force)) { [IO.Directory]::Delete($work) }
    exit 0
}

$scenes = @(Get-Scenes)
$results = Join-Path $Pack 'results'
$previous = Get-ChildItem -LiteralPath $results -Directory -ErrorAction SilentlyContinue |
    Where-Object { Test-Path -LiteralPath (Join-Path $_.FullName 'summary.csv') } | Sort-Object Name | Select-Object -Last 1
$batch = Join-Path $results (Get-Date -Format 'yyyyMMdd-HHmmss-fff')
New-Item -ItemType Directory -Force -Path $batch | Out-Null
$rows = [System.Collections.Generic.List[object]]::new()

foreach ($name in $scenes) {
    $dir = Join-Path $Pack $name
    $route = Join-Path $dir 'route.txt'
    if (-not (Test-Path -LiteralPath (Join-Path $dir 'data') -PathType Container)) { Write-Warning "Scene '$name' has no data\; skipped."; continue }
    if (-not (Test-Path -LiteralPath $route -PathType Leaf)) { Write-Warning "Scene '$name' has no route.txt; skipped."; continue }
    $sceneVars = Read-SceneEnv $dir
    for ($run = 1; $run -le $Runs; $run++) {
        $out = Join-Path $batch "$name-$run"
        New-Item -ItemType Directory -Force -Path $out | Out-Null
        Copy-Item -LiteralPath $route -Destination (Join-Path $out 'route.txt')
        $data = Join-Path $work "$name-data"
        Copy-DataFolder (Join-Path $dir 'data') $data
        $vars = Join-Vars $base $sceneVars ([ordered]@{
                LARP_DATA_DIR = $data; LARP_INPUT_SCRIPT = $route; LARP_INPUT_SCRIPT_OUT = $out
                LARP_FRAMETIMES = (Join-Path $out 'frametimes.txt')
            })
        Write-Host "[$name $run/$Runs] running..."
        $saved = Set-Env $vars
        try { $how = Invoke-Game $gameExe $out $TimeLimit $true } finally { Restore-Env $saved }
        Get-ChildItem -LiteralPath $data -Recurse -Filter 'crashes.log' -ErrorAction SilentlyContinue |
            Select-Object -First 1 | ForEach-Object { Copy-Item -LiteralPath $_.FullName -Destination (Join-Path $out 'crashes.log') }
        Remove-Item -LiteralPath $data -Recurse -Force -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath (Join-Path $out 'done') -ErrorAction SilentlyContinue
        $measured = @(Read-Segments (Join-Path $out 'frametimes.txt') | ForEach-Object { Measure-Segment $_ $vars.LARP_FRAME_RATE })
        # Confirm what the runtime parsed, even if the script was pointed at
        # a different title data directory. This is not a GPU buffer readback.
        $fallback = $false
        $nativeRead = $null
        $reportedConsole = $null
        $provider = $null
        $providerChanged = $false
        $fsrSettings = $false
        $fsrError = $false
        if ($Native -or $Fsr) {
            $ratioRead = $false
            $outputRead = $false
            foreach ($file in 'stdout.txt', 'log.txt') {
                $path = Join-Path $out $file
                if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { continue }
                foreach ($line in [IO.File]::ReadLines($path)) {
                    if ($line -match '^\s*console\s+Xbox Series ([XS])\s*$') {
                        $reportedConsole = 'series-' + $Matches[1].ToLowerInvariant()
                    }
                    if ($line.Contains("output $Resolution is not one of the title")) { $fallback = $true }
                    if ($line.Contains('settings.ini:') -and $line.Contains('scaling_mode=1/1') -and
                        $line.Contains('taa=1') -and $line.Contains('upscaler=off') -and $line.Contains('frame_generation=off')) {
                        $ratioRead = $true
                    }
                    if ($Fsr -and $line.Contains('FSR:')) {
                        $observed = Get-FsrProvider $line
                        if ($observed) {
                            if ($provider -and $provider -ne $observed) { $providerChanged = $true }
                            $provider = $observed
                        }
                        if ($line -match 'FSR: (a call failed|a dispatch recorded nothing|the title.s upscaler context was not made)') { $fsrError = $true }
                    }
                    if ($Fsr -and $line.Contains('settings.ini:') -and $line.Contains('upscaler=fsr (LARP_UPSCALER)') -and
                        $line.Contains('frame_generation=off (LARP_FRAME_GENERATION)') -and
                        $line.Contains("upscaler_mode=$($vars.LARP_UPSCALER_SCALE) (LARP_UPSCALER_SCALE)")) { $fsrSettings = $true }
                    if ($line.Contains("output size this run: $Resolution from ")) { $outputRead = $true }
                }
            }
            if ($Native) { $nativeRead = $ratioRead -and $outputRead -and $reportedConsole -eq 'series-x' }
        }
        if ($how -eq 'done') {
            if ((Get-Item -LiteralPath (Join-Path $out 'crashes.log') -ErrorAction SilentlyContinue).Length -gt 0) { $how = 'crash log' }
            elseif ($fallback) { $how = 'resolution fallback' }
            elseif (-not $measured.Count) { $how = 'no frame times' }
            elseif (($Native -or $Fsr) -and $reportedConsole -eq 'series-s') { $how = 'wrong console' }
            elseif (($Native -or $Fsr) -and -not $reportedConsole) { $how = 'console unconfirmed' }
            elseif ($Fsr -and $fsrError) { $how = 'FSR error' }
            elseif ($Fsr -and $providerChanged) { $how = 'FSR provider changed' }
            elseif ($Fsr -and -not $provider) { $how = 'FSR unconfirmed' }
            elseif ($Fsr -and $provider -ne $Fsr -and -not $provider.StartsWith("$Fsr.")) { $how = 'FSR fallback' }
            elseif ($Fsr -and -not ($fsrSettings -and $outputRead)) { $how = 'FSR settings unconfirmed' }
            elseif ($Native -and -not $nativeRead) { $how = 'native settings unconfirmed' }
        }
        $lines = @("scene $name, run ${run}: $how", ($measured | Format-Table -AutoSize | Out-String -Width 200).TrimEnd())
        if ($Fsr) { $lines += "FSR requested $Fsr, observed $provider, mode $FsrMode, texture drop $TextureDrop" }
        if ($Population) {
            $lines += "Population $Population, base $($vars.LARP_CROWD_DENSITY), cap $($vars.LARP_FRAME_RATE), in-world worker cap $($vars.LARP_IN_WORLD_PIPELINE_WORKERS)"
            # Keep each stream separate. Its warnings and stalls cover the whole run.
            foreach ($file in 'stdout.txt', 'log.txt') {
                $path = Join-Path $out $file
                if (Test-Path -LiteralPath $path -PathType Leaf) {
                    $lines += "Whole run ($file)"
                    $lines += (Measure-BorealLog $path | Format-List | Out-String).TrimEnd()
                }
            }
        }
        Set-Content -LiteralPath (Join-Path $out 'summary.txt') -Value $lines -Encoding utf8
        # Retain failures without manufacturing a zero-FPS measurement.
        if (-not $measured.Count) { $measured = @([pscustomobject]@{ Frames = 0 }) }
        foreach ($m in $measured) {
            $rows.Add([pscustomobject]@{
                    Scene = $name; Run = $run; Result = $how; Handheld = $Handheld; Native = $Native; NativeSettingsRead = $nativeRead; Fallback = $fallback
                    FsrRequested = $Fsr; FsrRunning = $provider; FsrMode = if ($Fsr) { $FsrMode }; TextureDrop = $vars.LARP_TEXTURE_DETAIL
                    Cap = $vars.LARP_FRAME_RATE; Output = $vars.LARP_RESOLUTION; Console = $Console; ReportedConsole = $reportedConsole
                    P99Ms = $m.P99Ms; Over45Pct = $m.Over45Pct; Over50Pct = $m.Over50Pct; Over60Pct = $m.Over60Pct; Over50ms = $m.Over50ms
                    Population = $Population; BaseDensity = $vars.LARP_CROWD_DENSITY; InWorldWorkerCap = $vars.LARP_IN_WORLD_PIPELINE_WORKERS
                    AdaptiveTarget = $vars.LARP_BOREAL_TARGET_FPS; LatePct = $m.LatePct; HitchesPerMin = $m.HitchesPerMin
                    Segment = $m.Segment; Frames = $m.Frames
                    AvgFps = $m.AvgFps; Low1Fps = $m.Low1Fps; Low01Fps = $m.Low01Fps; LongestMs = $m.LongestMs
                })
        }
        $crash = if (Test-Path -LiteralPath (Join-Path $out 'crashes.log')) { ', crashes.log kept' } else { '' }
        Write-Host "[$name $run/$Runs] $how$crash"
    }
}

if (Test-Path -LiteralPath $work -PathType Container) {
    if (-not (Get-ChildItem -LiteralPath $work -Force)) { [IO.Directory]::Delete($work) }
}
$csv = Join-Path $batch 'summary.csv'
# Windows PowerShell 5.1 writes a type line without -NoTypeInformation; 7 warns that it is obsolete.
$noType = if ($PSVersionTable.PSVersion.Major -lt 6) { @{ NoTypeInformation = $true } } else { @{} }
$rows | Export-Csv -LiteralPath $csv -Encoding utf8 @noType

# This batch beside the one before: each scene's segments in route order, averaged over runs.
function Get-Means($table) {
    $groups = [ordered]@{}
    foreach ($r in $table) {
        if ($r.Result -ne 'done' -or [int]$r.Frames -le 0) { continue }
        $key = "$($r.Scene)|$($r.Segment)"
        if (-not $groups.Contains($key)) { $groups[$key] = [System.Collections.Generic.List[object]]::new() }
        $groups[$key].Add($r)
    }
    foreach ($key in $groups.Keys) {
        $g = $groups[$key]
        [pscustomobject]@{
            Key       = $key; Scene = $g[0].Scene; Segment = $g[0].Segment
            Profile   = if ($g[0].FsrRequested) { "$($g[0].Output) / $($g[0].Cap) / FSR $($g[0].FsrRunning) $($g[0].FsrMode) / -$($g[0].TextureDrop)" } else { "$($g[0].Output) / $($g[0].Cap)" }
            Population = $g[0].Population
            Adaptive  = $g[0].AdaptiveTarget
            Workers   = $g[0].InWorldWorkerCap
            HitchesPerMin = if ($null -ne $g[0].HitchesPerMin) { [math]::Round(($g | ForEach-Object { [double]$_.HitchesPerMin } | Measure-Object -Average).Average, 2) }
            P99Ms     = [math]::Round(($g | ForEach-Object { [double]$_.P99Ms } | Measure-Object -Average).Average, 2)
            LatePct   = if ($null -ne $g[0].LatePct) { [math]::Round(($g | ForEach-Object { [double]$_.LatePct } | Measure-Object -Average).Average, 2) }
            AvgFps    = [math]::Round(($g | ForEach-Object { [double]$_.AvgFps } | Measure-Object -Average).Average, 1)
            Low1Fps   = [math]::Round(($g | ForEach-Object { [double]$_.Low1Fps } | Measure-Object -Average).Average, 1)
            LongestMs = ($g | ForEach-Object { [double]$_.LongestMs } | Measure-Object -Maximum).Maximum
        }
    }
}
$now = @(Get-Means $rows)
$before = @{}
if ($previous) { foreach ($b in Get-Means (Import-Csv -LiteralPath (Join-Path $previous.FullName 'summary.csv'))) { $before[$b.Key] = $b } }
$compare = $now | ForEach-Object {
    $b = $before[$_.Key]
    [pscustomobject]@{
        Scene         = $_.Scene
        Segment       = $_.Segment
        Profile       = $_.Profile
        ProfileBefore = if ($b) { $b.Profile } else { '' }
        Population    = $_.Population
        PrevPopulation = if ($b) { $b.Population } else { '' }
        Adaptive      = $_.Adaptive
        PrevAdaptive  = if ($b) { $b.Adaptive } else { '' }
        Workers       = $_.Workers
        PrevWorkers   = if ($b) { $b.Workers } else { '' }
        HitchesPerMin = $_.HitchesPerMin
        PrevHitches   = if ($b) { $b.HitchesPerMin } else { '' }
        P99Ms         = $_.P99Ms
        PrevP99Ms     = if ($b) { $b.P99Ms } else { '' }
        LatePct       = $_.LatePct
        PrevLatePct   = if ($b) { $b.LatePct } else { '' }
        AvgFps        = $_.AvgFps
        AvgBefore     = if ($b) { $b.AvgFps } else { '' }
        Low1Fps       = $_.Low1Fps
        Low1Before    = if ($b) { $b.Low1Fps } else { '' }
        LongestMs     = $_.LongestMs
        LongestBefore = if ($b) { $b.LongestMs } else { '' }
    }
}
$title = if ($previous) { "This batch ($(Split-Path -Leaf $batch)) and the one before ($($previous.Name)):" } else { "This batch ($(Split-Path -Leaf $batch)); no earlier batch to compare with:" }
$excluded = @($rows | Where-Object { $_.Result -ne 'done' } | Group-Object Scene, Run).Count
$text = @($title, "Excluded incomplete or invalid runs: $excluded", ($compare | Format-Table -AutoSize | Out-String -Width 450).TrimEnd())
Set-Content -LiteralPath (Join-Path $batch 'compare.txt') -Value $text -Encoding utf8
$text | Write-Host
Write-Host "Results: $batch"
