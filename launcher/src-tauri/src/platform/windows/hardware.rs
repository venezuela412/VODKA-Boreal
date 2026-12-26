use crate::hardware::{AdditionalAdapter, Hardware, architecture};
#[cfg(test)]
#[path = "../linux/hardware.rs"]
mod linux_tests;

pub(super) struct Adapter {
    pub(super) luid: windows::Win32::Foundation::LUID,
    pub gpu: String,
    pub vendor: u32,
    pub vram: usize,
    pub local_budget: Option<u64>,
    pub umd: Option<u64>,
}

// Keep setup, launch and diagnostics in the same DXGI preference order.
pub(super) fn adapters() -> Vec<Adapter> {
    use windows::{
        Win32::Graphics::Dxgi::{
            CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
            DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO, IDXGIAdapter3,
            IDXGIAdapter1, IDXGIDevice, IDXGIFactory1, IDXGIFactory6,
        },
        core::Interface,
    };

    // SAFETY: DXGI owns the adapter handles and fills the descriptor and UMD version.
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else {
            return Vec::new();
        };
        let preferred = factory.cast::<IDXGIFactory6>().ok();
        (0..)
            .map_while(|index| {
                match &preferred {
                    Some(f) => f.EnumAdapterByGpuPreference::<IDXGIAdapter1>(
                        index,
                        DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
                    ),
                    None => factory.EnumAdapters1(index),
                }
                .ok()
            })
            .filter_map(|device| {
                let desc = device.GetDesc1().ok()?;
                if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0
                    || (desc.DedicatedVideoMemory == 0
                        && !matches!(desc.VendorId, 0x10de | 0x1002 | 0x8086))
                {
                    return None;
                }
                // Never borrow another card's version when this query fails.
                let umd = device
                    .CheckInterfaceSupport(&IDXGIDevice::IID)
                    .ok()
                    .filter(|v| *v > 0)
                    .map(|v| v as u64);
                // Ask the same adapter used for launch. An unavailable or zero
                // budget is unknown, never a reason to sum all GPU reservations.
                let local_budget = device.cast::<IDXGIAdapter3>().ok().and_then(|gpu| {
                    let mut memory = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                    gpu.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut memory).ok()?;
                    (memory.Budget > 0).then_some(memory.Budget)
                });
                Some(Adapter {
                    local_budget,
                    luid: desc.AdapterLuid,
                    gpu: String::from_utf16_lossy(&desc.Description)
                        .trim_end_matches('\0')
                        .to_owned(),
                    vendor: desc.VendorId,
                    vram: desc.DedicatedVideoMemory,
                    umd,
                })
            })
            .collect()
    }
}

pub(crate) fn primary_display() -> Option<(u32, u32)> {
    display_mode().map(|(width, height, _)| (width, height))
}

fn display_mode() -> Option<(u32, u32, Option<u32>)> {
    use windows::Win32::Graphics::Gdi::{DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW};
    let mut mode = DEVMODEW {
        dmSize: std::mem::size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    // SAFETY: the primary display writes its physical pixels to the sized structure.
    let ok = unsafe { EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut mode) };
    (ok.as_bool() && mode.dmPelsWidth > 0 && mode.dmPelsHeight > 0)
        .then_some((mode.dmPelsWidth, mode.dmPelsHeight, (mode.dmDisplayFrequency > 1).then_some(mode.dmDisplayFrequency)))
}

