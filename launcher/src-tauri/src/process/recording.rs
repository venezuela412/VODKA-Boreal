//! Per-Play performance report. Only typed counters and known event names
//! are eligible for export. Never archive launcher.log, dumps, paths or saves.
use std::{
    fmt::Write as _,
    fs::{self, File},
    io::{BufWriter, Seek, Write},
    path::{Path, PathBuf},
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};
use larp_core::capture as wire;
use serde::{Deserialize, Serialize};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

use crate::{config::Config, hardware::Hardware, settings};

#[derive(Deserialize)]
pub(crate) struct Request {
    pub directory: PathBuf,
    #[serde(default)]
    pub spanish: bool,
}

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Receipt {
    pub directory: PathBuf,
    pub archive: Option<PathBuf>,
    pub summary: String,
    pub partial: bool,
}

// At 60 fps the row limit covers over nine hours. Keep accepting system
// samples even if a very long session fills the frame allocation.
const MAX_FRAMES: usize = 2_000_000;
const MAX_SAMPLES: usize = 86_400;
const MAX_EVENTS: usize = 20_000;
const FILES: [&str; 3] = ["frames.csv", "system.csv", "events.csv"];

#[derive(Default)]
struct Stats {
    frames: usize,
    world: Vec<u32>,
    waits: [usize; 3],
    hitches: usize,
    peak: Option<(u64, u64)>,
    population: Option<u64>,
    hooks: u64,
    dropped: u64,
    samples: usize,
    peak_thread: Option<u64>,
    peak_gpu: Option<u64>,
    // Store the paired values at the least headroom. The OS budget changes
    // mid-session, so subtracting unrelated extrema would be misleading.
    tightest: Option<(i128, u64, u64, u64)>,
    over_target: usize,
    target_samples: usize,
    peak_pressure: Option<u64>,
    paging: Option<u64>,
    min_ram: Option<u64>,
    min_commit: Option<u64>,
    events: usize,
    invalid: usize,
    fsr: Option<String>,
    sizes: Option<[u64; 4]>,
    fallback: bool,
    last_us: u64,
}

fn number(n: Option<u64>) -> String {
    n.map_or_else(|| "-".into(), |v| v.to_string())
}

impl Stats {
    fn frame(&mut self, r: &[Option<u64>]) {
        self.frames += 1;
        let us = r[1].unwrap();
        self.dropped = self.dropped.max(r[18].unwrap());
        self.hooks |= r[17].unwrap();
        if r[2] != Some(1) || r[3] != Some(0) || us == 0 {
            return;
        }
        self.world.push(us as u32);
        self.population = self.population.min(r[16]).or(r[16]);
        if self.peak.is_none_or(|(v, _)| v < us) {
            self.peak = Some((us, r[0].unwrap()));
        }
        if us > 50_000 {
            self.hitches += 1;
            for (counter, (index, limit)) in
                self.waits.iter_mut().zip([(6, 4000), (7, 2000), (8, 4000)])
            {
                *counter += usize::from(r[index].unwrap() >= limit);
            }
        }
    }

    fn sample(&mut self, r: &[Option<u64>]) {
        self.samples += 1;
        if let [Some(rw), Some(rh), Some(ow), Some(oh)] = r[16..20]
            && [rw, rh, ow, oh].iter().all(|n| (1..=32768).contains(n))
        {
            self.sizes = Some([rw, rh, ow, oh]);
        }
        if let (Some(used), Some(budget)) = (r[8], r[9])
            && budget > 0
        {
            let room = i128::from(budget) - i128::from(used);
            if self.tightest.is_none_or(|(best, ..)| room < best) {
                self.tightest = Some((room, used, budget, r[0].unwrap()));
            }
            if let Some(target) = r[20].filter(|&t| t > 0 && t <= budget) {
                self.target_samples += 1;
                self.over_target += usize::from(used > target);
            }
        }
        self.peak_pressure = self.peak_pressure.max(r[21]);
        self.paging = self.paging.max(r[22]);
        self.peak_thread = self.peak_thread.max(r[3]);
        self.peak_gpu = self.peak_gpu.max(r[4]);
        if let Some(v) = r[6] {
            self.min_ram = Some(self.min_ram.unwrap_or(v).min(v));
        }
        if let Some(v) = r[7] {
            self.min_commit = Some(self.min_commit.unwrap_or(v).min(v));
        }
    }

