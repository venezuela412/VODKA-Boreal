//! Render every panel to its own PNG, with the same transparent corners the game leaves out.
//! Run `cargo run -p larp-overlay --example preview -- boreal 1.25 output`.
//! A theme may also be a full launcher theme string. The same scale applies to every view.

use larp_overlay::perf::{Cpu, FrameGeneration, FrameWarp, Full, Lows, Pipelines};
use larp_overlay::settings::{Control, Info, Row, Setting, Status, Tag};
use larp_overlay::{KeyHint, Limiter, Notice, PerfView, Picture, Pool, SettingsView, Theme, Vram};
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

const VERSION: &str = "1.0.0-pre.13";
const TABS: [&str; 5] = ["Graphics", "Display", "Controls", "Key bindings", "Advanced"];

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [theme, scale, folder] = args.as_slice() else {
        return Err("Usage: preview <theme> <scale> <output-folder>".into());
    };
    // `LARP_OVERLAY_LANG=zh` previews the Chinese panels (with `LARP_OVERLAY_FONT` off Windows).
    larp_overlay::lang::set_language(larp_overlay::lang::Language::from_tag(
        &std::env::var("LARP_OVERLAY_LANG").unwrap_or_default(),
    ));
    let theme = Theme::parse(&theme.to_string_lossy());
    let scale: f32 = scale.to_string_lossy().parse()?;
    if !scale.is_finite() || scale <= 0.0 {
        return Err("Scale must be finite and positive".into());
    }
    let folder = Path::new(folder);
    fs::create_dir_all(folder)?;
    let save = |name: &str, picture: Picture| png(&folder.join(format!("{name}.png")), &picture);

    if larp_overlay::lang::spanish() {
        save("f10-boreal", spanish_view(false).draw(&theme, scale))?;
        save("f10-advanced", spanish_view(true).draw(&theme, scale))?;
        return Ok(());
    }

    let warning = Notice::Warning {
        headline: "VRAM nearly full, 7.1 of 7.2 GB".into(),
        detail: "FPS drops, stutters and blurry textures are likely. \
                 Lower the texture quality or upscaling mode.".into(),
        keys: vec![hint(&["F10"], "Settings"), hint(&["F11"], "Dismiss")],
    };
    save("warning", warning.draw(&theme, scale, 1280.0))?;
    save("warning-narrow", warning.draw(&theme, scale, 400.0))?;
    save("limiter", Notice::Limiter(limiter()).draw(&theme, scale, 1280.0))?;
    let progress = Notice::Progress {
        headline: "Preparing shaders".into(),
        detail: None,
        done: Some((5_607, 18_204)),
        warning: None,
    };
    save("progress", progress.draw(&theme, scale, 1280.0))?;
    let checking = Notice::Progress {
        headline: "Checking the shader cache".into(),
        detail: None,
        done: None,
        warning: None,
    };
    save("progress-checking", checking.draw(&theme, scale, 1280.0))?;
    let compiling = Notice::Progress {
        headline: "Loading shaders from the cache".into(),
        detail: Some("Compiling missing shaders".into()),
        done: Some((17_992, 18_204)),
        warning: Some("Low on virtual memory, up to 2 workers".into()),
    };
    save("progress-warning", compiling.draw(&theme, scale, 1280.0))?;

    let mut perf = PerfView {
        version: VERSION.into(),
        fps: Some(62.0),
        frames_ms: frames(480, &[
            (68, &[41.7]), (222, &[32.4, 35.1, 38.5, 39.2, 38.0, 35.2, 32.0]), (368, &[36.6]),
        ]),
        frame_ms: Some(16.1),
        render: Some(([1280, 720], [1920, 1080])),
        lows: Some(Lows { one_percent_ms: 38.8, tenth_percent_ms: 41.7, longest_ms: 41.7 }),
        ..Default::default()
    };
    let mut full = full();
    let cluster = PerfView {
        frames_ms: frames(480, &[
            (0, &[37.2]), (138, &[33.2, 35.1, 38.0, 41.7, 41.7, 39.5, 36.5, 36.5, 34.2, 32.0]),
            (165, &[38.3]), (322, &[40.0]), (479, &[35.6]),
        ]),
        full: Some(Box::new(full.clone())),
        ..perf.clone()
    };
    save("f9-cluster", cluster.draw(&theme, scale))?;
    for (count, one_percent_ms) in [(480, 30.0), (960, 18.2)] {
        let dense = PerfView {
            fps: Some(count as f32 / 8.0), frame_ms: Some(8000.0 / count as f32),
            frames_ms: frames(count, &[(count / 24, &[41.7]), (count / 2, &[34.5]), (count * 9 / 10, &[37.2])]),
            lows: Some(Lows { one_percent_ms, tenth_percent_ms: 41.7, longest_ms: 41.7 }),
            full: Some(Box::new(full.clone())),
            ..perf.clone()
        };
        save(&format!("f9-dense-{count}"), dense.draw(&theme, scale))?;
    }
    for (suffix, ratio) in [("", 1.0), ("-2x", 2.0), ("-4x", 4.0)] {
        perf.frame_generation = (ratio > 1.0).then(|| FrameGeneration {
            backend: "DLSS".into(), ratio, fps: 62.0 * ratio,
        });
        perf.full = None;
        perf.limiter = None;
        save(&format!("f9-compact{suffix}"), perf.draw(&theme, scale))?;
        perf.limiter = Some(Limiter { tip: Some("Lower the upscaling mode or draw distance".into()), ..limiter() });
        perf.full = Some(Box::new(full.clone()));
        save(&format!("f9-full{suffix}"), perf.draw(&theme, scale))?;
    }
    perf.full = None;
    let fast = PerfView {
        fps: Some(312.0), frame_ms: Some(3.2), frames_ms: vec![3.2; 2048], lows: None, render: None,
        frame_generation: Some(FrameGeneration { backend: String::new(), ratio: 4.0, fps: 1248.0 }),
        version: perf.version.clone(), ..Default::default()
    };
    save("f9-compact-four-digits", fast.draw(&theme, scale))?;
    perf.limiter = Some(Limiter {
        headline: "VRAM nearly full".into(), figure: Some("7.1 of 7.2 GB".into()),
        tip: Some("Lower the texture quality or upscaling mode".into()), urgent: true,
    });
    save("f9-compact-4x-vram", perf.draw(&theme, scale))?;
    perf.frame_generation = Some(FrameGeneration { backend: "DLSS".into(), ratio: 2.0, fps: 124.0 });
    full.vram = Some(vram());
    perf.limiter = Some(Limiter { tip: Some("Lower the upscaling mode".into()), ..limiter() });
    full.cpu = Some(Cpu { own: 46.0, pc: 93.0, busiest_thread: Some(71.0) });
    full.copied_mb = Some(18.4);
    full.shared = Some((mb(480), mb(16_384)));
    full.frame_warp = Some(FrameWarp::Active { input_age_ms: 4.7, gpu_ms: 0.8, degrees: 1.2 });
    full.pipelines = Pipelines { ready: 18_204, making: 4, queued: 37 };
    perf.full = Some(Box::new(full));
    save("f9-everything", perf.draw(&theme, scale))?;

    for (tab, name) in TABS.iter().enumerate() {
        let file = format!("f10-{}", name.to_lowercase().replace(' ', "-"));
        save(&file, settings(tab).draw(&theme, scale))?;
    }
    // A handheld example with synthetic timings, no generated frames and no game assets.
    let mut handheld = settings(0);
    handheld.fps = Some(43.0);
    handheld.limiter = Some(Limiter { tip: Some("Lower the upscaling mode or draw distance".into()), ..limiter() });
    handheld.rows.splice(1..3, [
        setting("Upscaler", Control::Fixed("FSR".into())),
        step("Upscaler mode", "Ultra quality", 4, 6),
        step("FSR version", "FSR 4", 0, 2),
    ]);
    handheld.rows.retain(|row| !matches!(row, Row::Setting(s) if s.label.contains("Reflex") || s.label == "Ray Reconstruction"));
    handheld.selected = 3;
    handheld.info = Info {
        title: "FSR version".into(),
        about: "Which AMD FSR upscaler runs while FSR upscales: FSR 4 or FSR 3.1. By default FSR 4 on RX 9000 cards (RDNA 4), else FSR 3.1.".into(),
        notice: Some("Asked: FSR 4; running: FSR 4.1.2.".into()),
        facts: vec![("Default".into(), "Auto".into())],
        reset: true,
    };
    save("f10-boreal", handheld.draw(&theme, scale))?;
    let commit = Notice::Warning {
        headline: "Low Windows commit headroom, 1.4 GB left".into(),
        detail: "Check Memory > Committed in Task Manager and the Windows page file.".into(),
        keys: vec![hint(&["F10"], "Settings"), hint(&["F11"], "Dismiss")],
    };
    save("warning-commit", commit.draw(&theme, scale, 1280.0))?;
    save("f10-graphics-blocked", blocked_frame_generation().draw(&theme, scale))?;
    Ok(())
}

