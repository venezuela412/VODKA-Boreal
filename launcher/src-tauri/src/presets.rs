use serde::Serialize;

use std::path::Path;

use anyhow::Result;

use crate::{
    config::{self, Config, LaunchOptions},
    hardware::Hardware,
    settings::{self, DEFAULT, SETTINGS, Values},
};

/// Minimum required AMD Adrenalin driver version (matches the verified baseline PC).
pub const MIN_AMD_DRIVER: (u32, u32, u32) = (26, 11, 2);
pub const MIN_AMD_DRIVER_STR: &str = "26.11.2";

/// Hardware-gated graphics quality tiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    // Portable profiles are always available. Never infer GPU speed from
    // the UMA reservation or let it lock a portable choice out.
    Native1080p45,
    Native1080p50,
    Native1080p60,
    Native1200p45,
    Native1200p50,
    Native1200p60,
    Native1440p45,
    Native1440p50,
    Native1440p60,
    Native1600p45,
    Native1600p50,
    Native1600p60,
    Native2160p45,
    Native2160p50,
    Native2160p60,
    Native2400p45,
    Native2400p50,
    Native2400p60,
    Handheld45,
    Handheld50,
    Handheld60,
    Low,
    Medium,
    High,
    Ultra,
}

impl Tier {
    pub const ALL: [Tier; 25] = [
        Tier::Native1080p45,
        Tier::Native1080p50,
        Tier::Native1080p60,
        Tier::Native1200p45,
        Tier::Native1200p50,
        Tier::Native1200p60,
        Tier::Native1440p45,
        Tier::Native1440p50,
        Tier::Native1440p60,
        Tier::Native1600p45,
        Tier::Native1600p50,
        Tier::Native1600p60,
        Tier::Native2160p45,
        Tier::Native2160p50,
        Tier::Native2160p60,
        Tier::Native2400p45,
        Tier::Native2400p50,
        Tier::Native2400p60,
        Tier::Handheld45,
        Tier::Handheld50,
        Tier::Handheld60,
        Tier::Low,
        Tier::Medium,
        Tier::High,
        Tier::Ultra,
    ];

    pub const fn native(self) -> bool {
        matches!(
            self,
            Tier::Native1080p45 | Tier::Native1080p50 | Tier::Native1080p60 | Tier::Native1200p45 | Tier::Native1200p50 | Tier::Native1200p60
                | Tier::Native1440p45 | Tier::Native1440p50 | Tier::Native1440p60
                | Tier::Native1600p45 | Tier::Native1600p50 | Tier::Native1600p60
                | Tier::Native2160p45 | Tier::Native2160p50 | Tier::Native2160p60
                | Tier::Native2400p45 | Tier::Native2400p50 | Tier::Native2400p60
        )
    }

    pub const fn handheld(self) -> bool {
        self.native() || matches!(self, Tier::Handheld45 | Tier::Handheld50 | Tier::Handheld60)
    }