    fn describe(&mut self, es: bool, out: &mut String) {
        if let Some([rw, rh, ow, oh]) = self.sizes {
            let _ = writeln!(
                out,
                "{}  {rw}×{rh} → {ow}×{oh}",
                if es {
                    "Último escalado observado"
                } else {
                    "Last observed scaling"
                }
            );
        }
        if self.fallback {
            let _ = writeln!(
                out,
                "{}",
                if es {
                    "La resolución solicitada no se aplicó. Comprueba el formato de pantalla."
                } else {
                    "The requested resolution was not applied. Check the display aspect ratio."
                }
            );
        }
        let n = self.world.len();
        let _ = writeln!(
            out,
            "{}  {} / {} / {}",
            if es {
                "Fotogramas totales / mundo estimado / muestras de sistema"
            } else {
                "Total frames / estimated world frames / system samples"
            },
            self.frames,
            n,
            self.samples
        );
        if n > 0 {
            self.world.sort_unstable();
            let total: u64 = self.world.iter().map(|&v| u64::from(v)).sum();
            let p = |rank: usize| f64::from(self.world[(rank * n).div_ceil(1000) - 1]) / 1000.0;
            let (peak, at) = self.peak.unwrap();
            let _ = writeln!(
                out,
                "{}  {:.1} FPS   P50 {:.2} ms   P99 {:.2} ms   P99.9 {:.2} ms",
                if es { "Mundo" } else { "World" },
                1e6 * n as f64 / total as f64,
                p(500),
                p(990),
                p(999)
            );
            let in_budget = |cap: u64| {
                let limit = (1_000_000 + cap / 2) / cap;
                let count = self.world.partition_point(|&dt| u64::from(dt) <= limit);
                count as f64 * 100.0 / n as f64
            };
            let _ = writeln!(
                out,
                "{}  {:.1}% / {:.1}% / {:.1}%   ·   1000 / P99  {:.1} FPS",
                if es {
                    "Dentro del tiempo de 45 / 50 / 60 FPS"
                } else {
                    "Within the 45 / 50 / 60 FPS budgets"
                },
                in_budget(45),
                in_budget(50),
                in_budget(60),
                1000.0 / p(990)
            );
            let _ = writeln!(
                out,
                "{}  {:.2} ms @ {:.2} s",
                if es {
                    "Peor intervalo"
                } else {
                    "Worst interval"
                },
                peak as f64 / 1000.,
                at as f64 / 1e6
            );
            let _ = writeln!(
                out,
                "{}  {} ({:.2}/min)",
                if es {
                    "Pausas >50 ms"
                } else {
                    "Hitches >50 ms"
                },
                self.hitches,
                self.hitches as f64 * 6e7 / total as f64
            );
            let _ = writeln!(
                out,
                "{}  GPU {}   PSO {}   {} {}",
                if es {
                    "Señales simultáneas posibles en esas pausas"
                } else {
                    "Overlapping signals in those hitches"
                },
                self.waits[0],
                self.waits[1],
                if es { "texturas" } else { "textures" },
                self.waits[2]
            );
            let _ = writeln!(
                out,
                "{}  {}%   {}  {} / {}",
                if es {
                    "Densidad mínima relativa"
                } else {
                    "Lowest relative density"
                },
                number(self.population),
                if es {
                    "Control de peatones / tráfico (1 activo)"
                } else {
                    "Pedestrian / traffic controls (1 active)"
                },
                self.hooks & 1,
                (self.hooks >> 1) & 1
            );
        } else {
            let _ = writeln!(
                out,
                "{}",
                if es {
                    "Sin muestras del mundo. Revisa el inicio y los eventos."
                } else {
                    "No world samples. Check startup and events."
                }
            );
        }
        let _ = writeln!(
            out,
            "{}  {}% / {}%    {}  {} / {} MiB",
            if es {
                "Pico de un hilo / GPU"
            } else {
                "Peak thread / GPU"
            },
            number(self.peak_thread),
            number(self.peak_gpu),
            if es {
                "Mínimo disponible de RAM / compromiso"
            } else {
                "Min free RAM / commit headroom"
            },
            number(self.min_ram),
            number(self.min_commit)
        );
        if let Some((room, used, budget, at)) = self.tightest {
            let _ = writeln!(
                out,
                "{}  {room} MiB   ({used} / {budget} MiB @ {:.1} s)",
                if es {
                    "Margen mínimo de VRAM"
                } else {
                    "Minimum VRAM headroom"
                },
                at as f64 / 1e6
            );
        }
        if self.target_samples > 0 {
            let _ = writeln!(
                out,
                "{}  {} / {}   ·   {}  {} / 4",
                if es {
                    "Muestras sobre el objetivo de VRAM"
                } else {
                    "Samples above VRAM target"
                },
                self.over_target,
                self.target_samples,
                if es {
                    "Presión máxima de texturas"
                } else {
                    "Peak streaming pressure"
                },
                number(self.peak_pressure)
            );
        }
        if let Some(count) = self.paging {
            let _ = writeln!(
                out,
                "{}  {count}",
                if es {
                    "Esperas de paginación de GPU observadas (>50 ms)"
                } else {
                    "Observed GPU paging stalls (>50 ms)"
                }
            );
        }
        let _ = writeln!(
            out,
            "FSR SDK  {}    {}  {} / {}",
            self.fsr.as_deref().unwrap_or("-"),
            if es {
                "Descartados / inválidos"
            } else {
                "Dropped / invalid"
            },
            self.dropped,
            self.invalid
        );
    }
}

