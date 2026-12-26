//! One language for F10, F9 and the GPU's notices. Set before the first
//! menu is built. Rendering threads never need to query Windows or the environment.
use std::sync::atomic::{AtomicU8, Ordering};

pub mod es;
pub mod es_settings;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Language {
    English,
    Spanish,
    Chinese,
}

impl Language {
    pub fn from_tag(tag: &str) -> Self {
        let code = tag.trim().split(['-', '_']).next().unwrap_or("");
        if code.eq_ignore_ascii_case("es") {
            Self::Spanish
        } else if code.eq_ignore_ascii_case("zh") {
            Self::Chinese
        } else {
            Self::English
        }
    }
}

static LANGUAGE: AtomicU8 = AtomicU8::new(Language::English as u8);

pub fn set_language(lang: Language) {
    LANGUAGE.store(lang as u8, Ordering::Relaxed);
}

pub fn current() -> Language {
    #[cfg(test)]
    if let Some(lang) = TEST.get() {
        return lang;
    }
    match LANGUAGE.load(Ordering::Relaxed) {
        x if x == Language::Spanish as u8 => Language::Spanish,
        x if x == Language::Chinese as u8 => Language::Chinese,
        _ => Language::English,
    }
}

pub fn spanish() -> bool {
    current() == Language::Spanish
}
pub fn chinese() -> bool {
    current() == Language::Chinese
}

#[cfg(test)]
thread_local! {
    static TEST: std::cell::Cell<Option<Language>> = const { std::cell::Cell::new(None) };
}

