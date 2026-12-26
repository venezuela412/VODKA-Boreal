# Shared by play.ps1 and test-route.ps1. Match presets.rs. The environment
# parser takes numeric render scales, while settings.ini uses mode names.
function Get-HandheldOptions {
    param([Parameter(Mandatory)] [ValidateSet('45', '50', '60')] [string]$Target, [switch]$Native)
    $fast = $Target -ne '45'
    $density = if ($fast) { '25%' } else { '40%' }
    $options = [ordered]@{
        LARP_UPSCALER          = 'fsr'
        LARP_UPSCALER_SCALE    = if ($fast) { '0.5' } else { '0.58' }
        LARP_FSR_VERSION       = '3.1'
        LARP_FRAME_GENERATION  = 'off'
        LARP_XESS_FG           = '0'
        LARP_NEURAL_RENDERING  = 'off'
        LARP_RR                = 'off'
        LARP_REFLEX            = 'off'
        LARP_ANTI_LAG          = 'off'
        LARP_DRAW_SCALE        = if ($fast) { '40%' } else { '50%' }
        LARP_BOREAL_TARGET_FPS = $Target
        LARP_CROWD_DENSITY     = $density
        LARP_TRAFFIC_DENSITY   = $density
        LARP_TEXTURE_DETAIL    = '2'
        LARP_SUBRENDER_WORKERS = '5'
        LARP_LAZY_PIPELINES    = '1'
        LARP_ULTRAWIDE         = '0'
        LARP_VSYNC             = '0'
    }
    if ($Native) {
        $options.LARP_UPSCALER = 'off'
        $options.Remove('LARP_UPSCALER_SCALE')
        $options.Remove('LARP_FSR_VERSION')
    }
    $options
}

$BorealOutputs = @{
    '1080p' = '1920x1080'; '1200p' = '1920x1200'
    '1440p' = '2560x1440'; '1600p' = '2560x1600'
    '2160p' = '3840x2160'; '2400p' = '3840x2400'
}

# Resolve both scripts' options before downloading anything or touching data.
function Get-PortableLaunch {
    param([string]$Handheld, [string]$Native, [System.Collections.IDictionary]$Bound)
    if ($Native) {
        $size = $BorealOutputs[$Native]
        if (-not $size) { throw 'Unsupported native resolution.' }
        $rate = if ($Bound.ContainsKey('FrameRate')) { $Bound['FrameRate'] } else { 45 }
        if ($Handheld -or $Bound['Console'] -eq 'series-s' -or
            ($Bound.ContainsKey('Resolution') -and $Bound['Resolution'] -ne $size) -or
            $rate -notin 45, 50, 60) {
            throw 'Native requires Series X, a matching resolution and a cap of 45, 50 or 60. Omit -Handheld.'
        }
        return [pscustomobject]@{
            Console = 'series-x'; Resolution = $size; Rate = $rate
            Options = Get-HandheldOptions $rate -Native
        }
    }
    $rate = if ($Bound.ContainsKey('FrameRate')) { $Bound['FrameRate'] } else { [int]$Handheld }
    $options = Get-HandheldOptions $Handheld
    $options.LARP_BOREAL_TARGET_FPS = if ($rate -in 45, 50, 60) { "$rate" } else { '0' }
    [pscustomobject]@{
        Console = if ($Bound.ContainsKey('Console')) { $Bound['Console'] } else { 'series-x' }
        Resolution = if ($Bound.ContainsKey('Resolution')) { $Bound['Resolution'] } else { '1280x720' }
        Rate = $rate
        Options = $options
    }
}