/// DLSS frame generation picked in a session that did not load it, with the
/// longest advice F10 gives.
fn blocked_frame_generation() -> SettingsView {
    let mut view = settings(0);
    let selected = view.rows.iter()
        .position(|row| matches!(row, Row::Setting(s) if s.label == "Frame generation")).unwrap();
    view.rows.insert(selected + 1, step("Frame generation type", "DLSS", 1, 4));
    for (row, value) in [(selected, "4x"), (selected + 1, "DLSS")] {
        let Row::Setting(setting) = &mut view.rows[row] else { unreachable!() };
        setting.control = Control::Stepper { value: value.into(), index: 1, count: 4 };
        setting.changed = true;
        setting.tag = Some(Tag { text: "Restart required".into(), warn: true });
    }
    view.selected = selected + 1;
    view.info = Info {
        title: "Frame generation type".into(),
        notice: Some("DLSS was not loaded when the game started. On RTX 20 and 30, turn on Unlock frame generation \
                      or DLSS INT8 in the launcher, then restart the game. To use frame generation now, pick FSR.".into()),
        about: "DLSS works on RTX 40 and 50. On RTX 20 and 30 it needs Unlock frame generation or DLSS INT8 in the \
                launcher. FSR and XeSS give 2x on NVIDIA and AMD GPUs. XeSS applies after a restart.".into(),
        facts: [("Applies", "After a restart"), ("Generating now", "Off"), ("Ready now", "FSR"), ("Default", "Auto (FSR)")]
            .map(|(name, value)| (name.into(), value.into())).into(),
        reset: true,
    };
    view.status = Some(Status { text: "Frame generation is not running.".into(), problem: true });
    view
}