pub(super) struct Recording {
    dir: tempfile::TempDir,
    streams: [BufWriter<File>; 3],
    header: String,
    es: bool,
    stats: Stats,
    partial: bool,
    last_flush: Instant,
}

fn hardware_name(value: Option<&str>) -> &str {
    value
        .filter(|v| {
            v.len() <= 150 && !v.contains(['\\', '/', '@', ':']) && !v.chars().any(char::is_control)
        })
        .unwrap_or("-")
}

fn header(config: &Config, hw: &Hardware) -> String {
    let l = &config.launch;
    let mut out = format!(
        "VODKA Boreal {}   {}\n{}   |   {}   |   {} threads\nGPU {}   |   Driver {}\nRAM {} MiB   |   VRAM {} MiB\n",
        env!("CARGO_PKG_VERSION"),
        env!("VODKA_BUILD_ID"),
        hardware_name(Some(&hw.os)),
        hardware_name(hw.rdna.cpu.name.as_deref()),
        hw.logical_cores,
        hardware_name(hw.gpu.as_deref()),
        hardware_name(
            hw.rdna
                .amd_driver
                .as_deref()
                .or(hw.driver_version.as_deref())
        ),
        number(hw.rdna.ram_bytes.map(|n| n >> 20)),
        number(hw.vram_bytes.map(|n| (n >> 20) as u64))
    );
    let _ = writeln!(out, "hardware_auto={}   display_hz={}   dxgi_local_budget_mib={}",
        match l.boreal_auto { Some(true) => "on", Some(false) => "off", None => "legacy" },
        number(hw.rdna.display_hz.map(u64::from)),
        number(hw.rdna.local_budget_bytes.map(|n| n >> 20)));
    let _ = writeln!(
        out,
        "preset={}   console={}   output={}   override={}",
        crate::presets::Tier::from_id(&l.graphics_preset)
            .map(|_| l.graphics_preset.as_str())
            .unwrap_or("auto"),
        match l.console.as_str() {
            "series-x" => "X",
            "series-s" => "S",
            _ => "-",
        },
        if l.resolution.len() <= 14 && l.resolution.chars().all(|c| c == 'x' || c.is_ascii_digit())
        {
            &l.resolution
        } else {
            "-"
        },
        l.graphics_override
    );
    let _ = writeln!(
        out,
        "vsync={}   async_compute={}   workers={}   lazy={}   wait={}   debug={}   custom_env={}",
        l.vsync,
        l.async_compute,
        l.subrender_workers,
        l.lazy_pipelines,
        l.boreal_wait,
        l.diagnostic_mode,
        !l.custom_env.is_empty()
    );
    if !l.graphics_override
        && crate::presets::Tier::from_id(&l.graphics_preset).is_some_and(|tier| tier.handheld())
    {
        let band = match l.boreal_population.as_str() {
            "50%" => "40-50%",
            "75%" => "60-75%",
            _ => "auto",
        };
        let _ = writeln!(out, "population_preset={band}");
    }
    let saved = settings::load(&config.paths.data_dir).unwrap_or_default();
    for key in [
        "frame_rate",
        "upscaler",
        "upscaler_mode",
        "scaling_mode",
        "fsr_version",
        "frame_generation",
        "taa",
        "draw_scale",
        "crowd_density",
        "traffic_density",
        "texture_detail",
    ] {
        if let Some(v) = saved.get(key).filter(|v| permitted(v)) {
            let _ = write!(out, "{key}={v}  ");
        }
    }
    out.push('\n');
    out
}