    pub const fn frame_rate(self) -> &'static str {
        if matches!(
            self,
            Tier::Handheld45 | Tier::Native1080p45 | Tier::Native1200p45
                | Tier::Native1440p45 | Tier::Native1600p45 | Tier::Native2160p45 | Tier::Native2400p45
        ) {
            "45"
        } else if matches!(
            self,
            Tier::Handheld50 | Tier::Native1080p50 | Tier::Native1200p50
                | Tier::Native1440p50 | Tier::Native1600p50 | Tier::Native2160p50 | Tier::Native2400p50
        ) {
            "50"
        } else {
            "60"
        }
    }

    pub const fn id(self) -> &'static str {
        match self {
            Tier::Native1080p45 => "native-1080p-45",
            Tier::Native1080p50 => "native-1080p-50",
            Tier::Native1080p60 => "native-1080p-60",
            Tier::Native1200p45 => "native-1200p-45",
            Tier::Native1200p50 => "native-1200p-50",
            Tier::Native1200p60 => "native-1200p-60",
            Tier::Native1440p45 => "native-1440p-45",
            Tier::Native1440p50 => "native-1440p-50",
            Tier::Native1440p60 => "native-1440p-60",
            Tier::Native1600p45 => "native-1600p-45",
            Tier::Native1600p50 => "native-1600p-50",
            Tier::Native1600p60 => "native-1600p-60",
            Tier::Native2160p45 => "native-2160p-45",
            Tier::Native2160p50 => "native-2160p-50",
            Tier::Native2160p60 => "native-2160p-60",
            Tier::Native2400p45 => "native-2400p-45",
            Tier::Native2400p50 => "native-2400p-50",
            Tier::Native2400p60 => "native-2400p-60",
            Tier::Handheld45 => "handheld-45",
            Tier::Handheld50 => "handheld-50",
            Tier::Handheld60 => "handheld-60",
            Tier::Low => "low",
            Tier::Medium => "medium",
            Tier::High => "high",
            Tier::Ultra => "ultra",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Tier::Native1080p45 => "1080p · 45 FPS",
            Tier::Native1080p50 => "1080p · 50 FPS",
            Tier::Native1080p60 => "1080p · 60 FPS",
            Tier::Native1200p45 => "1200p · 45 FPS",
            Tier::Native1200p50 => "1200p · 50 FPS",
            Tier::Native1200p60 => "1200p · 60 FPS",
            Tier::Native1440p45 => "1440p · 45 FPS",
            Tier::Native1440p50 => "1440p · 50 FPS",
            Tier::Native1440p60 => "1440p · 60 FPS",
            Tier::Native1600p45 => "1600p · 45 FPS",
            Tier::Native1600p50 => "1600p · 50 FPS",
            Tier::Native1600p60 => "1600p · 60 FPS",
            Tier::Native2160p45 => "2160p · 45 FPS",
            Tier::Native2160p50 => "2160p · 50 FPS",
            Tier::Native2160p60 => "2160p · 60 FPS",
            Tier::Native2400p45 => "2400p · 45 FPS",
            Tier::Native2400p50 => "2400p · 50 FPS",
            Tier::Native2400p60 => "2400p · 60 FPS",
            Tier::Handheld45 => "Handheld 45",
            Tier::Handheld50 => "Handheld 50",
            Tier::Handheld60 => "Handheld 60",
            Tier::Low => "Low",
            Tier::Medium => "Medium",
            Tier::High => "High",
            Tier::Ultra => "Ultra",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.id() == id)
    }

    /// Safe floor thresholds in GiB (e.g. 16 GB cards report ~15.9 GiB, 32 GB RAM reports ~30.9 GiB).
    pub const fn min_vram_gb(self) -> f64 {
        match self {
            Tier::Medium => 7.0,
            Tier::High => 11.0,
            Tier::Ultra => 15.0,
            _ => 0.0,
        }
    }

    pub const fn min_ram_gb(self) -> f64 {
        match self {
            Tier::Medium => 15.0,
            Tier::High => 15.0,
            Tier::Ultra => 30.0,
            _ => 0.0,
        }
    }

    /// Marketing-rounded requirement numbers shown in the UI.
    pub const fn display_min_vram_gb(self) -> u32 {
        match self {
            Tier::Medium => 8,
            Tier::High => 12,
            Tier::Ultra => 16,
            _ => 0,
        }
    }

    pub const fn display_min_ram_gb(self) -> u32 {
        match self {
            Tier::Medium => 16,
            Tier::High => 16,
            Tier::Ultra => 32,
            _ => 0,
        }
    }

    pub const fn console(self) -> &'static str {
        match self {
            Tier::Low | Tier::Medium => "series-s",
            _ => "series-x",
        }
    }

    pub const fn resolution(self) -> &'static str {
        match self {
            Tier::Handheld45 | Tier::Handheld50 | Tier::Handheld60 => "1280x720",
            Tier::Low | Tier::Medium | Tier::Native1080p45 | Tier::Native1080p50 | Tier::Native1080p60 => "1920x1080",
            Tier::Native1200p45 | Tier::Native1200p50 | Tier::Native1200p60 => "1920x1200",
            Tier::Native1440p45 | Tier::Native1440p50 | Tier::Native1440p60 => "2560x1440",
            Tier::Native1600p45 | Tier::Native1600p50 | Tier::Native1600p60 => "2560x1600",
            Tier::Native2160p45 | Tier::Native2160p50 | Tier::Native2160p60 => "3840x2160",
            Tier::Native2400p45 | Tier::Native2400p50 | Tier::Native2400p60 => "3840x2400",
            Tier::High => "2560x1440",
            Tier::Ultra => DEFAULT,
        }
    }

    pub const fn upscaler_mode(self) -> &'static str {
        match self {
            Tier::Handheld50 | Tier::Handheld60 | Tier::Low => "performance",
            Tier::Handheld45 | Tier::Medium => "balanced",
            Tier::High | Tier::Ultra => "quality",
            _ => DEFAULT,
        }
    }

    pub const fn frame_generation(self) -> &'static str {
        match self {
            Tier::Medium | Tier::High | Tier::Ultra => "2x",
            _ => "off",
        }
    }

    pub const fn texture_detail(self) -> &'static str {
        match self {
            Tier::Medium | Tier::High | Tier::Ultra => DEFAULT,
            _ => "2 levels down",
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TierSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub rank: u8,
    pub min_vram_gb: u32,
    pub min_ram_gb: u32,
    pub console: &'static str,
    pub resolution: &'static str,
    pub native: bool,
    pub upscaler_mode: &'static str,
    pub frame_rate: &'static str,
    pub frame_generation: &'static str,
    pub texture_detail: &'static str,
}