fn hint(keys: &[&str], action: &str) -> KeyHint {
    KeyHint { keys: keys.iter().map(|key| key.to_string()).collect(), action: action.into() }
}

fn limiter() -> Limiter {
    Limiter {
        headline: "GPU is the limit".into(),
        figure: Some("97% busy".into()),
        tip: Some("Turn on frame generation or lower the upscaling mode".into()),
        urgent: false,
    }
}

fn mb(value: u64) -> u64 {
    value << 20
}

fn vram() -> Vram {
    let pools: Vec<_> = [
        ("Streamed", 2662), ("Textures", 1536), ("Geometry", 922),
        ("Ray tracing", 717), ("Copies", 410), ("Other", 307),
    ].into_iter().map(|(name, size)| Pool { name: name.into(), bytes: mb(size) }).collect();
    Vram { used: pools.iter().map(|p| p.bytes).sum(), target: Some(mb(7373)), budget: mb(8192), pools }
}

// Eight repeatable seconds of frame pacing, including the time spent in hitches.
fn frames(count: usize, spikes: &[(usize, &[f32])]) -> Vec<f32> {
    let mut frames: Vec<_> = (0..count).map(|i| {
        let t = i as f32;
        8000.0 / count as f32 + 0.8 * (t / 9.0).sin() + 1.1 * (t * 2.6).sin()
    }).collect();
    for &(start, values) in spikes {
        frames[start..start + values.len()].copy_from_slice(values);
    }
    let normal = frames.iter().filter(|&&ms| ms < 30.0).count();
    let correction = (8000.0 - frames.iter().sum::<f32>()) / normal as f32;
    for ms in &mut frames {
        if *ms < 30.0 {
            *ms += correction;
        }
    }
    frames
}

