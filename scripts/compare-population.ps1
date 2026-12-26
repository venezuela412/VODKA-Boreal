# Run from a Git checkout with the v1.0.0-pre.8 tag, Rust and PowerShell.
# This builds only the standalone population benchmark. Keep the CSVs for review.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$tag = 'v1.0.0-pre.8'
$baseline = git -C $root rev-parse --verify "$tag^{commit}"
if ($LASTEXITCODE -or $baseline -ne '1f3d4bc3ad44bd439b591289e818b5c0945598ed') {
    throw 'Expected the original v1.0.0-pre.8 tag in this checkout.'
}
$out = Join-Path ([IO.Path]::GetTempPath()) ("boreal-population-" + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $out | Out-Null
Write-Host "Results in $out"
$relative = 'crates/larp-hle/src/population/adaptive.rs'
git -C $root show "${tag}:$relative" | Set-Content -Encoding utf8 "$out/baseline.rs"
if ($LASTEXITCODE) { throw 'Cannot read the baseline controller.' }
$bench = Join-Path $PSScriptRoot 'bench-population.rs'
(Get-Content $bench -Raw).Replace("../$relative",'baseline.rs') | Set-Content -Encoding utf8 "$out/before.rs"
foreach ($version in 'before','after') {
    $source = if ($version -eq 'before') { "$out/before.rs" } else { $bench }
    $exe = "$out/$version.exe"
    rustc --edition 2024 -O $source -o $exe
    if ($LASTEXITCODE) { throw "Cannot compile $version." }
    & $exe | Set-Content -Encoding utf8 "$out/$version.csv"
    if ($LASTEXITCODE) { throw "Cannot run $version." }
    & $exe --mixed | Set-Content -Encoding utf8 "$out/$version-mixed.csv"
    if ($LASTEXITCODE) { throw "Cannot run mixed routes for $version." }
}
$a = @(Import-Csv "$out/before.csv")
$b = @(Import-Csv "$out/after.csv")
if ($a.Count -ne 42 -or $b.Count -ne 42) { throw 'Incomplete traffic results.' }
$improved = 0
$controls = 0
foreach ($i in 0..41) {
    if ($a[$i].scene -eq 'traffic' -and [int]$a[$i].threshold_pct -lt 100) {
        if ([int]$b[$i].changes -lt [int]$a[$i].changes -and [int]$b[$i].slow_frames -lt [int]$a[$i].slow_frames) { $improved++ }
    } elseif ([int]$b[$i].changes -eq 0 -and $a[$i].slow_frames -eq $b[$i].slow_frames) { $controls++ }
}
Write-Host "$improved/27 dense cases with fewer changes and slow frames. $controls/15 controls unchanged."
$old = @(Import-Csv "$out/before-mixed.csv")
$new = @(Import-Csv "$out/after-mixed.csv")
if ($old.Count -ne 1050 -or $new.Count -ne 1050) { throw 'Incomplete mixed results.' }
foreach ($cap in 45,50,60) {
    $less = $same = $more = $previous = $current = 0
    foreach ($i in 0..1049) {
        if ($old[$i].cap -ne "$cap") { continue }
        $x = [int]$old[$i].over45_ms
        $y = [int]$new[$i].over45_ms
        $previous += $x
        $current += $y
        if ($x -gt $y) { $less++ } elseif ($x -eq $y) { $same++ } else { $more++ }
    }
    if ($less + $same + $more -ne 350) { throw 'Unbalanced mixed results.' }
    Write-Host "Cap $cap | time in intervals above 22223 us | less $less | same $same | more $more | mean ms $($previous/350) -> $($current/350)"
}