pub fn tier_specs() -> Vec<TierSpec> {
    Tier::ALL
        .iter()
        .map(|&tier| TierSpec {
            id: tier.id(),
            label: tier.label(),
            rank: tier as u8,
            min_vram_gb: tier.display_min_vram_gb(),
            min_ram_gb: tier.display_min_ram_gb(),
            console: tier.console(),
            resolution: tier.resolution(),
            native: tier.native(),
            upscaler_mode: tier.upscaler_mode(),
            frame_rate: tier.frame_rate(),
            frame_generation: tier.frame_generation(),
            texture_detail: tier.texture_detail(),
        })
        .collect()
}

/// Highest graphics tier unlocked by the machine's VRAM and RAM (in GiB).
pub fn max_unlocked_tier(vram_gb: f64, ram_gb: f64) -> Tier {
    if vram_gb >= Tier::Ultra.min_vram_gb() && ram_gb >= Tier::Ultra.min_ram_gb() {
        Tier::Ultra
    } else if vram_gb >= Tier::High.min_vram_gb() && ram_gb >= Tier::High.min_ram_gb() {
        Tier::High
    } else if vram_gb >= Tier::Medium.min_vram_gb() && ram_gb >= Tier::Medium.min_ram_gb() {
        Tier::Medium
    } else {
        Tier::Low
    }
}

/// UMA reservation is not a measure of GPU performance.
pub fn apu_default(vendor: Option<u32>, gpu: Option<&str>) -> Option<Tier> {
    let name = gpu?.to_ascii_lowercase();
    if vendor != Some(0x1002) || !name.contains("radeon") {
        return None;
    }
    for model in name.split(|c: char| !c.is_ascii_alphanumeric()) {
        match model {
            "8060s" | "8050s" => return Some(Tier::Native1080p45),
            "890m" | "880m" | "860m" | "780m" | "760m" | "740m" | "680m" | "660m" | "z1" | "z2" => {
                return Some(Tier::Handheld45);
            }
            _ => {}
        }
    }
    None
}

pub fn panel_default(tier: Tier, width: Option<u32>, height: Option<u32>) -> Tier {
    match (tier, width, height) {
        (Tier::Native1080p45, Some(w), Some(h))
            if w >= 1920 && h >= 1200 && u64::from(w) * 10 == u64::from(h) * 16 =>
        {
            Tier::Native1200p45
        }
        (Tier::Native1080p45, Some(w), Some(h)) if w < 1920 || h < 1080 => Tier::Handheld45,
        _ => tier,
    }
}

pub fn selected_tier(requested: &str, hw: &Hardware, override_enabled: bool) -> Tier {
    let requested = if requested.is_empty() {
        hw.rdna.default_preset.as_deref().unwrap_or("")
    } else {
        requested
    };
    resolve_tier(requested, max_tier(hw), override_enabled)
}