fn full() -> Full {
    let pools: Vec<_> = [
        ("Streamed", 2458), ("Textures", 1536), ("Ray tracing", 1126),
        ("Geometry", 717), ("Frame gen", 410), ("Other", 307),
    ].into_iter().map(|(name, size)| Pool { name: name.into(), bytes: mb(size) }).collect();
    Full {
        gpu_percent: Some(97.0),
        cpu: Some(Cpu { own: 46.0, pc: 52.0, busiest_thread: Some(71.0) }),
        ram: mb(11469),
        ram_total: mb(32768),
        vram: Some(Vram { used: pools.iter().map(|p| p.bytes).sum(), target: None, budget: mb(7373), pools }),
        pipelines: Pipelines { ready: 18_204, ..Default::default() },
        ..Default::default()
    }
}

fn group(title: &str) -> Row {
    Row::Heading { title: title.into(), note: None, major: false }
}

fn setting(label: &str, control: Control) -> Row {
    Row::Setting(Setting { label: label.into(), control, changed: false, tag: None })
}

fn step(label: &str, value: &str, index: usize, count: usize) -> Row {
    setting(label, Control::Stepper { value: value.into(), index, count })
}

fn slider(label: &str, value: &str, fraction: f32) -> Row {
    setting(label, Control::Slider { value: value.into(), fraction })
}

fn key(label: &str, text: &str) -> Row {
    setting(label, Control::Key { text: text.into(), listening: false })
}

fn settings(tab: usize) -> SettingsView {
    use Control::{Fixed, Switch};
    let (rows, about, applies, default) = match TABS[tab] {
        "Graphics" => (
            vec![
                group("Image quality"),
                step("Upscaling", "DLSS", 1, 4),
                step("Upscaling mode", "Quality", 3, 6),
                Row::Setting(Setting {
                    label: "Sharpness".into(),
                    control: Control::Slider { value: "0.2".into(), fraction: 0.2 },
                    changed: true,
                    tag: None,
                }),
                step("Sharpening filter", "RCAS", 0, 3),
                setting("Ray Reconstruction", Switch(false)),
                group("Smoothness and response"),
                step("Frame generation", "Off", 0, 4),
                step("NVIDIA Reflex", "On", 1, 3),
                setting("Reflex Frame Warp", Switch(false)),
                group("Detail"),
                step("Texture quality", "Full", 2, 3),
                slider("Draw distance", "100%", 0.8),
                slider("Pedestrian density", "100%", 0.8),
                slider("Traffic density", "100%", 0.8),
            ],
            "Renders below your screen's resolution and rebuilds a sharp picture from it. \
             TAAU is the game's own upscaler. DLSS needs an RTX GPU.",
            "Now, the picture resets once", "DLSS",
        ),
        "Display" => (
            vec![
                group("Screen"),
                step("Display mode", "Borderless", 1, 2),
                setting("Resolution", Fixed("1920×1080".into())),
                step("Frame rate limit", "120", 4, 5),
                group("Brightness and HDR"),
                slider("Gamma", "15", 0.5),
                setting("HDR", Switch(false)),
                group("Camera"),
                setting("First-person view", Switch(false)),
                group("Overlays"),
                step("Performance overlay size", "100%", 1, 5),
                step("Performance alerts", "Auto", 1, 3),
            ],
            "Alt+Enter switches between them while you play.", "Now", "Borderless",
        ),
        "Controls" => (
            vec![
                group("Mouse"),
                slider("Aim sensitivity", "0.0020", 0.5),
                slider("Weapon wheel sensitivity", "0.135", 3.0 / 7.0),
                setting("Invert Y axis", Switch(false)),
                setting("Scroll wheel switches weapons", Switch(true)),
                group("Keyboard"),
                step("Sprint input", "Tap", 0, 4),
                setting("Extra PC keys", Switch(true)),
                setting("Match controller layout", Switch(true)),
                step("Button icons", "Auto", 0, 4),
                group("Driving"),
                setting("Keyboard vehicle controls", Switch(true)),
                step("Camera auto-center", "Auto", 1, 3),
                group("Controller"),
                slider("Left stick sensitivity", "100%", 6.0 / 11.0),
                step("Left stick response", "Linear", 0, 2),
            ],
            "The [ and ] keys also change this while you play.", "Now", "0.0020",
        ),
        "Key bindings" => (
            vec![
                group("On foot"),
                key("Move forward", "W"),
                key("Move backward", "S"),
                key("Move left", "A"),
                key("Move right", "D"),
                key("Sprint / Confirm", "Shift, Enter"),
                key("Jump / Climb", "Space, X"),
                key("Crouch", "Ctrl"),
                key("Look behind", "C, Mouse3"),
                key("Dive underwater", "Ctrl"),
                group("Combat"),
                key("Fire", "Mouse1"),
                key("Aim", "Mouse2"),
                key("Reload / Cancel", "R, Backspace"),
                key("Weapon wheel", "Tab"),
                key("Take cover", "Q, Mouse5"),
                group("Defaults"),
                setting("Reset mouse and keyboard", Control::Button("Reset".into())),
            ],
            "Also accelerates. Click the key, then press the new one. Esc cancels.", "Now", "W",
        ),
        "Advanced" => (
            vec![
                group("Rendering"),
                step("Temporal anti-aliasing", "1", 1, 3),
                step("Motion blur strength", "1", 3, 6),
                Row::Heading {
                    title: "Engine overrides".into(),
                    note: Some("Console settings that were never tested on PC. Some do nothing, \
                                and some can break the picture.".into()),
                    major: true,
                },
                group("Shadows and ray tracing"),
                step("Sun shadows", "2", 2, 4),
                step("Local light shadows", "2", 2, 4),
                setting("Ray-traced sun shadows", Switch(true)),
                group("Lighting and fog"),
                step("Global illumination", "2", 2, 4),
                step("Fog and light shafts", "2", 2, 4),
                group("Water and reflections"),
                step("Water", "2", 2, 4),
                step("Reflections", "2", 2, 4),
                step("Mirrors", "2", 2, 4),
            ],
            "Smooths jagged edges by blending several frames.", "Now", "1",
        ),
        _ => unreachable!(),
    };
    let Row::Setting(first) = &rows[1] else { unreachable!() };
    let info = Info {
        title: first.label.clone(),
        notice: None,
        about: about.into(),
        facts: vec![("Applies".into(), applies.into()), ("Default".into(), default.into())],
        reset: false,
    };
    SettingsView {
        version: VERSION.into(),
        tabs: TABS.map(String::from).into(),
        tab,
        limiter: Some(limiter()),
        fps: Some(62.0),
        vram: Some(vram()),
        rows,
        selected: 1,
        scroll: 0.0,
        info,
        status: None,
        hints: vec![
            hint(&["LB", "RB"], "Tabs"), hint(&["Y"], "Next group"),
            hint(&["A"], "Apply"), hint(&["X"], "Reset"), hint(&["B", "Esc"], "Close"),
        ],
        hover: None,
    }
}

