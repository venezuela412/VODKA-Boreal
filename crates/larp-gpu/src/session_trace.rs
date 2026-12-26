//! A slow disk or a busy launcher must never stall a present. Only the worker
//! writes records. The launcher owns the files, including on abrupt child exit.
use crate::{host::*, overlay::perf};
use larp_core::capture as protocol;
use std::{
    io::Write,
    sync::{
        OnceLock,
        atomic::{AtomicU32, AtomicU64, Ordering::Relaxed},
        mpsc::{self, SyncSender},
    },
    time::{Duration, Instant},
};

type Row = [u64; 19];
enum Message {
    Frame(Row),
    Finish(SyncSender<()>),
}
static STREAM: OnceLock<(Instant, SyncSender<Message>)> = OnceLock::new();
static DROPPED: AtomicU64 = AtomicU64::new(0);
static PERCENT: AtomicU32 = AtomicU32::new(100);
static HOOKS: AtomicU32 = AtomicU32::new(0);

/// Bit 0 is ambient pedestrians, bit 1 traffic. The percentage is relative
/// to the user's density settings, not an estimate of actual NPC counts.
pub fn population(percent: u32, crowd: bool, traffic: bool) {
    PERCENT.store(percent, Relaxed);
    HOOKS.store(u32::from(crowd) | (u32::from(traffic) << 1), Relaxed);
}

pub fn start() {
    if std::env::var_os(protocol::ENABLE).as_deref() != Some(std::ffi::OsStr::new("1")) {
        return;
    }
    let (tx, rx) = mpsc::sync_channel(256);
    let epoch = Instant::now();
    if std::thread::Builder::new()
        .name("Boreal capture".into())
        .spawn(move || {
            let mut next = epoch;
            let mut line = String::with_capacity(256);
            loop {
                let now = Instant::now();
                if now >= next {
                    if emit(&mut line, protocol::SYSTEM, system(epoch)).is_err() {
                        break;
                    }
                    next = now + Duration::from_secs(1);
                }
                match rx.recv_timeout(next.saturating_duration_since(Instant::now())) {
                    Ok(Message::Frame(values)) => {
                        if emit(&mut line, protocol::FRAME, values).is_err() {
                            break;
                        }
                    }
                    Ok(Message::Finish(done)) => {
                        let _ = done.try_send(());
                        break;
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Err(mpsc::RecvTimeoutError::Timeout) => {}
                }
            }
        })
        .is_ok()
    {
        let _ = STREAM.set((epoch, tx));
    }
}

pub fn finish() {
    if let Some((_, tx)) = STREAM.get() {
        let (done, flushed) = mpsc::sync_channel(1);
        if tx.try_send(Message::Finish(done)).is_ok() {
            let _ = flushed.recv_timeout(Duration::from_millis(200));
        }
    }
}

fn emit(
    line: &mut String,
    prefix: &str,
    values: impl IntoIterator<Item = u64>,
) -> std::io::Result<()> {
    use std::fmt::Write as _;
    line.clear();
    line.push_str(prefix);
    for value in values {
        if line.len() > prefix.len() {
            line.push(',');
        }
        if value != u64::MAX {
            let _ = write!(line, "{value}");
        }
    }
    line.push('\n');
    std::io::stderr().lock().write_all(line.as_bytes())
}

#[inline]
pub(crate) fn present(dt: u32, draws: u64, h: &[u64; 12]) {
    let Some((epoch, tx)) = STREAM.get() else {
        return;
    };
    let row = [
        epoch.elapsed().as_micros() as u64,
        u64::from(dt),
        u64::from(crate::world_drawn_for().is_some()),
        u64::from(crate::pipeline::startup_active()),
        draws,
        h[HITCH_PRESENT],
        h[HITCH_GPU_WAIT],
        h[HITCH_PSO_WAIT],
        h[HITCH_TEX_MAKE],
        h[HITCH_TEX_COUNT],
        h[HITCH_FRAME_WAIT],
        h[HITCH_PREP],
        h[HITCH_PRE_PREP],
        h[HITCH_HEAPFEED],
        h[HITCH_THIN_WAIT],
        crate::pipeline::making(),
        u64::from(PERCENT.load(Relaxed)),
        u64::from(HOOKS.load(Relaxed)),
        DROPPED.load(Relaxed),
    ];
    if tx.try_send(Message::Frame(row)).is_err() {
        DROPPED.fetch_add(1, Relaxed);
    }
}

fn system(epoch: Instant) -> [u64; 23] {
    let elapsed = epoch.elapsed().as_micros() as u64;
    let cpu = perf::cpu_percent();
    let pct = |n: Option<f32>| {
        n.filter(|v| v.is_finite())
            .map_or(u64::MAX, |v| v.round() as u64)
    };
    let mib = |n: Option<u64>| n.map_or(u64::MAX, |v| v >> 20);
    let device = existing_host();
    let video = device.and_then(|h| h.video_memory_groups());
    let status = video.filter(|m| m[0][0] != 0).map(|m| crate::cardmem::capture_status(m[0][0]));
    let [compiled, loaded, making, queued] = crate::pipeline::host_counts();
    let [rw, rh, ow, oh] = device.and_then(|_| crate::dlss::dispatch_sizes()).unwrap_or_default();
    [
        elapsed,
        pct(cpu.map(|c| c.own)),
        pct(cpu.map(|c| c.pc)),
        pct(cpu.and_then(|c| c.busiest_thread)),
        pct(perf::gpu_busy()),
        private_resident() >> 20,
        mib(available_physical_ram()),
        mib(available_commit_headroom()),
        mib(video.map(|m| m[0][1])),
        mib(video.map(|m| m[0][0])),
        mib(video.map(|m| m[1][1])),
        mib(video.map(|m| m[1][0])),
        compiled,
        loaded,
        making,
        queued,
        rw.into(),
        rh.into(),
        ow.into(),
        oh.into(),
        mib(status.map(|s| s.0)),
        status.map_or(u64::MAX, |s| s.1),
        device.map_or(u64::MAX, |_| crate::residency::paging_stalls()),
    ]
}