/// Resolves the effective tier, clamping to `max` whenever `override_enabled` is false.
pub fn resolve_tier(requested: &str, max: Tier, override_enabled: bool) -> Tier {
    let chosen = Tier::from_id(requested).unwrap_or(max);
    if override_enabled {
        chosen
    } else if chosen > max {
        max
    } else {
        chosen
    }
}

/// Applies a tier's locked graphics & engine launch options onto `launch`.
/// Preserves non-graphics preferences (language, DualSense, auto-minimize, skip-intro, overlay HUD).
pub fn apply_to_launch(tier: Tier, launch: &mut LaunchOptions) {
    launch.graphics_preset = tier.id().to_owned();
    launch.console = tier.console().to_owned();
    launch.resolution = tier.resolution().to_owned();
    launch.rt = "hardware".to_owned();
    launch.async_compute = true;
    launch.allow_tearing = true;
    launch.vsync = false;
    // Keep the title's five recording threads on low-power CPUs. Leave
    // shader worker sizing to the runtime's CPU and available RAM checks.
    launch.subrender_workers = if tier.handheld() { 5 } else { 8 };
    if tier.handheld() {
        launch.pipeline_workers = launch.pipeline_workers.map(|workers| workers.min(8));
    }
    // The full creation list can exceed 100k PSOs. Keep compute and previously
    // drawn pipelines in the startup queue and compile other graphics on demand.
    launch.lazy_pipelines = true;
    launch.prepare_mode = "fast".into();
    launch.ultrawide = false;
    launch.weather_fix = false;
    launch.stream_budget = None;
    launch.card_budget = None;
    launch.kept_mips_mb = None;
    launch.mip_bias = None;
    launch.dstorage_cache_gb = None;
    launch.dlss_preset = DEFAULT.to_owned();
    launch.dlss_int8 = "off".to_owned();
    launch.use_mfg_unlocker = false;
}

/// Only graphics settings belong to a hardware tier. Keep stick curves,
/// button layout, the camera, display calibration and HUD preferences.
pub fn enforced_settings(tier: Tier) -> Values {
    let mut values = Values::new();
    for def in SETTINGS.iter().filter(|d| !d.at_launch() && !d.ini_only()) {
        if settings::personal_option(def) {
            continue;
        }
        values.insert(def.key.to_owned(), DEFAULT.to_owned());
    }
    values.insert("frame_rate".into(), tier.frame_rate().into());
    if tier.native() {
        // Use the title's 1/1 ratio. Series S rejects native rendering, and
        // the FSR path rounds a 1080-line surface down to a 16-line grid.
        values.insert("upscaler".into(), "off".into());
        values.insert("scaling_mode".into(), "1/1".into());
        values.insert("taa".into(), "1".into());
    } else {
        values.insert("upscaler".into(), "fsr".into());
    }
    values.insert("upscaler_mode".into(), tier.upscaler_mode().into());
    values.insert("frame_generation".into(), tier.frame_generation().into());
    // Auto: XeSS where its files are (`process::xess_generates`), else FSR.
    values.insert("frame_generator".into(), DEFAULT.into());
    values.insert("anti_lag".into(), "off".into());
    values.insert("reflex".into(), "off".into());
    values.insert("texture_detail".into(), tier.texture_detail().into());
    if tier.handheld() {
        let (draw, density) = if tier.frame_rate() == "45" {
            ("50%", "40%")
        } else {
            ("40%", "25%")
        };
        values.insert("draw_scale".into(), draw.into());
        values.insert("crowd_density".into(), density.into());
        values.insert("traffic_density".into(), density.into());
        if !tier.native() {
            values.insert("fsr_version".into(), "3.1".into());
        }
        values.insert("neural_rendering".into(), "off".into());
        values.insert("ray_reconstruction".into(), "off".into());
    }
    values
}