# These two title fields have no environment variable. Keep every other key
# and comment, including a UTF-8 BOM, and replace the file on the same volume.
function Set-NativeTitleSettings {
    param([Parameter(Mandatory)] [string]$DataDir)
    $folder = [IO.Path]::Combine($DataDir, '7952987A')
    [IO.Directory]::CreateDirectory($folder) | Out-Null
    $path = [IO.Path]::Combine($folder, 'settings.ini')
    $utf8 = [Text.UTF8Encoding]::new($false, $true)
    $existed = [IO.File]::Exists($path)
    $old = if ($existed) { $utf8.GetString([IO.File]::ReadAllBytes($path)) } else { '' }
    if ($old.Contains([char]0)) { throw "Expected a UTF-8 settings file at $path" }
    $text = $old.TrimStart([char]0xFEFF)
    $bom = $old.Substring(0, $old.Length - $text.Length)
    $eol = if ($text.Contains("`n") -and -not $text.Contains("`r`n")) { "`n" } else { "`r`n" }
    $missing = ''
    foreach ($pair in ([ordered]@{ scaling_mode = '1/1'; taa = '1' }).GetEnumerator()) {
        $key = $pair.Key
        $value = $pair.Value
        $pattern = [regex]::new("(?m)^([ \t]*$key[ \t]*=[ \t]*)[^;#\r\n]*?([ \t]*(?:[;#][^\r\n]*)?)(?=\r?$)")
        if ($pattern.IsMatch($text)) {
            $text = $pattern.Replace($text, ('${1}' + $value + '${2}'))
        } else {
            $missing += "$key = $value$eol"
        }
    }
    if ($missing) {
        $section = [regex]::Match($text, '(?m)^\s*\[picture\][^\r\n]*(?:\r?\n|$)')
        if ($section.Success) {
            if (-not $section.Value.EndsWith("`n")) { $missing = $eol + $missing }
            $text = $text.Insert($section.Index + $section.Length, $missing)
        } else {
            if ($text.Length -and -not $text.EndsWith("`n")) { $text += $eol }
            $text += "[picture]$eol$missing"
        }
    }
    $text = $bom + $text
    if ($text -ceq $old) { return }
    $temp = [IO.Path]::Combine($folder, [IO.Path]::GetRandomFileName())
    try {
        [IO.File]::WriteAllText($temp, $text, $utf8)
        if ($existed) {
            if ($utf8.GetString([IO.File]::ReadAllBytes($path)) -cne $old) {
                throw 'Settings changed during launch. Close other instances and retry.'
            }
            $backup = "$path.before-native"
            if ([IO.File]::Exists($backup)) { $backup = "$temp.bak" }
            [IO.File]::Replace($temp, $path, $backup)
            if ($backup -eq "$temp.bak") { [IO.File]::Delete($backup) }
        } else {
            [IO.File]::Move($temp, $path)
        }
    } finally {
        if ([IO.File]::Exists($temp)) { [IO.File]::Delete($temp) }
    }
}

# Keep pipeline concurrency fixed when comparing population settings.
function Set-RoutePopulation {
    param([Parameter(Mandatory)] [System.Collections.IDictionary]$Options,
          [ValidateSet('Fixed','Adaptive','Keep50','Keep75')] [string]$Mode)
    $Options['LARP_IN_WORLD_PIPELINE_WORKERS'] = '2'
    $Options['LARP_BOREAL_KEEP_POPULATION'] = '0'
    if ($Mode -eq 'Fixed') { $Options.LARP_BOREAL_TARGET_FPS = '0' }
    if ($Mode -in 'Keep50','Keep75') {
        $base = if ($Mode -eq 'Keep50') { '50%' } else { '75%' }
        $Options.LARP_CROWD_DENSITY = $base
        $Options.LARP_TRAFFIC_DENSITY = $base
        $Options.LARP_BOREAL_KEEP_POPULATION = '1'
    }
}

# A controlled A/B comparison. Pin the same Series X workload and disable
# generated frames even if the copied title settings previously enabled them.
function Get-FsrBenchmark {
    param([ValidateSet('3.1','4')] [string]$Version,
          [ValidateSet('NativeAA','UltraQuality','Quality','Balanced','Performance')] [string]$Mode,
          [ValidateSet('45','50','60')] [string]$Rate,
          [ValidateSet('0','1','2')] [string]$TextureDrop)
    $scales = @{ NativeAA='1'; UltraQuality='0.77'; Quality='0.6666666666666666'; Balanced='0.58'; Performance='0.5' }
    $options = Get-HandheldOptions $Rate
    $options.LARP_UPSCALER_SCALE = $scales[$Mode]
    $options.LARP_FSR_VERSION = $Version
    $options.LARP_TEXTURE_DETAIL = $TextureDrop
    $options.LARP_SHARPENING = '0.2'
    $options.LARP_SHARPENER = 'rcas'
    $options.LARP_WAIT_PIPELINES = '1'
    $options
}

# A requested version is not proof of an active provider. Match only a successful
# context creation. Strip terminal colours before interpreting the tracing field.
function Get-FsrProvider([string]$line) {
    $plain = $line -replace '\x1b\[[0-9;]*m',''
    if ($plain -match "FSR: the title's upscaler context made.*?\bruns\s*=\s*[`"']?(?:FSR\s+)?(\d+\.\d+(?:\.\d+)*)(?:\s|$|[`"'])") {
        $Matches[1]
    }
}