fn permitted(value: &str) -> bool {
    matches!(
        value,
        "fsr"
            | "dlss"
            | "xess"
            | "1/1"
            | "native"
            | "ultra quality"
            | "quality"
            | "balanced"
            | "performance"
            | "off"
            | "on"
            | "auto"
            | "full"
            | "1 level down"
            | "2 levels down"
    ) || (value.len() <= 8
        && value
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '%'))
}

impl Recording {
    pub fn begin(req: Request, config: &Config, hw: &Hardware) -> Result<Self> {
        Self::create(&req.directory, req.spanish, header(config, hw))
    }

    pub fn configure(&mut self, command: &mut std::process::Command, safe: bool) {
        command.env(wire::ENABLE, "1");
        // Enable the existing wait counters even when a user had disabled
        // hitch warnings. The ordinary Play command remains unchanged.
        command.env("LARP_HITCH_MS", "65");
        let _ = writeln!(self.header, "safe_start={safe}");
    }

    fn create(parent: &Path, es: bool, header: String) -> Result<Self> {
        ensure!(
            parent.is_absolute() && parent.is_dir(),
            "Choose an existing report folder"
        );
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let dir = tempfile::Builder::new()
            .prefix(&format!("Boreal-{stamp}-"))
            .tempdir_in(parent)?;
        let stream = |name, columns| -> Result<_> {
            let mut file = File::options()
                .create_new(true)
                .read(true)
                .write(true)
                .open(dir.path().join(name))?;
            writeln!(file, "{columns}")?;
            Ok(BufWriter::new(file))
        };
        let streams = [
            stream(FILES[0], wire::FRAMES)?,
            stream(FILES[1], wire::SAMPLES)?,
            stream(FILES[2], "elapsed_us,event,value")?,
        ];
        fs::write(dir.path().join("session.txt"), &header)?;
        Ok(Self {
            dir,
            streams,
            header,
            es,
            stats: Stats::default(),
            partial: false,
            last_flush: Instant::now(),
        })
    }

    fn event(&mut self, name: &'static str, value: &str) {
        if self.stats.events >= MAX_EVENTS {
            self.partial = true;
            return;
        }
        self.stats.events += 1;
        if writeln!(self.streams[2], "{},{name},{value}", self.stats.last_us).is_err() {
            self.partial = true;
        }
    }