/// A Linux launch pin owns its setting without modifying the saved INI.
pub fn tier_changes(config: &Config, tier: Tier) -> Values {
    let mut changes = enforced_settings(tier);
    if tier.handheld() {
        let launch = &config.launch;
        let mode = launch.boreal_scaler.as_str();
        if mode == "taa" {
            changes.insert("upscaler".into(), "off".into());
            changes.insert("scaling_mode".into(), "1/1".into());
            changes.insert("taa".into(), "1".into());
            changes.insert("upscaler_mode".into(), DEFAULT.into());
            changes.insert("fsr_version".into(), DEFAULT.into());
        } else if !mode.is_empty() {
            changes.insert("upscaler".into(), "fsr".into());
            changes.insert("upscaler_mode".into(), mode.into());
            changes.insert("scaling_mode".into(), DEFAULT.into());
            changes.insert("taa".into(), DEFAULT.into());
            changes.insert("upscaler_sharpener".into(), "rcas".into());
            changes.insert("upscaler_sharpening".into(), "0.2".into());
            let version = launch.boreal_fsr.as_str();
            changes.insert("fsr_version".into(), if version.is_empty() { DEFAULT } else { version }.into());
        }
        if !launch.boreal_population.is_empty() {
            for key in ["crowd_density", "traffic_density"] {
                changes.insert(key.into(), launch.boreal_population.clone());
            }
        }
        if !launch.boreal_distance.is_empty() {
            changes.insert("draw_scale".into(), launch.boreal_distance.clone());
        }
        if !launch.boreal_textures.is_empty() {
            changes.insert("texture_detail".into(), launch.boreal_textures.clone());
        }
    }
    #[cfg(target_os = "linux")]
    let changes = {
        let mut changes = changes;
        changes.retain(|key, _| !config.linux.pins.contains_key(key));
        changes
    };
    changes
}

/// The highest tier `hw` unlocks.
pub fn max_tier(hw: &Hardware) -> Tier {
    Tier::from_id(&hw.rdna.max_preset).unwrap_or(Tier::Low)
}

/// Unless Override is on, holds the launch options and settings.ini to the
/// selected tier (clamped to what `hw` unlocks), saving what changed.
pub fn enforce(base: &Path, config: &mut Config, hw: &Hardware) {
    if config.launch.graphics_override {
        return;
    }
    let tier = selected_tier(&config.launch.graphics_preset, hw, false);
    let before = config.clone();
    apply_to_launch(tier, &mut config.launch);
    if *config != before {
        let _ = config.save(base);
    }
    if let Ok(dir) = config::data_dir(&config.paths.data_dir) {
        let _ = settings::save(&dir, &tier_changes(config, tier));
    }
}

/// Selects `preset`, or turns Override on or off. With Override on and
/// `apply_values` off the player's current values stay.
pub fn apply(
    base: &Path,
    mut config: Config,
    hw: &Hardware,
    preset: &str,
    override_enabled: bool,
    apply_values: bool,
) -> Result<(Config, Values)> {
    let tier = selected_tier(preset, hw, override_enabled);
    config.launch.graphics_override = override_enabled;
    config.launch.graphics_preset = tier.id().to_owned();
    let write = !override_enabled || apply_values;
    if write {
        apply_to_launch(tier, &mut config.launch);
    }
    config.save(base)?;
    let values = match config::data_dir(&config.paths.data_dir) {
        Ok(dir) if write => settings::save(&dir, &tier_changes(&config, tier))?,
        Ok(dir) => settings::load(&dir)?,
        Err(_) => tier_changes(&config, tier),
    };
    Ok((config, values))
}

/// Parses an AMD Adrenalin version string such as `"26.11.2"` or `"26.11.2.1"` into `(major, minor, patch)`.
pub fn parse_amd_driver_version(raw: &str) -> Option<(u32, u32, u32)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let mut nums = trimmed.split('.').map(|part| {
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
        digits.parse::<u32>().ok()
    });
    let major = nums.next()??;
    let minor = nums.next()??;
    let patch = nums.next().flatten().unwrap_or(0);
    Some((major, minor, patch))
}