// Render the same Spanish catalog entries the game and launcher use. Example
// metrics and device states exercise the panel without requiring a game.
fn spanish_view(advanced: bool) -> SettingsView {
    use larp_overlay::lang::{es::choice, es_settings::setting as words, tr};
    let label = |key| words(key).unwrap().0;
    let group = |name| group(tr(name));
    let mut view = settings(if advanced { 4 } else { 0 });
    view.tabs = TABS.map(|name| tr(name).to_owned()).into();
    view.fps = Some(47.0);
    view.limiter = Some(Limiter {
        headline: tr("GPU is the limit").into(),
        figure: Some("97 % de uso".into()),
        tip: Some(tr("Lower the upscaling mode").into()),
        urgent: false,
    });
    let selected = if advanced {
        view.rows = vec![
            group("Rendering"),
            step(label("taa"), "1", 1, 3),
            step(label("motion_blur_scale"), "1", 3, 6),
            Row::Heading {
                title: tr("Engine overrides").into(),
                note: Some(tr("Console settings that were never tested on PC. Some do nothing, and some can break the picture.").into()),
                major: true,
            },
            group("Shadows and ray tracing"),
            step(label("directional_shadow_quality"), "2", 2, 4),
            step(label("local_shadow_quality"), "2", 2, 4),
            setting(label("rt_directional_shadows"), Control::Switch(true)),
            group("Lighting and fog"),
            step(label("global_illumination_quality"), "2", 2, 4),
            step(label("volumetrics_quality"), "2", 2, 4),
        ];
        view.selected = 1;
        "taa"
    } else {
        view.rows = vec![
            group("Image quality"),
            step(label("upscaler"), "FSR", 2, 4),
            step(label("upscaler_mode"), choice("", "quality"), 3, 6),
            step(label("fsr_version"), "FSR 4", 0, 2),
            slider(label("upscaler_sharpening"), "0.2", 0.2),
            step(label("upscaler_sharpener"), "RCAS", 0, 3),
            group("Smoothness and response"),
            step(label("frame_generation"), choice("", "off"), 0, 4),
            group("Detail"),
            step(label("texture_detail"), choice("", "full"), 2, 3),
            slider(label("draw_scale"), "100%", 0.8),
            slider(label("crowd_density"), "100%", 0.8),
            slider(label("traffic_density"), "100%", 0.8),
        ];
        view.selected = 3;
        view.status = Some(Status {
            text: "Se solicitó FSR 4. En uso FSR 4.1.2.".into(),
            problem: false,
        });
        "fsr_version"
    };
    let (title, about) = words(selected).unwrap();
    view.info = Info {
        title: title.into(),
        about: about.into(),
        notice: None,
        reset: true,
        facts: vec![
            (tr("Applies").into(), tr("Now").into()),
            (
                tr("Default").into(),
                if advanced { "1".into() } else { "Auto".into() },
            ),
        ],
    };
    view.hints = vec![
        hint(&["LB", "RB"], tr("Tabs")),
        hint(&["Y"], tr("Next group")),
        hint(&["A"], tr("Apply")),
        hint(&["X"], tr("Reset")),
        hint(&["B", "Esc"], tr("Close")),
    ];
    view
}