pub fn detect() -> Hardware {
    use windows::{
        Wdk::System::SystemServices::RtlGetVersion,
        Win32::System::SystemInformation::OSVERSIONINFOW,
    };
    let mut version = OSVERSIONINFOW {
        dwOSVersionInfoSize: std::mem::size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    // SAFETY: ntdll fills the sized version structure.
    let os = if unsafe { RtlGetVersion(&mut version) }.is_ok() {
        let name = if version.dwBuildNumber >= 22000 {
            "Windows 11"
        } else {
            "Windows"
        };
        format!(
            "{name} · {}.{}.{}",
            version.dwMajorVersion, version.dwMinorVersion, version.dwBuildNumber
        )
    } else {
        "Windows".into()
    };
    let mut hw = describe(adapters(), os);
    if let Some((width, height, hz)) = display_mode() {
        hw.display_width = Some(width);
        hw.display_height = Some(height);
        hw.rdna.display_hz = hz;
    }
    if let Some(tier) = hw
        .rdna
        .default_preset
        .as_deref()
        .and_then(crate::presets::Tier::from_id)
    {
        hw.rdna.default_preset = Some(
            crate::presets::panel_default(tier, hw.display_width, hw.display_height)
                .id()
                .to_owned(),
        );
    }
    hw
}

fn describe(adapters: Vec<Adapter>, os: String) -> Hardware {
    let mut cards = adapters.into_iter();
    let primary = cards.next();
    let (driver, driver_version) = primary.as_ref().map(driver_versions).unwrap_or_default();
    let additional_adapters = cards
        .map(|card| AdditionalAdapter {
            driver_version: driver_versions(&card).1,
            gpu: card.gpu,
            vram_bytes: card.vram,
        })
        .collect();
    let vendor_id = primary.as_ref().map(|card| card.vendor);
    let vram_bytes = primary.as_ref().map(|card| card.vram);
    let mut rdna = crate::hardware::RdnaFacts::detect(
        vendor_id,
        primary.as_ref().map(|card| card.gpu.as_str()),
        vram_bytes,
    );
    rdna.local_budget_bytes = primary.as_ref().and_then(|card| card.local_budget);
    Hardware {
        rdna,
        driver,
        driver_version,
        additional_adapters,
        arch: architecture(primary.as_ref().map(|card| card.gpu.as_str())),
        vendor_id: primary.as_ref().map(|card| card.vendor),
        vram_bytes: primary.as_ref().map(|card| card.vram),
        gpu: primary.map(|card| card.gpu),
        display_width: None,
        display_height: None,
        logical_cores: std::thread::available_parallelism().map_or(1, usize::from),
        os,
    }
}

// Preserve the legacy driver label alongside the full version for triage.
fn driver_versions(card: &Adapter) -> (Option<String>, Option<String>) {
    let Some(version) = card.umd.filter(|v| *v != 0) else {
        return (None, None);
    };
    let [a, b, c, d] = [48, 32, 16, 0].map(|shift| (version >> shift) & 0xffffu64);
    let raw = format!("{a}.{b}.{c}.{d}");
    if card.vendor == 0x10de
        && let Some((major, minor)) = super::checks::nvidia_version(version)
    {
        let label = format!("{major}.{minor:02}");
        return (Some(label.clone()), Some(format!("{raw} (NVIDIA {label})")));
    }
    (Some(format!("UMD {raw}")), Some(raw))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(vendor: u32, umd: Option<u64>) -> Adapter {
        Adapter {
            luid: Default::default(),
            gpu: format!("GPU {vendor:x}"),
            vendor,
            vram: 8 << 30,
            local_budget: None,
            umd,
        }
    }

    #[test]
    fn nvidia_keeps_the_umd_and_pads_the_release_number() {
        for (c, d, expected) in [
            (15, 7242, "572.42"),
            (15, 7205, "572.05"),
            (16, 7, "600.07"),
            (16, 0, "600.00"),
        ] {
            let umd = (32u64 << 48) | (c << 16) | d;
            let (label, full) = driver_versions(&card(0x10de, Some(umd)));
            assert_eq!(label.as_deref(), Some(expected));
            assert_eq!(full.unwrap(), format!("32.0.{c}.{d} (NVIDIA {expected})"));
        }
    }

    #[test]
    fn other_vendors_and_nonstandard_nvidia_versions_keep_only_the_raw_version() {
        for (vendor, c, d) in [
            (0x1002, 21001, 9024),
            (0x8086, 101, 6559),
            (0xffff, 15, 7242),
            (0x10de, 15, 10000),
            (0x10de, 0, 42),
            (0x10de, 10, 0),
        ] {
            let umd = (32u64 << 48) | (1 << 32) | (c << 16) | d;
            let (label, full) = driver_versions(&card(vendor, Some(umd)));
            assert_eq!(full.unwrap(), format!("32.1.{c}.{d}"));
            assert_eq!(label.unwrap(), format!("UMD 32.1.{c}.{d}"));
        }
    }

    #[test]
    fn unavailable_versions_stay_with_their_own_adapter() {
        let hw = describe(
            vec![
                card(0x1002, None),
                card(0x10de, Some((32u64 << 48) | (15 << 16) | 7242)),
                card(0x8086, Some(0)),
            ],
            "Windows".into(),
        );
        assert_eq!(hw.vendor_id, Some(0x1002));
        assert_eq!(hw.gpu.as_deref(), Some("GPU 1002"));
        assert!(hw.driver.is_none() && hw.driver_version.is_none());
        assert_eq!(hw.additional_adapters.len(), 2);
        assert_eq!(hw.additional_adapters[0].gpu, "GPU 10de");
        assert_eq!(
            hw.additional_adapters[0].driver_version.as_deref(),
            Some("32.0.15.7242 (NVIDIA 572.42)")
        );
        assert!(hw.additional_adapters[1].driver_version.is_none());
        let empty = describe(vec![], "Windows".into());
        assert!(empty.gpu.is_none() && empty.driver_version.is_none());
    }
}

#[cfg(test)]
#[test]
fn boreal_budget_belongs_to_the_primary_adapter_only() {
    fn adapter(budget: Option<u64>) -> Adapter {
        Adapter { luid: Default::default(), gpu: "Test".into(), vendor: 0,
            vram: 8 << 30, local_budget: budget, umd: None }
    }
    for budget in [None, Some(6 << 30)] {
        let hw = describe(vec![adapter(budget), adapter(Some(16 << 30))], "Windows".into());
        assert_eq!(hw.rdna.local_budget_bytes, budget);
        assert_eq!(hw.vram_bytes, Some(8 << 30));
    }
}
