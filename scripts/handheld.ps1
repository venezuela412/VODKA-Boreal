# Shared by play.ps1 and test-route.ps1. Match presets.rs. The environment
# parser takes numeric render scales, while settings.ini uses mode names.
function Get-HandheldOptions {
    param([Parameter(Mandatory)] [ValidateSet('45', '60')] [string]$Target)
    $fast = $Target -eq '60'
    $density = if ($fast) { '40%' } else { '50%' }
    [ordered]@{
        LARP_UPSCALER          = 'fsr'
        LARP_UPSCALER_SCALE    = if ($fast) { '0.5' } else { '0.58' }
        LARP_FSR_VERSION       = '3.1'
        LARP_FRAME_GENERATION  = 'off'
        LARP_XESS_FG           = '0'
        LARP_NEURAL_RENDERING  = 'off'
        LARP_RR                = 'off'
        LARP_REFLEX            = 'off'
        LARP_ANTI_LAG          = 'off'
        LARP_DRAW_SCALE        = if ($fast) { '50%' } else { '60%' }
        LARP_CROWD_DENSITY     = $density
        LARP_TRAFFIC_DENSITY   = $density
        LARP_TEXTURE_DETAIL    = '2'
        LARP_SUBRENDER_WORKERS = '5'
        LARP_LAZY_PIPELINES    = '0'
        LARP_ULTRAWIDE         = '0'
        LARP_VSYNC             = '0'
    }
}