// PNG with unfiltered RGBA rows and stored DEFLATE blocks, for this example only.
fn png(path: &Path, picture: &Picture) -> io::Result<()> {
    let mut file = File::create(path)?;
    file.write_all(b"\x89PNG\r\n\x1a\n")?;
    let mut header = picture.width.to_be_bytes().to_vec();
    header.extend(picture.height.to_be_bytes());
    header.extend([8, 6, 0, 0, 0]);
    chunk(&mut file, b"IHDR", &header)?;

    let mut data = vec![0x78, 0x01]; // zlib, no compression
    let mut row = Vec::with_capacity(1 + picture.width as usize * 4);
    let (mut a, mut b) = (1u32, 0u32);
    for (y, pixels) in picture.pixels.chunks_exact(picture.width as usize).enumerate() {
        row.clear();
        row.push(0);
        let span = picture.span(y as u32);
        for (x, rgb) in pixels.iter().enumerate() {
            row.extend_from_slice(rgb);
            row.push(if span.contains(&(x as u32)) { 255 } else { 0 });
        }
        for &byte in &row {
            a = (a + u32::from(byte)) % 65521;
            b = (b + a) % 65521;
        }
        let mut blocks = row.chunks(u16::MAX as usize);
        while let Some(block) = blocks.next() {
            let len = block.len() as u16;
            data.push(u8::from(y + 1 == picture.height as usize && blocks.len() == 0));
            data.extend(len.to_le_bytes());
            data.extend((!len).to_le_bytes());
            data.extend_from_slice(block);
        }
    }
    data.extend(((b << 16) | a).to_be_bytes()); // Adler-32
    chunk(&mut file, b"IDAT", &data)?;
    chunk(&mut file, b"IEND", &[])
}

fn chunk(file: &mut File, kind: &[u8; 4], bytes: &[u8]) -> io::Result<()> {
    let table = std::array::from_fn::<_, 256, _>(|i| {
        let mut c = i as u32;
        for _ in 0..8 {
            c = (c >> 1) ^ if c & 1 == 1 { 0xedb8_8320 } else { 0 };
        }
        c
    });
    let mut crc = !0u32;
    for &byte in kind.iter().chain(bytes) {
        crc = table[usize::from(crc as u8 ^ byte)] ^ (crc >> 8);
    }
    file.write_all(&(bytes.len() as u32).to_be_bytes())?;
    file.write_all(kind)?;
    file.write_all(bytes)?;
    file.write_all(&(!crc).to_be_bytes())
}