pub fn amd_driver_meets_minimum(raw: &str) -> bool {
    parse_amd_driver_version(raw).is_some_and(|ver| ver >= MIN_AMD_DRIVER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protected_population_preserves_image_settings_on_all_portable_tiers() {
        let mut cfg = Config::default();
        for tier in Tier::ALL.into_iter().filter(|tier| tier.handheld()) {
            apply_to_launch(tier, &mut cfg.launch);
            cfg.launch.boreal_population.clear();
            cfg.launch.boreal_fsr = "4".into();
            cfg.launch.boreal_scaler = "quality".into();
            cfg.launch.boreal_textures = "full".into();
            cfg.launch.boreal_distance = "100%".into();
            let original = tier_changes(&cfg, tier);
            for base in ["50%", "75%"] {
                cfg.launch.boreal_population = base.into();
                cfg.validate().unwrap();
                let mut expected = original.clone();
                expected.insert("traffic_density".into(), base.into());
                expected.insert("crowd_density".into(), base.into());
                let changes = tier_changes(&cfg, tier);
                assert_eq!(changes, expected);
                let dir = tempfile::tempdir().unwrap();
                settings::save(dir.path(), &changes).unwrap();
                let saved = settings::load(dir.path()).unwrap();
                assert_eq!(saved["traffic_density"], base);
                assert_eq!(saved["crowd_density"], base);
                assert_eq!(changes["frame_generation"], "off");
                assert_eq!(cfg.launch.console, "series-x");
            }
        }
        cfg.launch.boreal_population = "130%".into();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn portable_image_settings_cover_both_caps_and_reset_native_fields() {
        let mut cfg = Config::default();
        for tier in Tier::ALL.into_iter().filter(|t| t.handheld()) {
            for mode in ["native", "ultra quality", "quality", "balanced", "taa"] {
                for version in ["", "3.1", "4"] {
                    cfg.launch.boreal_scaler = mode.into();
                    cfg.launch.boreal_fsr = version.into();
                    cfg.launch.boreal_textures = "1 level down".into();
                    apply_to_launch(tier, &mut cfg.launch);
                    let changes = tier_changes(&cfg, tier);
                    assert_eq!(cfg.launch.console, "series-x");
                    assert_eq!(changes["frame_generation"], "off");
                    assert_eq!(changes["texture_detail"], "1 level down");
                    if mode == "taa" {
                        assert_eq!(changes["upscaler"], "off");
                        assert_eq!(changes["scaling_mode"], "1/1");
                        assert_eq!(changes["fsr_version"], DEFAULT);
                    } else {
                        assert_eq!(changes["upscaler"], "fsr");
                        assert_eq!(changes["scaling_mode"], DEFAULT);
                        assert_eq!(changes["upscaler_mode"], mode);
                        assert_eq!(changes["fsr_version"], if version.is_empty() { DEFAULT } else { version });
                    }
                }
            }
        }
        assert_eq!(tier_changes(&cfg, Tier::High), enforced_settings(Tier::High));
    }

    #[test]
    fn recommendations_follow_adapter_and_panel() {
        let amd = Some(0x1002);
        for name in ["AMD Radeon(TM) 8060S Graphics", "Radeon 8060s"] {
            assert_eq!(apu_default(amd, Some(name)), Some(Tier::Native1080p45));
        }
        assert_eq!(apu_default(amd, Some("Radeon RX 7900 XTX")), None);
        assert_eq!(apu_default(amd, Some("Radeon 8060SX")), None);
        assert_eq!(apu_default(Some(0x10de), Some("Radeon 8060S")), None);
        assert_eq!(apu_default(amd, None), None);
        assert_eq!(
            apu_default(amd, Some("AMD Radeon 780M")),
            Some(Tier::Handheld45)
        );
        assert_eq!(
            panel_default(Tier::Native1080p45, Some(1920), Some(1200)),
            Tier::Native1200p45
        );
        assert_eq!(
            panel_default(Tier::Native1080p45, Some(1920), Some(1080)),
            Tier::Native1080p45
        );
        assert_eq!(
            panel_default(Tier::Native1080p45, Some(1280), Some(800)),
            Tier::Handheld45
        );
    }

    #[test]
    fn detailed_presets_keep_scene_controls_and_fg_independent() {
        let mut cfg = Config::default();
        for tier in Tier::ALL.into_iter().filter(|t| t.native()) {
            apply_to_launch(tier, &mut cfg.launch);
            cfg.launch.boreal_scaler = "native".into();
            cfg.launch.boreal_textures = "full".into();
            cfg.launch.boreal_fsr = "4".into();
            for distance in ["100%", "150%"] {
                cfg.launch.boreal_distance = distance.into();
                cfg.validate().unwrap();
                let changes = tier_changes(&cfg, tier);
                assert_eq!(changes["draw_scale"], distance);
                assert_eq!(changes["upscaler_mode"], "native");
                assert_eq!(changes["fsr_version"], "4");
                assert_eq!(changes["frame_generation"], "off");
                assert_eq!(changes["texture_detail"], "full");
                assert_eq!(changes["traffic_density"], if tier.frame_rate() == "45" { "40%" } else { "25%" });
                let dir = tempfile::tempdir().unwrap();
                settings::save(dir.path(), &changes).unwrap();
                let saved = settings::load(dir.path()).unwrap();
                assert_eq!(saved["draw_scale"], distance);
                assert_eq!(saved["texture_detail"], "full");
            }
        }
        cfg.launch.boreal_distance = "999%".into();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn native_caps_use_the_title_ratio_and_clear_stale_upscaling() {
        for (w, h) in [(1920,1080), (1920,1200), (2560,1440), (2560,1600), (3840,2160), (3840,2400)] {
            for fps in ["45", "50", "60"] {
                let id = format!("native-{h}p-{fps}");
                let tier = resolve_tier(&id, Tier::Low, false);
                let mut launch = LaunchOptions::default();
                launch.pipeline_workers = Some(24);
                launch.ultrawide = true;
                apply_to_launch(tier, &mut launch);
                assert!(tier.native() && tier.handheld());
                assert_eq!(launch.graphics_preset, id);
                assert_eq!(launch.resolution, format!("{w}x{h}"));
                assert_eq!(launch.console, "series-x");
                assert_eq!(launch.pipeline_workers, Some(8));
                assert!(!launch.ultrawide && !launch.use_mfg_unlocker);
                let dir = tempfile::tempdir().unwrap();
                let mut stale = enforced_settings(Tier::Medium);
                stale.insert("scaling_mode".into(), "1/2".into());
                stale.insert("taa".into(), "0".into());
                stale.insert("first_person".into(), "on".into());
                settings::save(dir.path(), &stale).unwrap();
                settings::save(dir.path(), &enforced_settings(tier)).unwrap();
                let values = settings::load(dir.path()).unwrap();
                for (key, value) in [
                    ("frame_rate", fps),
                    ("draw_scale", if fps == "45" { "50%" } else { "40%" }),
                    ("traffic_density", if fps == "45" { "40%" } else { "25%" }),
                    ("crowd_density", if fps == "45" { "40%" } else { "25%" }),
                    ("upscaler", "off"),
                    ("scaling_mode", "1/1"),
                    ("taa", "1"),
                    ("frame_generation", "off"),
                    ("first_person", "on"),
                    ("neural_rendering", "off"),
                    ("ray_reconstruction", "off"),
                ] {
                    assert_eq!(values[key], value, "{id} {key}");
                }
                assert!(!values.contains_key("upscaler_mode"));
                let restored =
                    settings::save(dir.path(), &enforced_settings(Tier::Handheld45)).unwrap();
                assert_eq!(restored["upscaler"], "fsr");
                assert!(!restored.contains_key("scaling_mode"));
            }
        }
    }

    #[test]
    fn handheld_caps_survive_low_memory_and_round_trip_through_the_title_settings() {
        for (id, cap, mode, draw, density) in [
            ("handheld-45", "45", "balanced", "50%", "40%"),
            ("handheld-50", "50", "performance", "40%", "25%"),
            ("handheld-60", "60", "performance", "40%", "25%"),
        ] {
            let tier = resolve_tier(id, max_unlocked_tier(0.0, 0.0), false);
            let mut launch = LaunchOptions::default();
            apply_to_launch(tier, &mut launch);
            assert_eq!(launch.graphics_preset, id);
            assert_eq!(launch.resolution, "1280x720");
            assert_eq!(launch.console, "series-x");
            assert_eq!(launch.subrender_workers, 5);
            assert!(launch.lazy_pipelines && !launch.use_mfg_unlocker);
            assert_eq!(launch.prepare_mode, "fast");
            let dir = tempfile::tempdir().unwrap();
            let personal = Values::from([
                ("swap_face_buttons".into(), "on".into()),
                ("first_person".into(), "on".into()),
                ("panel_scale".into(), "75%".into()),
            ]);
            settings::save(dir.path(), &personal).unwrap();
            let actual = settings::save(dir.path(), &enforced_settings(tier)).unwrap();
            for (key, value) in personal {
                assert_eq!(actual[&key], value);
            }
            for (key, value) in [
                ("frame_rate", cap),
                ("upscaler", "fsr"),
                ("upscaler_mode", mode),
                ("fsr_version", "3.1"),
                ("frame_generation", "off"),
                ("draw_scale", draw),
                ("crowd_density", density),
                ("traffic_density", density),
                ("texture_detail", "2 levels down"),
                ("neural_rendering", "off"),
            ] {
                assert_eq!(actual[key], value, "{id} {key}");
            }
            apply_to_launch(Tier::Medium, &mut launch);
            assert_eq!(launch.subrender_workers, 8);
            let restored = settings::save(dir.path(), &enforced_settings(Tier::Medium)).unwrap();
            assert_eq!(restored["frame_generation"], "2x");
            assert_eq!(restored["frame_rate"], "60");
            assert!(!restored.contains_key("draw_scale"));
        }
    }

    #[test]
    fn tier_thresholds_match_real_hardware_reports() {
        // 24 GB RX 7900 XTX + 32 GB RAM (reports ~30.88 GiB)
        assert_eq!(max_unlocked_tier(23.9, 30.88), Tier::Ultra);
        // 16 GB card + 32 GB RAM
        assert_eq!(max_unlocked_tier(15.9, 31.5), Tier::Ultra);
        // 16 GB card + 16 GB RAM -> cannot unlock Ultra, unlocks High
        assert_eq!(max_unlocked_tier(15.9, 15.8), Tier::High);
        // 12 GB card + 16 GB RAM -> High
        assert_eq!(max_unlocked_tier(11.9, 15.8), Tier::High);
        // 8 GB card + 16 GB RAM -> Medium
        assert_eq!(max_unlocked_tier(7.9, 15.8), Tier::Medium);
        // 8 GB card + 8 GB RAM -> Low
        assert_eq!(max_unlocked_tier(7.9, 7.8), Tier::Low);
        // 6 GB card + 32 GB RAM -> Low
        assert_eq!(max_unlocked_tier(5.9, 31.5), Tier::Low);
    }

    #[test]
    fn resolve_tier_clamps_without_override_and_allows_with_override() {
        assert_eq!(resolve_tier("ultra", Tier::Medium, false), Tier::Medium);
        assert_eq!(resolve_tier("low", Tier::Medium, false), Tier::Low);
        assert_eq!(resolve_tier("ultra", Tier::Medium, true), Tier::Ultra);
        assert_eq!(resolve_tier("", Tier::High, false), Tier::High);
    }

    #[test]
    fn amd_driver_version_comparison() {
        assert_eq!(parse_amd_driver_version("26.11.2"), Some((26, 11, 2)));
        assert_eq!(parse_amd_driver_version("26.11"), Some((26, 11, 0)));
        assert!(amd_driver_meets_minimum("26.11.2"));
        assert!(amd_driver_meets_minimum("26.12.1"));
        assert!(amd_driver_meets_minimum("27.1.1"));
        assert!(!amd_driver_meets_minimum("26.11.1"));
        assert!(!amd_driver_meets_minimum("26.10.2"));
        assert!(!amd_driver_meets_minimum("25.12.1"));
        assert!(!amd_driver_meets_minimum(""));
    }

    #[test]
    fn enforced_settings_match_baseline_for_ultra() {
        let vals = enforced_settings(Tier::Ultra);
        assert_eq!(vals.get("frame_rate").map(String::as_str), Some("60"));
        assert_eq!(vals.get("upscaler").map(String::as_str), Some("fsr"));
        assert_eq!(
            vals.get("upscaler_mode").map(String::as_str),
            Some("quality")
        );
        assert_eq!(vals.get("frame_generation").map(String::as_str), Some("2x"));
        assert_eq!(
            vals.get("frame_generator").map(String::as_str),
            Some(DEFAULT)
        );
        assert_eq!(vals.get("anti_lag").map(String::as_str), Some("off"));
        assert_eq!(vals.get("reflex").map(String::as_str), Some("off"));
        assert_eq!(
            vals.get("texture_detail").map(String::as_str),
            Some("default")
        );
    }
}