    pub fn observe(&mut self, lower: &str) {
        if lower.contains("fsr: the title's upscaler context made") {
            static RUNS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
                regex::Regex::new(
                    r#"runs\s*=\s*["']?(?:fsr )?([0-9]{1,2}\.[0-9]{1,3}(?:\.[0-9]{1,4})?)"#,
                )
                .unwrap()
            });
            let version = RUNS
                .captures(lower)
                .and_then(|c| c.get(1))
                .map(|m| m.as_str());
            self.stats.fsr = version.map(str::to_owned);
            self.event("fsr_created", version.unwrap_or(""));
            return;
        }
        for (marker, code) in [
            ("fsr: a call failed", "fsr_failed"),
            ("fsr: a dispatch recorded nothing", "fsr_empty"),
            (
                "fsr: the title's upscaler context was not made",
                "fsr_rejected",
            ),
            ("low windows commit headroom", "low_commit"),
            ("low vram", "low_vram"),
            ("device removed", "device_removed"),
            ("device lost", "device_lost"),
            ("population hooks incomplete", "population_partial"),
            ("none for this build (population)", "population_missing"),
            ("selective startup for lazy compilation", "lazy_start"),
            ("frame interval: applied live", "cap_changed"),
            (
                "is not one of the title's sizes and no any-resolution patches",
                "output_fallback",
            ),
            ("panic", "panic"),
        ] {
            if lower.contains(marker) {
                self.stats.fallback |= code == "output_fallback";
                self.event(code, "");
                break;
            }
        }
    }

    // Reject malformed records wholesale. Do not copy any other stderr text.
    pub fn consume(&mut self, line: &str) -> bool {
        let (row, fields) = if let Some(s) = line.strip_prefix(wire::FRAME) {
            (s, 19)
        } else if let Some(s) = line.strip_prefix(wire::SYSTEM) {
            (s, 23)
        } else if let Some(s) = line.strip_prefix(wire::SYSTEM_V1) {
            (s, 20)
        } else {
            return false;
        };
        let is_frame = fields == 19;
        let mut r = [None; 23];
        let mut cells = row.split(',');
        for dst in &mut r[..fields] {
            match cells.next() {
                Some("") if !is_frame => {}
                Some(s)
                    if !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()) && s.len() <= 20 =>
                {
                    *dst = s.parse().ok();
                    if dst.is_none() {
                        self.stats.invalid += 1;
                        return true;
                    }
                }
                _ => {
                    self.stats.invalid += 1;
                    return true;
                }
            }
        }
        if cells.next().is_some()
            || r[0].is_none()
            || r[21].is_some_and(|p| p > 4)
            || (is_frame
                && (r[1].unwrap() > u32::MAX as u64 || r[16].unwrap() > 100 || r[17].unwrap() > 3))
        {
            self.stats.invalid += 1;
            return true;
        }
        if (is_frame && self.stats.frames >= MAX_FRAMES)
            || (!is_frame && self.stats.samples >= MAX_SAMPLES)
        {
            self.partial = true;
            return true;
        }
        self.stats.last_us = self.stats.last_us.max(r[0].unwrap());
        if is_frame {
            self.stats.frame(&r);
        } else {
            self.stats.sample(&r);
        }
        let padding = if fields == 20 { ",,," } else { "" };
        if writeln!(self.streams[usize::from(!is_frame)], "{row}{padding}").is_err() {
            self.partial = true;
        }
        if self.last_flush.elapsed().as_secs() >= 1 {
            for s in &mut self.streams {
                if s.flush().is_err() {
                    self.partial = true;
                }
            }
            self.last_flush = Instant::now();
        }
        true
    }

    fn publish(&mut self, summary: &str) -> Result<PathBuf> {
        let parent = self
            .dir
            .path()
            .parent()
            .context("Report folder unavailable")?;
        let name = self
            .dir
            .path()
            .file_name()
            .context("Report name unavailable")?;
        let archive = parent.join(name).with_extension("zip");
        let mut temp = tempfile::NamedTempFile::new_in(parent)?;
        {
            let mut zip = ZipWriter::new(temp.as_file_mut());
            let opt = SimpleFileOptions::default()
                .compression_method(CompressionMethod::Deflated)
                .compression_level(Some(2));
            zip.start_file("summary.txt", opt)?;
            zip.write_all(summary.as_bytes())?;
            for (name, stream) in FILES.into_iter().zip(&mut self.streams) {
                stream.flush()?;
                let file = stream.get_mut();
                file.rewind()?;
                zip.start_file(name, opt)?;
                std::io::copy(file, &mut zip)?;
            }
            zip.finish()?;
        }
        temp.as_file().sync_all()?;
        temp.persist_noclobber(&archive)?;
        Ok(archive)
    }

    pub fn finish(
        mut self,
        code: Option<i32>,
        cancelled: bool,
        failed: bool,
        crash: Option<&'static str>,
    ) -> Receipt {
        let mut summary = std::mem::take(&mut self.header);
        let end = match (self.es, cancelled, failed) {
            (true, true, _) => "Detenido",
            (false, true, _) => "Stopped",
            (true, _, true) => "Fallo",
            (false, _, true) => "Failed",
            (true, _, _) => "Cerrado",
            _ => "Exited",
        };
        let _ = writeln!(
            summary,
            "{end}   {}   {}",
            code.map(|n| format!("0x{:08X}", n as u32))
                .unwrap_or_default(),
            crash.unwrap_or_default()
        );
        self.stats.describe(self.es, &mut summary);
        self.partial |= self.stats.dropped != 0
            || self.stats.invalid != 0
            || self.stats.frames == 0
            || self.stats.samples == 0;
        if self.partial {
            summary.push_str(if self.es {
                "Captura parcial\n"
            } else {
                "Partial capture\n"
            });
        }
        let archive = self.publish(&summary).ok();
        let directory = if let Some(path) = &archive {
            if File::create_new(path.with_extension("txt"))
                .and_then(|mut f| f.write_all(summary.as_bytes()))
                .is_err()
            {
                self.partial = true;
            }
            path.parent().unwrap().to_owned()
        } else {
            self.partial = true;
            let _ = File::create_new(self.dir.path().join("summary.txt"))
                .and_then(|mut f| f.write_all(summary.as_bytes()));
            self.dir.keep()
        };
        Receipt {
            directory,
            archive,
            summary,
            partial: self.partial,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    const BUSY: &str = "1000000,67250,1,0,3500,20,4000,2000,4000,11,0,0,0,0,0,4,65,3,0";
    const SAMPLE: &str = "1000000,42,55,99,70,7100,8160,9400,1600,5400,50,6400,110,400,1,5,1280,720,1920,1080,5050,1,2";

    fn record(root: &Path) -> Recording {
        Recording::create(root, true, "Boreal test\n".into()).unwrap()
    }

    fn contents(file: &Path) -> String {
        let mut archive = zip::ZipArchive::new(File::open(file).unwrap()).unwrap();
        assert_eq!(archive.len(), 4);
        let mut all = String::new();
        for name in ["summary.txt", "system.csv", "frames.csv", "events.csv"] {
            archive
                .by_name(name)
                .unwrap()
                .read_to_string(&mut all)
                .unwrap();
        }
        all
    }

    #[test]
    fn normal_stop_crash_and_failed_launch_produce_independent_reports() {
        let dir = tempfile::tempdir().unwrap();
        let mut archives = Vec::new();
        for (code, stop, fail, expected) in [
            (Some(0), false, false, "Cerrado"),
            (Some(1), true, false, "Detenido"),
            (Some(0xc0000005_u32 as i32), false, true, "0xC0000005"),
            (None, false, true, "Fallo"),
        ] {
            let mut r = record(dir.path());
            if code.is_some() {
                assert!(r.consume(&format!("{}{SAMPLE}", wire::SYSTEM)));
                assert!(r.consume(&format!("{}{BUSY}", wire::FRAME)));
            }
            let receipt = r.finish(code, stop, fail, None);
            assert_eq!(receipt.partial, code.is_none());
            let file = receipt.archive.unwrap();
            assert!(contents(&file).contains(expected));
            assert_eq!(
                fs::read_to_string(file.with_extension("txt")).unwrap(),
                receipt.summary
            );
            assert!(!archives.contains(&file));
            archives.push(file);
        }
        assert!(archives.iter().all(|p| p.exists()));
    }

    #[test]
    fn no_raw_output_paths_or_environment_are_exported() {
        let dir = tempfile::tempdir().unwrap();
        let mut r = record(dir.path());
        let secret = r"C:\Users\secret\private";
        assert_eq!(hardware_name(Some(secret)), "-");
        assert!(!permitted(secret));
        assert!(!r.consume(secret));
        assert!(r.consume(&format!("{}1,2,{secret}", wire::SYSTEM)));
        assert!(r.consume(&format!("{}{BUSY},secret", wire::FRAME)));
        assert!(r.consume(&format!(
            "{}{}",
            wire::FRAME,
            BUSY.replace("67250", "=formula")
        )));
        r.observe(r#"fsr: the title's upscaler context made runs="4.1.2" user=secret"#);
        r.observe("panic at secret");
        let done = r.finish(Some(1), false, true, None);
        assert!(done.partial);
        let body = contents(&done.archive.unwrap());
        assert!(!body.contains("secret") && !body.contains("formula"));
        assert!(body.contains("fsr_created,4.1.2"));
    }

    #[test]
    fn frame_overlap_world_filter_and_unavailable_samples() {
        let dir = tempfile::tempdir().unwrap();
        let mut r = record(dir.path());
        assert_eq!(wire::FRAMES.split(',').count(), BUSY.split(',').count());
        assert_eq!(wire::SAMPLES.split(',').count(), SAMPLE.split(',').count());
        for line in [
            BUSY.to_owned(),
            BUSY.replace(",1,0,3500", ",1,1,3500"),
            BUSY.replace(",1,0,3500", ",0,0,3500"),
        ] {
            assert!(r.consume(&format!("{}{line}", wire::FRAME)));
        }
        assert!(r.consume(&format!(
            "{}{}",
            wire::SYSTEM,
            SAMPLE.replace("42,55,99", ",,")
        )));
        assert!(r.consume(&format!("{}{SAMPLE}", wire::SYSTEM)));
        assert_eq!(r.stats.world, [67250]);
        assert_eq!(r.stats.frames, 3);
        assert_eq!(r.stats.samples, 2);
        assert_eq!(r.stats.waits, [1, 1, 1]);
        assert_eq!(r.stats.peak_thread, Some(99));
        assert_eq!(r.stats.min_ram, Some(8160));
        assert_eq!(r.stats.population, Some(65));
        let result = r.finish(Some(0), false, false, None);
        assert!(!result.partial);
        assert!(result.summary.contains("P99 67.25 ms"));
    }

    #[test]
    fn reports_pair_vram_samples_and_separate_frame_budgets() {
        let root = tempfile::tempdir().unwrap();
        let mut r = record(root.path());
        for us in [16_667, 20_000, 22_222, 22_223] {
            let row = BUSY.replace("67250", &us.to_string());
            assert!(r.consume(&format!("{}{row}", wire::FRAME)));
        }
        for row in [
            SAMPLE.replace("1600,5400", "8000,8192"),
            SAMPLE
                .replace("1600,5400", "7050,7000")
                .replace("5050,1,2", "6562,4,5"),
            SAMPLE.replace("1600,5400", "3000,0"),
        ] {
            assert!(r.consume(&format!("{}{row}", wire::SYSTEM)));
        }
        let legacy = SAMPLE.rsplitn(4, ',').last().unwrap();
        assert!(r.consume(&format!("{}{legacy}", wire::SYSTEM_V1)));
        let receipt = r.finish(Some(0), false, false, None);
        assert!(!receipt.partial);
        for expected in [
            "-50 MiB   (7050 / 7000",
            "75.0% / 50.0% / 25.0%",
            "VRAM  2 / 2",
            "texturas  4 / 4",
            "(>50 ms)  5",
        ] {
            assert!(receipt.summary.contains(expected), "{}", receipt.summary);
        }
        let text = contents(&receipt.archive.unwrap());
        assert!(text.contains(&format!("{legacy},,,")));
    }

    #[test]
    fn rejects_invalid_or_incomplete_pressure_without_copying_raw_text() {
        let root = tempfile::tempdir().unwrap();
        let mut r = record(root.path());
        for row in [
            SAMPLE.replace("5050,1,2", "5050,5,2"),
            SAMPLE.replace("5050,1,2", "5050,2"),
        ] {
            assert!(r.consume(&format!("{}{row}", wire::SYSTEM)));
        }
        assert_eq!(r.stats.invalid, 2);
        assert_eq!(r.stats.samples, 0);
    }

    #[test]
    fn reports_output_fallback_and_last_valid_scaling_without_paths() {
        let root = tempfile::tempdir().unwrap();
        for (requested, actual) in [
            ("1920x1200", "1920x1080"),
            ("2560x1600", "2560x1440"),
            ("3840x2400", "3840x2160"),
        ] {
            let mut r = record(root.path());
            r.observe(&format!("ui layout output {requested} is not one of the title's sizes and no any-resolution patches are in (see the uw: lines): {actual} private"));
            assert!(r.consume(&format!("{}{SAMPLE}", wire::SYSTEM)));
            let empty = SAMPLE.replace("1280,720,1920,1080", "0,0,0,0");
            assert!(r.consume(&format!("{}{empty}", wire::SYSTEM)));
            let receipt = r.finish(Some(0), false, false, None);
            assert!(receipt.summary.contains("1280×720 → 1920×1080"));
            assert!(receipt.summary.contains("no se aplicó"));
            let body = contents(&receipt.archive.unwrap());
            assert!(body.contains("output_fallback"));
            assert!(!body.contains("private"));
        }
    }

    #[test]
    fn interrupted_archive_keeps_partial_files_and_never_replaces_existing_zip() {
        let dir = tempfile::tempdir().unwrap();
        let mut r = record(dir.path());
        let collision = r.dir.path().with_extension("zip");
        fs::write(&collision, "existing").unwrap();
        r.consume(&format!("{}{BUSY}", wire::FRAME));
        let done = r.finish(None, true, false, None);
        assert!(done.partial && done.archive.is_none());
        assert_eq!(fs::read_to_string(collision).unwrap(), "existing");
        assert!(
            fs::read_to_string(done.directory.join("frames.csv"))
                .unwrap()
                .contains(BUSY)
        );
        assert!(done.directory.join("summary.txt").is_file());
    }

    #[test]
    fn destination_must_exist_and_recording_is_scoped_to_child() {
        assert!(Recording::create(Path::new("relative"), false, String::new()).is_err());
        let dir = tempfile::tempdir().unwrap();
        assert!(Recording::create(&dir.path().join("missing"), false, String::new()).is_err());
        let mut r = record(dir.path());
        let mut command = std::process::Command::new("vodka.exe");
        r.configure(&mut command, false);
        assert!(
            command
                .get_envs()
                .any(|(key, value)| key == wire::ENABLE && value.unwrap() == "1")
        );
        assert!(
            std::process::Command::new("vodka.exe")
                .get_envs()
                .next()
                .is_none()
        );
    }
}