pub fn tr(en: &'static str) -> &'static str {
    match current() {
        Language::Spanish => es::ui(en).unwrap_or(en),
        Language::Chinese => zh(en).unwrap_or(en),
        Language::English => en,
    }
}

/// Produce only the selected message, including on the per-frame path.
pub fn pick(en: impl FnOnce() -> String, zh: impl FnOnce() -> String, es: impl FnOnce() -> String) -> String {
    match current() {
        Language::English => en(),
        Language::Chinese => zh(),
        Language::Spanish => es(),
    }
}

/// Every fixed string of the overlays that has a Chinese text.
pub fn zh(en: &str) -> Option<&'static str> {
    Some(match en {
        "Jump to group" => "跳转到分组",
        // F9.
        "real FPS" => "实际帧率",
        "Frame gen" => "帧生成",
        "1% low" => "1% 低帧",
        "1% low " => "1% 低帧 ",
        "0.1% low" => "0.1% 低帧",
        "Longest, last minute" => "最长 (近一分钟)",
        "VRAM" => "显存",
        "Real frame time" => "实际帧时间",
        "Frame time" => "帧时间",
        "GPU" => "GPU",
        "CPU" => "CPU",
        "Whole PC" => "整机",
        "Busiest thread" => "最忙线程",
        "RAM" => "内存",
        "Copied per frame" => "每帧复制",
        "Windows budget" => "Windows 预算",
        "Shared memory" => "共享显存",
        "Reflex Frame Warp" => "Reflex 帧扭曲",
        "Input age" => "输入延迟",
        "Warp GPU time" => "扭曲 GPU 耗时",
        "Pipelines" => "管线",
        "In progress" => "进行中",
        // Memory pools.
        "Streamed" => "流式纹理",
        "Textures" => "纹理",
        "Geometry" => "几何",
        "Ray tracing" => "光线追踪",
        "Copies" => "副本",
        "Bindings" => "绑定",
        "Frame generation" => "帧生成",
        "Sharpening" => "锐化",
        "Ray Reconstruction" => "光线重建",
        "Upload" => "上传",
        "Readback" => "回读",
        "Other" => "其他",
        // Frame Warp states.
        "Ready" => "就绪",
        "Calibrating" => "校准中",
        "Missing Frame Warp library" => "缺少帧扭曲库",
        // The advisor.
        "VRAM is full" => "显存已满",
        "Low Windows commit headroom" => "Windows 可提交内存不足",
        "Shared GPU memory is low" => "共享显存不足",
        "Check the Windows page file" => "检查 Windows 分页文件",
        "Close background apps" => "关闭后台程序",
        "Preparing shaders" => "着色器编译中",
        "Stutters should ease when this finishes" => "完成后卡顿会减轻",
        "Raise the frame rate limit in F10" => "可在 F10 提高帧率上限",
        "F10 has no higher frame rate limit" => "F10 已无更高的帧率上限",
        "GPU is the limit" => "瓶颈: GPU",
        "CPU is the limit" => "瓶颈: CPU",
        "Turn off Neural Rendering or lower the upscaling mode" => "关闭神经渲染或降低超分模式",
        "Turn on frame generation or lower the upscaling mode" => "开启帧生成或降低超分模式",
        "Turn on upscaling" => "开启超分辨率",
        "Lower the upscaling mode" => "降低超分模式",
        "Close background apps. Lower graphics won't help" => "关闭后台程序；降低画质无济于事",
        "Turn on upscaling, then frame generation" => "先开启超分辨率，再开启帧生成",
        "Turn on frame generation. Lower graphics won't help" => "开启帧生成；降低画质无济于事",
        "Turn off Neural Rendering or lower the texture quality" => "关闭神经渲染或降低纹理质量",
        "Turn off Ray Reconstruction or lower the texture quality" => "关闭光线重建或降低纹理质量",
        "Turn on upscaling or lower the texture quality" => "开启超分辨率或降低纹理质量",
        "Lower the texture quality or upscaling mode" => "降低纹理质量或超分模式",
        "VRAM nearly full" => "显存即将用尽",
        "FPS drops, stutters and blurry textures are likely." => "可能出现掉帧、卡顿和纹理模糊。",
        "Check Memory > Committed in Task Manager and the Windows page file." => {
            "查看任务管理器的已提交内存和 Windows 分页文件。"
        }
        "The game may stutter or crash. Close background apps." => "游戏可能卡顿或崩溃。请关闭后台程序。",
        "The game may stutter or show objects late until the shaders are ready." => {
            "着色器就绪前，游戏可能卡顿或物体显示延迟。"
        }
        "Settings" => "设置",
        "Dismiss" => "关闭提示",
        "Performance alerts dismissed until you restart the game." => "性能提示已关闭，重启游戏前不再显示。",
        // The pipelines' progress.
        "Compiling pipelines" => "正在编译管线",
        // F10's own words.
        "Close" => "关闭",
        "VRAM in use" => "显存占用",
        "Reset to default" => "恢复默认",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_matched_by_language_not_region_or_prefix() {
        for tag in ["es", "es-MX", "es-419", "ES_es", " es-VE "] {
            assert_eq!(Language::from_tag(tag), Language::Spanish);
        }
        for tag in ["zh", "zh-TW", "zh-Hans"] {
            assert_eq!(Language::from_tag(tag), Language::Chinese);
        }
        for tag in ["", "en-US", "fr", "esperanto", "中"] {
            assert_eq!(Language::from_tag(tag), Language::English);
        }
    }

    #[test]
    fn all_panels_draw_and_english_stays_the_default() {
        use crate::perf::{Cpu, FrameGeneration, Full, Lows, PerfView, Pipelines};
        use crate::{Pool, Theme, Vram};
        assert_eq!(tr("VRAM"), "VRAM");
        let view = PerfView {
            fps: Some(60.0),
            frame_ms: Some(16.7),
            frames_ms: vec![16.7; 120],
            frame_generation: Some(FrameGeneration { backend: String::new(), ratio: 2.0, fps: 120.0 }),
            render: Some(([1280, 720], [1920, 1080])),
            lows: Some(Lows { one_percent_ms: 20.0, tenth_percent_ms: 25.0, longest_ms: 40.0 }),
            full: Some(Box::new(Full {
                cpu: Some(Cpu { own: 40.0, pc: 60.0, busiest_thread: Some(90.0) }),
                vram: Some(Vram {
                    used: 6 << 30,
                    target: Some(7 << 30),
                    budget: 8 << 30,
                    pools: vec![Pool { name: tr("Textures").into(), bytes: 2 << 30 }],
                }),
                pipelines: Pipelines { ready: 10, making: 1, queued: 2 },
                ..Full::default()
            })),
            ..PerfView::default()
        };
        let english = view.draw(&Theme::EMBER, 1.0);
        TEST.set(Some(Language::Chinese));
        assert_eq!(tr("VRAM"), "显存");
        let chinese = view.draw(&Theme::EMBER, 1.0);
        TEST.set(Some(Language::Spanish));
        assert_eq!(tr("Close"), "Cerrar");
        let spanish = view.draw(&Theme::EMBER, 1.0);
        assert!(spanish.width > 0 && spanish.height > 0);
        TEST.set(None);
        assert_eq!((english.width, english.height), (chinese.width, chinese.height));
    }
}
