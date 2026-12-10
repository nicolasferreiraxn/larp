//! Command ranking (`LARP_CMD_RANK=1`, off by default): where the CPU of a
//! frame goes, command by command, so the costliest one can be taken to
//! RDR2's way of issuing it and the ranking run again to measure the gain.
//!
//! Rows ([`Row`], names stable: they are the keys for the comparison with
//! RDR2's counter, `RE\rdr2\contador-desenhos`):
//! - `list.*`, `allocator.*`, `fence.*`: every method of the title's command
//!   lists (`crate::list`'s table), its allocators' reset and its fences'
//!   CPU calls. Counted at every call; their time is sampled, 1 call in
//!   [`STRIDE`] per thread and method (each method its own sequence, so a
//!   repeating pattern of methods cannot hide one), net of a calibrated empty
//!   timer pair (V39's and E28's way: the median of [`EMPTY_PAIRS`] pairs
//!   at the switch's first read), and scaled back to all calls (sampled time
//!   times calls over samples).
//! - `queue.*`: the title's queue calls (`ExecuteCommandLists`, `Signal`,
//!   `Wait`, the present), outside larp's stages below.
//! - `larp submit: *`, `larp execute_late: *`, `larp land: *`, ...: larp's
//!   own stages around a submission and a present, at the boundaries
//!   `crate::submitzones` already has for the profiler; `larp wait: *` and
//!   `larp host D3D12 call`: the waits and host calls inside them. Rows of
//!   this group are few a frame and each call is timed (the timer pair is
//!   tens of ns against stages of µs to ms), net of half an empty pair a
//!   segment (one clock read per boundary). They are exclusive: a stage
//!   interrupted by a place entered inside it gives that time to the place.
//!   A title method timed while a place runs inside it (a list cut that
//!   submits) gives that time to the place, not to itself; title methods
//!   called inside larp's places (larp's own calls of them) are not counted.
//!
//! Every ~5 s, one block ([`report`]): the top [`TOP`] rows by ms a frame,
//! the sum against the frame time, the threads, lists and submissions, and
//! every row's calls a frame. Off, each instrumented call costs one relaxed
//! atomic load.

use std::cell::UnsafeCell;
use std::ffi::OsStr;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::atomic::{AtomicU8, AtomicU32, AtomicU64, AtomicUsize};
use std::time::Instant;

/// The switch: on only for exactly `1` (trimmed), as E28's.
pub(crate) const SWITCH: &str = "LARP_CMD_RANK";

/// Title methods: 1 call in this many is timed, per thread and method.
pub(crate) const STRIDE: u32 = 64;

/// Seconds between blocks.
const WINDOW_SECS: f64 = 5.0;

/// Rows in the ranking.
const TOP: usize = 20;

/// Empty timer pairs timed at the switch's first read (V39's count).
const EMPTY_PAIRS: usize = 4096;

/// A thread's counts go to the shared totals every this many title calls.
const FLUSH_EVERY: u32 = 1024;

/// Threads named in the totals; past these, one row for the rest.
const MAX_THREADS: usize = 48;

/// Places open at once on a thread (deeper ones are not timed).
const MAX_DEPTH: usize = 16;

/// Calls of the guard timed at the switch's first read, for its own cost.
const GUARD_CALIBRATION_CALLS: u32 = 1 << 16;

/// What a row is, for the sums.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A title method of a list, allocator or fence: counted, time sampled.
    Title,
    /// A title queue call, outside larp's stages: every call timed.
    Queue,
    /// A stage of larp's own: every call timed.
    Stage,
    /// A wait or host call of larp's own: every call timed.
    Wait,
    /// The calibration's own rows: never reported.
    Hidden,
}

macro_rules! rows {
    ($($id:ident => $kind:ident $name:literal,)*) => {
        /// A ranked row: a title method or a larp stage.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u16)]
        #[allow(dead_code)] // some rows exist only on some paths
        pub(crate) enum Row { $($id,)* }
        /// How many rows.
        pub(crate) const ROWS: usize = [$(stringify!($id)),*].len();
        /// Each row's name, as logged: stable keys.
        pub(crate) const NAMES: [&str; ROWS] = [$($name),*];
        /// Each row's kind.
        pub(crate) const KINDS: [Kind; ROWS] = [$(Kind::$kind),*];
    };
}

rows! {
    // The title's command lists (`crate::list`, slot order of METHODS, MORE_METHODS, NEWER_METHODS).
    ListQueryInterface => Title "list.QueryInterface",
    ListRelease => Title "list.Release",
    ListGetType => Title "list.GetType",
    ListClose => Title "list.Close",
    ListReset => Title "list.Reset",
    ListDrawInstanced => Title "list.DrawInstanced",
    ListDrawIndexedInstanced => Title "list.DrawIndexedInstanced",
    ListDispatch => Title "list.Dispatch",
    ListCopyBufferRegion => Title "list.CopyBufferRegion",
    ListCopyTextureRegion => Title "list.CopyTextureRegion",
    ListCopyResource => Title "list.CopyResource",
    ListResolveSubresource => Title "list.ResolveSubresource",
    ListIASetPrimitiveTopology => Title "list.IASetPrimitiveTopology",
    ListRSSetViewports => Title "list.RSSetViewports",
    ListRSSetScissorRects => Title "list.RSSetScissorRects",
    ListOMSetBlendFactor => Title "list.OMSetBlendFactor",
    ListOMSetStencilRef => Title "list.OMSetStencilRef",
    ListSetPipelineState => Title "list.SetPipelineState",
    ListResourceBarrier => Title "list.ResourceBarrier",
    ListSetDescriptorHeaps => Title "list.SetDescriptorHeaps",
    ListSetComputeRootSignature => Title "list.SetComputeRootSignature",
    ListSetGraphicsRootSignature => Title "list.SetGraphicsRootSignature",
    ListSetComputeRootDescriptorTable => Title "list.SetComputeRootDescriptorTable",
    ListSetGraphicsRootDescriptorTable => Title "list.SetGraphicsRootDescriptorTable",
    ListSetComputeRoot32BitConstant => Title "list.SetComputeRoot32BitConstant",
    ListSetGraphicsRoot32BitConstant => Title "list.SetGraphicsRoot32BitConstant",
    ListSetComputeRoot32BitConstants => Title "list.SetComputeRoot32BitConstants",
    ListSetGraphicsRoot32BitConstants => Title "list.SetGraphicsRoot32BitConstants",
    ListSetComputeRootConstantBufferView => Title "list.SetComputeRootConstantBufferView",
    ListSetGraphicsRootConstantBufferView => Title "list.SetGraphicsRootConstantBufferView",
    ListSetComputeRootShaderResourceView => Title "list.SetComputeRootShaderResourceView",
    ListSetGraphicsRootShaderResourceView => Title "list.SetGraphicsRootShaderResourceView",
    ListSetComputeRootUnorderedAccessView => Title "list.SetComputeRootUnorderedAccessView",
    ListSetGraphicsRootUnorderedAccessView => Title "list.SetGraphicsRootUnorderedAccessView",
    ListIASetIndexBuffer => Title "list.IASetIndexBuffer",
    ListIASetVertexBuffers => Title "list.IASetVertexBuffers",
    ListOMSetRenderTargets => Title "list.OMSetRenderTargets",
    ListClearDepthStencilView => Title "list.ClearDepthStencilView",
    ListClearRenderTargetView => Title "list.ClearRenderTargetView",
    ListSetMarker => Title "list.SetMarker",
    ListBeginEvent => Title "list.BeginEvent",
    ListEndEvent => Title "list.EndEvent",
    ListExecuteIndirect => Title "list.ExecuteIndirect",
    ListCopyMemoryX => Title "list.CopyMemoryX",
    ListOMSetDepthBounds => Title "list.OMSetDepthBounds",
    ListWriteValue32X => Title "list.WriteValue32X",
    ListWriteValue64X => Title "list.WriteValue64X",
    ListWaitValue32X => Title "list.WaitValue32X",
    ListWaitValue64X => Title "list.WaitValue64X",
    ListSetPixelShaderDepthOrderX => Title "list.SetPixelShaderDepthOrderX",
    ListCopyTextureRegionX => Title "list.CopyTextureRegionX",
    ListCopyResourceX => Title "list.CopyResourceX",
    ListRSSetShadingRate => Title "list.RSSetShadingRate",
    ListDispatchMesh => Title "list.DispatchMesh",
    ListBeginQuery => Title "list.BeginQuery",
    ListEndQuery => Title "list.EndQuery",
    ListResolveQueryData => Title "list.ResolveQueryData",
    ListDispatchX => Title "list.DispatchX",
    ListDispatchMeshX => Title "list.DispatchMeshX",
    ListDriverHintX => Title "list.DriverHintX",
    ListPipelineSyncCacheX => Title "list.PipelineSyncCacheX",
    ListPipelineSyncWaitX => Title "list.PipelineSyncWaitX",
    ListResetX => Title "list.ResetX",
    ListInsertGpuMarkerX => Title "list.InsertGpuMarkerX",
    ListInsertTimingMarkerX => Title "list.InsertTimingMarkerX",
    ListSetQuadSampleMaskX => Title "list.SetQuadSampleMaskX",
    ListBarrierGroupsX => Title "list.BarrierGroupsX",
    ListAllocateUploadX => Title "list.AllocateUploadX",
    AllocatorReset => Title "allocator.Reset",
    // The title's fences, CPU side (`crate::fence`).
    FenceGetCompletedValue => Title "fence.GetCompletedValue",
    FenceSetEventOnCompletion => Title "fence.SetEventOnCompletion",
    FenceSignal => Title "fence.Signal",
    // The title's queue calls, outside larp's stages (`crate::submitzones` places).
    QueueExecuteCommandLists => Queue "queue.ExecuteCommandLists",
    QueueSignal => Queue "queue.Signal",
    QueueWait => Queue "queue.Wait",
    QueuePresentX => Queue "queue.PresentX",
    // larp's stages of `Host::submit`, in order.
    SubmitLock => Stage "larp submit: the submission lock",
    SubmitPlan => Stage "larp submit: plan_card_order",
    SubmitBlocked => Stage "larp submit: late_blocked",
    SubmitSweep => Stage "larp submit: sweep",
    SubmitBegin => Stage "larp submit: make_waiting",
    SubmitAskOnce => Stage "larp submit: write-watch asking",
    SubmitSteps => Stage "larp submit: steps (copies, refreshes, fills)",
    SubmitPreludes => Stage "larp submit: preludes",
    SubmitFlush => Stage "larp submit: flushes",
    SubmitSnapshots => Stage "larp submit: snapshots",
    SubmitPiecesSend => Stage "larp submit: pieces_send",
    SubmitTextureSend => Stage "larp submit: texture_send",
    SubmitSmallSend => Stage "larp submit: small_send",
    SubmitCardBefore => Stage "larp submit: card_before",
    SubmitExecute => Stage "larp submit: execute and signal",
    SubmitAfter => Stage "larp submit: after the send",
    SubmitSync => Stage "larp submit: waited-for submission",
    // larp's places outside `Host::submit`.
    LateJoin => Stage "larp execute_late: join the line",
    LateMost => Stage "larp execute_late: wait under 256 lists",
    Land => Stage "larp land: lists reset",
    ReleaseHeld => Stage "larp release_held",
    FrameWait => Stage "larp frame event wait",
    // Waits and host calls inside the above.
    WaitLandings => Wait "larp wait: landings or the card",
    WaitLock => Wait "larp wait: the submission lock",
    HostCall => Wait "larp host D3D12 call",
    // The calibration's own.
    CalibrationTitle => Hidden "calibration: title guard",
    CalibrationZone => Hidden "calibration: zone",
}

const UNREAD: u8 = 0;
const OFF: u8 = 1;
const ON: u8 = 2;

static STATE: AtomicU8 = AtomicU8::new(UNREAD);
/// The calibrated empty timer pair, ns.
static EMPTY_PAIR_NS: AtomicU64 = AtomicU64::new(0);
/// The guard's own cost a title call (sampled ones included), in ns times 100.
static GUARD_CENTI_NS: AtomicU64 = AtomicU64::new(0);
/// A place's own cost (enter and leave), in ns times 100.
static ZONE_CENTI_NS: AtomicU64 = AtomicU64::new(0);

/// Whether `LARP_CMD_RANK=1`; the first call reads it (and calibrates).
#[inline(always)]
pub(crate) fn on() -> bool {
    match STATE.load(Relaxed) {
        ON => true,
        OFF => false,
        _ => init(),
    }
}

fn switch_is_on(value: Option<&OsStr>) -> bool {
    value.and_then(|v| v.to_str()).map(str::trim) == Some("1")
}

#[cold]
#[inline(never)]
fn init() -> bool {
    let wanted = switch_is_on(std::env::var_os(SWITCH).as_deref());
    if !wanted {
        if STATE
            .compare_exchange(UNREAD, OFF, Relaxed, Relaxed)
            .is_ok()
        {
            tracing::info!("command ranking: off ({SWITCH} is not 1; nothing counted or timed)");
        }
        return STATE.load(Relaxed) == ON;
    }
    let empty = calibrate_empty_pair(EMPTY_PAIRS);
    EMPTY_PAIR_NS.store(empty, Relaxed);
    let _ = base();
    if STATE
        .compare_exchange(UNREAD, ON, Relaxed, Relaxed)
        .is_err()
    {
        return STATE.load(Relaxed) == ON;
    }
    let (guard, zone) = calibrate_own_cost();
    GUARD_CENTI_NS.store((guard * 100.0) as u64, Relaxed);
    ZONE_CENTI_NS.store((zone * 100.0) as u64, Relaxed);
    tracing::info!(
        stride = STRIDE,
        empty_pair_ns = empty,
        "command ranking: on ({SWITCH}=1): title list, allocator and fence methods counted at every call and timed 1 in \
         {STRIDE} per thread and method, the title's queue calls and larp's stages timed at every call; net of an empty \
         timer pair of {empty} ns (median of {EMPTY_PAIRS}); the ranking's own cost: {guard:.1} ns a title call, \
         {zone:.1} ns a stage or place; a block every ~{WINDOW_SECS:.0} s"
    );
    true
}

/// The median of `pairs` empty timer pairs (an `Instant` read and its
/// `elapsed`, the pair each sample takes), in ns: what each sample is net of.
fn calibrate_empty_pair(pairs: usize) -> u64 {
    let mut ns: Vec<u64> = (0..pairs.max(1))
        .map(|_| {
            let started = std::hint::black_box(Instant::now());
            started.elapsed().as_nanos() as u64
        })
        .collect();
    ns.sort_unstable();
    ns[ns.len() / 2]
}

/// The ranking's own cost: ns a title call (the guard with an empty body,
/// its 1-in-[`STRIDE`] timed calls and flushes included) and ns a place
/// entered and left. On the calibration's hidden rows.
fn calibrate_own_cost() -> (f64, f64) {
    let started = Instant::now();
    for _ in 0..GUARD_CALIBRATION_CALLS {
        drop(std::hint::black_box(call(Row::CalibrationTitle)));
    }
    let guard = started.elapsed().as_nanos() as f64 / f64::from(GUARD_CALIBRATION_CALLS);
    let places = GUARD_CALIBRATION_CALLS / 16;
    let started = Instant::now();
    for _ in 0..places {
        drop(std::hint::black_box(enter(Row::CalibrationZone)));
    }
    let zone = started.elapsed().as_nanos() as f64 / f64::from(places);
    (guard, zone)
}

/// The clock places are timed on: ns since the switch was read.
fn base() -> Instant {
    static BASE: OnceLock<Instant> = OnceLock::new();
    *BASE.get_or_init(Instant::now)
}

fn now_ns() -> u64 {
    base().elapsed().as_nanos() as u64
}

// ---------------------------------------------------------------- pure parts

/// Whether the `seq`-th call (from 1) of a method on a thread is timed: the
/// first, then 1 in `stride` (so a method called less than `stride` times
/// still has a sample).
pub(crate) fn is_sampled(seq: u32, stride: u32) -> bool {
    stride <= 1 || seq % stride == 1
}

/// A sample's time net of what ran inside it in larp's places (`nested`,
/// timed there) and of the empty timer pair.
pub(crate) fn net_ns(raw: u64, nested: u64, empty_pair: u64) -> u64 {
    raw.saturating_sub(nested).saturating_sub(empty_pair)
}

/// All calls' time from the sampled ones: the samples' mean times the calls.
pub(crate) fn scale(sampled_ns: u64, sampled: u64, calls: u64) -> f64 {
    if sampled == 0 {
        return 0.0;
    }
    sampled_ns as f64 * calls as f64 / sampled as f64
}

/// A window: its seconds and frames.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Window {
    pub secs: f64,
    pub frames: u64,
}

impl Window {
    fn frames_f(&self) -> f64 {
        self.frames.max(1) as f64
    }
    /// ms a frame of wall time.
    pub fn frame_ms(&self) -> f64 {
        self.secs * 1e3 / self.frames_f()
    }
    pub fn fps(&self) -> f64 {
        if self.secs > 0.0 {
            self.frames as f64 / self.secs
        } else {
            0.0
        }
    }
    /// `total` a frame.
    pub fn per_frame(&self, total: f64) -> f64 {
        total / self.frames_f()
    }
    /// `ns` (a window's total) as ms a frame.
    pub fn ms_per_frame(&self, ns: f64) -> f64 {
        self.per_frame(ns) / 1e6
    }
}

/// A row of a window, its time scaled to all calls.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Ranked {
    pub name: &'static str,
    pub kind: Kind,
    pub calls: u64,
    pub ns: f64,
}

/// Sorted by time, the costliest first (then by calls, then by name, so the
/// order is stable).
pub(crate) fn rank(rows: &mut [Ranked]) {
    rows.sort_by(|a, b| {
        b.ns.total_cmp(&a.ns)
            .then(b.calls.cmp(&a.calls))
            .then(a.name.cmp(b.name))
    });
}

/// One ranked row's line.
pub(crate) fn row_line(rank: usize, row: &Ranked, w: Window) -> String {
    let ms = w.ms_per_frame(row.ns);
    let us_call = if row.calls > 0 {
        row.ns / 1e3 / row.calls as f64
    } else {
        0.0
    };
    let pct = if w.frame_ms() > 0.0 {
        ms * 100.0 / w.frame_ms()
    } else {
        0.0
    };
    format!(
        "command ranking {rank:>2}. {:<48} {:>9.1} calls/frame {:>8.3} ms/frame {:>10.2} µs/call {:>5.1}% of the frame",
        row.name,
        w.per_frame(row.calls as f64),
        ms,
        us_call,
        pct,
    )
}

/// A thread's figures in a window.
#[derive(Clone, Debug, PartialEq, Default)]
pub(crate) struct ThreadRow {
    /// OS thread id; 0 for the threads past [`MAX_THREADS`].
    pub tid: u32,
    pub calls: u64,
    pub lists: u64,
    /// Title methods' time (sampled, times [`STRIDE`]), ns.
    pub title_ns: f64,
    /// Queue calls', stages', waits' time, ns.
    pub larp_ns: f64,
    pub presents: bool,
}

/// The lists, submissions and threads line.
pub(crate) fn threads_line(
    w: Window,
    threads: &[ThreadRow],
    closes: u64,
    title_submits: u64,
    title_lists: u64,
    host_submits: u64,
) -> String {
    let mut threads: Vec<&ThreadRow> = threads
        .iter()
        .filter(|t| t.calls > 0 || t.larp_ns > 0.0)
        .collect();
    threads.sort_by(|a, b| {
        (b.title_ns + b.larp_ns)
            .total_cmp(&(a.title_ns + a.larp_ns))
            .then(a.tid.cmp(&b.tid))
    });
    let recording = threads.iter().filter(|t| t.lists > 0).count();
    let each = if title_submits > 0 {
        title_lists as f64 / title_submits as f64
    } else {
        0.0
    };
    let named: Vec<String> = threads
        .iter()
        .take(12)
        .map(|t| {
            let who = if t.tid == 0 {
                "others".to_owned()
            } else {
                format!("tid {}", t.tid)
            };
            format!(
                "{who}{}: {:.1} lists/f, {:.0} calls/f, {:.2} ms/f (title calls {:.2}, larp {:.2})",
                if t.presents { " (presents)" } else { "" },
                w.per_frame(t.lists as f64),
                w.per_frame(t.calls as f64),
                w.ms_per_frame(t.title_ns + t.larp_ns),
                w.ms_per_frame(t.title_ns),
                w.ms_per_frame(t.larp_ns),
            )
        })
        .collect();
    format!(
        "command ranking threads: {} threads with calls, {recording} recording lists; lists closed {:.1}/frame; title \
         submissions (queue.ExecuteCommandLists) {:.2}/frame with {each:.1} lists each ({:.1} lists/frame); larp host \
         submissions (Host::submit) {:.2}/frame; per thread: [{}]",
        threads.len(),
        w.per_frame(closes as f64),
        w.per_frame(title_submits as f64),
        w.per_frame(title_lists as f64),
        w.per_frame(host_submits as f64),
        named.join("; "),
    )
}

/// The block's lines: the head, the top rows, the sum, the threads, every
/// row's calls.
pub(crate) fn block(
    w: Window,
    mut rows: Vec<Ranked>,
    empty_pair: u64,
    own_ns: f64,
    present_thread_ns: Option<f64>,
    threads: String,
) -> Vec<String> {
    rows.retain(|r| r.kind != Kind::Hidden);
    rank(&mut rows);
    let frame_ms = w.frame_ms();
    let own_ms = w.ms_per_frame(own_ns);
    let mut lines = vec![format!(
        "command ranking ({SWITCH}=1, last ~5 s, per frame): {:.1} s, {} frames, {:.1} fps, {frame_ms:.2} ms/frame; title \
         methods timed 1 in {STRIDE} per thread and method and scaled to all calls, queue calls and larp stages every \
         call; net of an empty timer pair of {empty_pair} ns; the ranking's own cost ~{own_ms:.3} ms/frame ({:.2}%)",
        w.secs,
        w.frames,
        w.fps(),
        if frame_ms > 0.0 {
            own_ms * 100.0 / frame_ms
        } else {
            0.0
        },
    )];
    for (i, row) in rows.iter().filter(|r| r.ns > 0.0).take(TOP).enumerate() {
        lines.push(row_line(i + 1, row, w));
    }
    let sum = |kind: Kind| {
        w.ms_per_frame(
            rows.iter()
                .filter(|r| r.kind == kind)
                .map(|r| r.ns)
                .sum::<f64>(),
        )
    };
    let (title, queue, stages, waits) = (
        sum(Kind::Title),
        sum(Kind::Queue),
        sum(Kind::Stage),
        sum(Kind::Wait),
    );
    let all = title + queue + stages + waits;
    let present = present_thread_ns.map_or_else(
        || "the presenting thread: not seen".to_owned(),
        |ns| {
            let ms = w.ms_per_frame(ns);
            format!(
                "the presenting thread alone: {ms:.2} ms/frame measured, {:.2} ms/frame not covered there",
                (frame_ms - ms).max(0.0)
            )
        },
    );
    lines.push(format!(
        "command ranking sum: measured {all:.2} ms/frame over all threads (title list, allocator and fence methods \
         {title:.2}, title queue calls {queue:.2}, larp stages {stages:.2}, larp waits and host calls {waits:.2}) vs \
         {frame_ms:.2} ms/frame of wall time ({:.1}%; threads run side by side, so the sum may pass 100%); {present}",
        if frame_ms > 0.0 { all * 100.0 / frame_ms } else { 0.0 },
    ));
    lines.push(threads);
    let mut by_calls: Vec<&Ranked> = rows.iter().filter(|r| r.calls > 0).collect();
    by_calls.sort_by(|a, b| b.calls.cmp(&a.calls).then(a.name.cmp(b.name)));
    lines.push(format!(
        "command ranking calls/frame (every row with calls): {}",
        by_calls
            .iter()
            .map(|r| format!("{} {:.1}", r.name, w.per_frame(r.calls as f64)))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    lines
}

/// Exclusive timing of nested places on one thread: the running segment's
/// row and start, and the rows to go back to as places end. `sink` gets
/// `(row, ns, counted)`: a segment's time, or a call (`counted`, 0 ns).
#[derive(Clone, Copy)]
struct Zones {
    current: u16,
    started: u64,
    outer: [u16; MAX_DEPTH],
    depth: u8,
    /// Places entered past [`MAX_DEPTH`], not timed.
    overflow: u32,
    /// The thread's time in places so far, ns: what a timed title method
    /// takes off its own.
    spent: u64,
}

const NONE: u16 = u16::MAX;

impl Zones {
    const fn new() -> Self {
        Zones {
            current: NONE,
            started: 0,
            outer: [NONE; MAX_DEPTH],
            depth: 0,
            overflow: 0,
            spent: 0,
        }
    }

    fn close(&mut self, now: u64, sink: &mut dyn FnMut(u16, u64, bool)) {
        if self.current != NONE {
            let ns = now.saturating_sub(self.started);
            self.spent = self.spent.wrapping_add(ns);
            sink(self.current, ns, false);
            self.current = NONE;
        }
    }

    fn start(&mut self, row: u16, now: u64, sink: &mut dyn FnMut(u16, u64, bool)) {
        self.current = row;
        self.started = now;
        sink(row, 0, true);
    }

    /// A place entered: what ran stops, the place runs until [`Zones::leave`].
    fn enter(&mut self, row: u16, now: u64, sink: &mut dyn FnMut(u16, u64, bool)) {
        if self.overflow > 0 || self.depth as usize >= MAX_DEPTH {
            self.overflow += 1;
            return;
        }
        let was = self.current;
        self.close(now, sink);
        self.outer[self.depth as usize] = was;
        self.depth += 1;
        self.start(row, now, sink);
    }

    /// The next stage of the place open now.
    fn to(&mut self, row: u16, now: u64, sink: &mut dyn FnMut(u16, u64, bool)) {
        if self.depth == 0 || self.overflow > 0 {
            return;
        }
        self.close(now, sink);
        self.start(row, now, sink);
    }

    /// The place open now ends; what it interrupted goes on.
    fn leave(&mut self, now: u64, sink: &mut dyn FnMut(u16, u64, bool)) {
        if self.overflow > 0 {
            self.overflow -= 1;
            return;
        }
        if self.depth == 0 {
            return;
        }
        self.close(now, sink);
        self.depth -= 1;
        let resume = self.outer[self.depth as usize];
        if resume != NONE {
            self.current = resume;
            self.started = now;
        }
    }
}

// ------------------------------------------------------------ the counting

/// A thread's counts since its last flush.
struct Local {
    /// Calls of each row on this thread, never reset: the sampling sequence.
    seq: [u32; ROWS],
    /// `seq` at the last flush.
    flushed: [u32; ROWS],
    sampled: [u32; ROWS],
    ns: [u64; ROWS],
    pending: u32,
    slot: u8,
    zones: Zones,
}

const NO_SLOT: u8 = u8::MAX;

impl Local {
    const fn new() -> Self {
        Local {
            seq: [0; ROWS],
            flushed: [0; ROWS],
            sampled: [0; ROWS],
            ns: [0; ROWS],
            pending: 0,
            slot: NO_SLOT,
            zones: Zones::new(),
        }
    }

    fn slot(&mut self) -> usize {
        if self.slot == NO_SLOT {
            let s = THREAD_COUNT.fetch_add(1, Relaxed).min(MAX_THREADS - 1);
            if s < MAX_THREADS - 1 {
                // SAFETY: a plain query.
                THREAD_TID[s].store(
                    unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() },
                    Relaxed,
                );
            }
            self.slot = s as u8;
        }
        usize::from(self.slot)
    }

    /// This thread's title counts into the shared totals.
    fn flush(&mut self) {
        let slot = self.slot();
        let (mut calls_sum, mut title_ns) = (0u64, 0u64);
        for i in 0..ROWS {
            let calls = self.seq[i].wrapping_sub(self.flushed[i]);
            if calls == 0 && self.sampled[i] == 0 {
                continue;
            }
            self.flushed[i] = self.seq[i];
            let (sampled, ns) = (
                std::mem::take(&mut self.sampled[i]),
                std::mem::take(&mut self.ns[i]),
            );
            if KINDS[i] == Kind::Hidden {
                continue;
            }
            CALLS[i].fetch_add(u64::from(calls), Relaxed);
            SAMPLED[i].fetch_add(u64::from(sampled), Relaxed);
            NS[i].fetch_add(ns, Relaxed);
            calls_sum += u64::from(calls);
            title_ns += ns.saturating_mul(u64::from(STRIDE));
            if i == Row::ListClose as usize {
                THREAD_LISTS[slot].fetch_add(u64::from(calls), Relaxed);
            }
        }
        self.pending = 0;
        THREAD_CALLS[slot].fetch_add(calls_sum, Relaxed);
        THREAD_TITLE_NS[slot].fetch_add(title_ns, Relaxed);
    }
}

thread_local! {
    /// No `Drop`, so a const thread-local with no registration: each access
    /// is the thread's TLS slot.
    static LOCAL: UnsafeCell<Local> = const { UnsafeCell::new(Local::new()) };
}

/// `f` on this thread's counts. The one way in: nothing `f` is given here
/// (the counts, [`Local::flush`], [`record`]) comes back to [`LOCAL`], so
/// the `&mut` is the only one alive.
#[inline(always)]
fn with_local<R>(f: impl FnOnce(&mut Local) -> R) -> R {
    // SAFETY: one thread's own cell, no re-entry (above).
    LOCAL.with(|l| f(unsafe { &mut *l.get() }))
}

static CALLS: [AtomicU64; ROWS] = [const { AtomicU64::new(0) }; ROWS];
static SAMPLED: [AtomicU64; ROWS] = [const { AtomicU64::new(0) }; ROWS];
static NS: [AtomicU64; ROWS] = [const { AtomicU64::new(0) }; ROWS];
static THREAD_COUNT: AtomicUsize = AtomicUsize::new(0);
static THREAD_TID: [AtomicU32; MAX_THREADS] = [const { AtomicU32::new(0) }; MAX_THREADS];
static THREAD_CALLS: [AtomicU64; MAX_THREADS] = [const { AtomicU64::new(0) }; MAX_THREADS];
static THREAD_LISTS: [AtomicU64; MAX_THREADS] = [const { AtomicU64::new(0) }; MAX_THREADS];
static THREAD_TITLE_NS: [AtomicU64; MAX_THREADS] = [const { AtomicU64::new(0) }; MAX_THREADS];
static THREAD_LARP_NS: [AtomicU64; MAX_THREADS] = [const { AtomicU64::new(0) }; MAX_THREADS];
/// The title's lists submitted (`queue.ExecuteCommandLists`' counts).
static TITLE_LISTS: AtomicU64 = AtomicU64::new(0);

/// A title method's guard: times its call when it is sampled.
#[must_use]
pub(crate) struct Guard(Option<Timed>);

struct Timed {
    row: u16,
    spent_at: u64,
    started: Instant,
}

/// At a title method's entry: counts it, and times it 1 call in [`STRIDE`]
/// (per thread and method) until the guard goes. Off: one relaxed load.
#[inline(always)]
pub(crate) fn call(row: Row) -> Guard {
    if !on() {
        return Guard(None);
    }
    counted(row as u16)
}

/// The count, inlined at each method (its row a constant there); the
/// timed call and the flush out of line.
#[inline(always)]
fn counted(row: u16) -> Guard {
    with_local(|l| {
        // Inside larp's own places: larp's call, its time is the place's.
        if l.zones.depth != 0 || l.zones.overflow != 0 {
            return Guard(None);
        }
        let i = usize::from(row);
        let seq = l.seq[i].wrapping_add(1);
        l.seq[i] = seq;
        l.pending += 1;
        if is_sampled(seq, STRIDE) || l.pending >= FLUSH_EVERY {
            return counted_slow(l, row, seq);
        }
        Guard(None)
    })
}

#[cold]
#[inline(never)]
fn counted_slow(l: &mut Local, row: u16, seq: u32) -> Guard {
    if l.pending >= FLUSH_EVERY {
        l.flush();
    }
    if !is_sampled(seq, STRIDE) {
        return Guard(None);
    }
    let spent_at = l.zones.spent;
    Guard(Some(Timed {
        row,
        spent_at,
        started: Instant::now(),
    }))
}

impl Drop for Guard {
    #[inline(always)]
    fn drop(&mut self) {
        if let Some(t) = self.0.take() {
            finish(t);
        }
    }
}

#[inline(never)]
fn finish(t: Timed) {
    let raw = t.started.elapsed().as_nanos() as u64;
    with_local(|l| {
        let nested = l.zones.spent.wrapping_sub(t.spent_at);
        let net = net_ns(raw, nested, EMPTY_PAIR_NS.load(Relaxed));
        let i = usize::from(t.row);
        l.sampled[i] += 1;
        l.ns[i] = l.ns[i].saturating_add(net);
    });
}

/// A larp place's guard (`crate::submitzones`): the place runs until it goes.
#[must_use]
pub(crate) struct Place(bool);

fn record(slot: usize, row: u16, ns: u64, counted: bool) {
    let i = usize::from(row);
    if counted {
        CALLS[i].fetch_add(1, Relaxed);
    }
    if ns > 0 {
        let net = ns.saturating_sub(EMPTY_PAIR_NS.load(Relaxed) / 2);
        NS[i].fetch_add(net, Relaxed);
        if KINDS[i] != Kind::Hidden {
            THREAD_LARP_NS[slot].fetch_add(net, Relaxed);
        }
    }
}

/// `f` on this thread's places, its segments recorded.
fn zones(f: impl FnOnce(&mut Zones, &mut dyn FnMut(u16, u64, bool))) {
    with_local(|l| {
        let slot = l.slot();
        let mut sink = |row, ns, counted| record(slot, row, ns, counted);
        f(&mut l.zones, &mut sink);
    });
}

/// A place entered (a queue call, a stage that is a place, a wait, a host
/// call): what ran on the thread stops until the guard goes.
#[inline]
pub(crate) fn enter(row: Row) -> Place {
    if !on() {
        return Place(false);
    }
    let now = now_ns();
    zones(|z, sink| z.enter(row as u16, now, sink));
    Place(true)
}

/// The next stage of the place open now (`crate::submitzones::to`).
#[inline]
pub(crate) fn to(row: Row) {
    if !on() {
        return;
    }
    let now = now_ns();
    zones(|z, sink| z.to(row as u16, now, sink));
}

impl Drop for Place {
    fn drop(&mut self) {
        if self.0 {
            let now = now_ns();
            zones(|z, sink| z.leave(now, sink));
        }
    }
}

/// The title's `ExecuteCommandLists` of `count` lists.
#[inline]
pub(crate) fn submitted(count: u32) {
    if on() {
        TITLE_LISTS.fetch_add(u64::from(count), Relaxed);
    }
}

// --------------------------------------------------------------- the window

struct WindowState {
    started: Option<Instant>,
    frames: u64,
}

static WINDOW: Mutex<WindowState> = Mutex::new(WindowState {
    started: None,
    frames: 0,
});

/// At each presented frame (`Meter::frame_at`): every ~5 s, the block.
pub(crate) fn frame() {
    if !on() {
        return;
    }
    let now = Instant::now();
    let closed = {
        let mut w = WINDOW.lock().unwrap_or_else(|e| e.into_inner());
        w.frames += 1;
        let begun = w.started;
        match begun {
            None => {
                // The first window starts here: what came before is dropped.
                w.started = Some(now);
                w.frames = 0;
                drop(w);
                let _ = take();
                None
            }
            Some(started) if now.duration_since(started).as_secs_f64() >= WINDOW_SECS => {
                let frames = std::mem::take(&mut w.frames);
                w.started = Some(now);
                Some(Window {
                    secs: now.duration_since(started).as_secs_f64(),
                    frames,
                })
            }
            Some(_) => None,
        }
    };
    let Some(window) = closed else {
        return;
    };
    let present_slot = with_local(|l| {
        l.flush();
        l.slot()
    });
    for line in report(window, present_slot) {
        tracing::info!("{line}");
    }
}

/// What the window counted, taken (set to 0).
struct Taken {
    rows: Vec<(u64, u64, u64)>,
    threads: Vec<(u32, u64, u64, u64, u64)>,
    lists: u64,
}

fn take() -> Taken {
    let rows = (0..ROWS)
        .map(|i| {
            (
                CALLS[i].swap(0, Relaxed),
                SAMPLED[i].swap(0, Relaxed),
                NS[i].swap(0, Relaxed),
            )
        })
        .collect();
    let threads = (0..THREAD_COUNT.load(Relaxed).min(MAX_THREADS))
        .map(|s| {
            (
                THREAD_TID[s].load(Relaxed),
                THREAD_CALLS[s].swap(0, Relaxed),
                THREAD_LISTS[s].swap(0, Relaxed),
                THREAD_TITLE_NS[s].swap(0, Relaxed),
                THREAD_LARP_NS[s].swap(0, Relaxed),
            )
        })
        .collect();
    Taken {
        rows,
        threads,
        lists: TITLE_LISTS.swap(0, Relaxed),
    }
}

/// The block of a closed window.
fn report(w: Window, present_slot: usize) -> Vec<String> {
    let t = take();
    let rows: Vec<Ranked> = t
        .rows
        .iter()
        .enumerate()
        .map(|(i, &(calls, sampled, ns))| Ranked {
            name: NAMES[i],
            kind: KINDS[i],
            calls,
            ns: if KINDS[i] == Kind::Title {
                scale(ns, sampled, calls)
            } else {
                ns as f64
            },
        })
        .collect();
    let threads: Vec<ThreadRow> = t
        .threads
        .iter()
        .enumerate()
        .map(|(s, &(tid, calls, lists, title_ns, larp_ns))| ThreadRow {
            tid: if s == MAX_THREADS - 1 { 0 } else { tid },
            calls,
            lists,
            title_ns: title_ns as f64,
            larp_ns: larp_ns as f64,
            presents: s == present_slot,
        })
        .collect();
    let present_ns = threads
        .iter()
        .find(|t| t.presents)
        .map(|t| t.title_ns + t.larp_ns);
    let count = |row: Row| t.rows[row as usize].0;
    let closes = count(Row::ListClose);
    let title_submits = count(Row::QueueExecuteCommandLists);
    let host_submits = count(Row::SubmitLock);
    let title_calls: u64 = rows
        .iter()
        .filter(|r| r.kind == Kind::Title)
        .map(|r| r.calls)
        .sum();
    let places: u64 = rows
        .iter()
        .filter(|r| matches!(r.kind, Kind::Queue | Kind::Stage | Kind::Wait))
        .map(|r| r.calls)
        .sum();
    let own_ns = title_calls as f64 * GUARD_CENTI_NS.load(Relaxed) as f64 / 100.0
        + places as f64 * ZONE_CENTI_NS.load(Relaxed) as f64 / 100.0;
    let threads = threads_line(w, &threads, closes, title_submits, t.lists, host_submits);
    block(
        w,
        rows,
        EMPTY_PAIR_NS.load(Relaxed),
        own_ns,
        present_ns,
        threads,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_is_exactly_one() {
        assert!(!switch_is_on(None));
        assert!(!switch_is_on(Some(OsStr::new(""))));
        assert!(!switch_is_on(Some(OsStr::new("0"))));
        assert!(!switch_is_on(Some(OsStr::new("true"))));
        assert!(switch_is_on(Some(OsStr::new("1"))));
        assert!(switch_is_on(Some(OsStr::new(" 1 "))));
        assert_eq!(SWITCH, "LARP_CMD_RANK");
    }

    #[test]
    fn names_are_unique_and_stable() {
        let mut seen = std::collections::HashSet::new();
        for name in NAMES {
            assert!(seen.insert(name), "{name} twice");
        }
        assert_eq!(
            NAMES[Row::ListDrawIndexedInstanced as usize],
            "list.DrawIndexedInstanced"
        );
        assert_eq!(
            NAMES[Row::QueueExecuteCommandLists as usize],
            "queue.ExecuteCommandLists"
        );
        assert_eq!(
            NAMES[Row::SubmitSteps as usize],
            "larp submit: steps (copies, refreshes, fills)"
        );
        assert_eq!(KINDS[Row::ListClose as usize], Kind::Title);
        assert_eq!(KINDS[Row::QueuePresentX as usize], Kind::Queue);
        assert_eq!(KINDS[Row::HostCall as usize], Kind::Wait);
    }

    #[test]
    fn sampling_takes_the_first_then_one_in_stride() {
        let timed: Vec<u32> = (1..=200).filter(|&s| is_sampled(s, 64)).collect();
        assert_eq!(timed, [1, 65, 129, 193]);
        assert!((1..10).all(|s| is_sampled(s, 1)));
        // A wrapped sequence stays 1 in 64 (2^32 is a multiple of 64).
        assert!(is_sampled(u32::MAX.wrapping_add(2), 64));
        // 64 000 calls: 1000 samples.
        assert_eq!(
            (1..=64_000).filter(|&s| is_sampled(s, STRIDE)).count(),
            1000
        );
    }

    #[test]
    fn scale_up_from_samples() {
        // 1000 samples of 2 µs each for 64 000 calls: 128 ms.
        assert_eq!(scale(2_000_000, 1000, 64_000), 128_000_000.0);
        assert_eq!(scale(5, 0, 100), 0.0);
        assert_eq!(scale(0, 3, 100), 0.0);
        // One sample of a method called 10 times stands for all 10.
        assert_eq!(scale(700, 1, 10), 7000.0);
    }

    #[test]
    fn net_of_the_empty_pair_and_nested_places() {
        assert_eq!(net_ns(1_000, 0, 25), 975);
        assert_eq!(net_ns(1_000, 400, 25), 575);
        assert_eq!(net_ns(20, 0, 25), 0);
        assert_eq!(net_ns(100, 200, 25), 0);
        let empty = calibrate_empty_pair(256);
        assert!(empty < 10_000, "an empty pair of {empty} ns");
    }

    #[test]
    fn window_math() {
        let w = Window {
            secs: 5.0,
            frames: 200,
        };
        assert!((w.fps() - 40.0).abs() < 1e-9);
        assert!((w.frame_ms() - 25.0).abs() < 1e-9);
        assert!((w.per_frame(1000.0) - 5.0).abs() < 1e-9);
        // 2e9 ns in the window: 10 ms a frame.
        assert!((w.ms_per_frame(2e9) - 10.0).abs() < 1e-9);
        let empty = Window {
            secs: 0.0,
            frames: 0,
        };
        assert_eq!(empty.fps(), 0.0);
        assert_eq!(empty.per_frame(3.0), 3.0);
    }

    fn row(name: &'static str, kind: Kind, calls: u64, ns: f64) -> Ranked {
        Ranked {
            name,
            kind,
            calls,
            ns,
        }
    }

    #[test]
    fn ranking_sorts_by_time_then_calls_then_name() {
        let mut rows = vec![
            row("b", Kind::Title, 10, 5.0),
            row("a", Kind::Title, 10, 5.0),
            row("c", Kind::Stage, 1, 9.0),
            row("d", Kind::Title, 99, 5.0),
            row("e", Kind::Title, 0, 0.0),
        ];
        rank(&mut rows);
        let names: Vec<&str> = rows.iter().map(|r| r.name).collect();
        assert_eq!(names, ["c", "d", "a", "b", "e"]);
    }

    #[test]
    fn row_line_format() {
        let w = Window {
            secs: 5.0,
            frames: 200,
        };
        // 2000 calls/frame, 4 ms/frame: 2 µs/call, 16% of 25 ms.
        let r = row(
            "list.DrawIndexedInstanced",
            Kind::Title,
            400_000,
            800_000_000.0,
        );
        let line = row_line(1, &r, w);
        assert!(
            line.starts_with("command ranking  1. list.DrawIndexedInstanced "),
            "{line}"
        );
        for part in [
            "2000.0 calls/frame",
            " 4.000 ms/frame",
            " 2.00 µs/call",
            " 16.0% of the frame",
        ] {
            assert!(line.contains(part), "{part} in {line}");
        }
        // Columns line up whatever the name and rank.
        let other = row_line(12, &row("larp host D3D12 call", Kind::Wait, 2, 3.0), w);
        assert_eq!(
            line.find("calls/frame"),
            other.find("calls/frame"),
            "{line}\n{other}"
        );
        assert_eq!(
            line.find("ms/frame"),
            other.find("ms/frame"),
            "{line}\n{other}"
        );
    }

    #[test]
    fn block_lines() {
        let w = Window {
            secs: 5.0,
            frames: 200,
        };
        let mut rows: Vec<Ranked> = (0..30)
            .map(|i| row(NAMES[i], KINDS[i], 1000 + i as u64, (i as f64 + 1.0) * 2e6))
            .collect();
        rows.push(row(
            "larp submit: steps (copies, refreshes, fills)",
            Kind::Stage,
            600,
            1e9,
        ));
        rows.push(row("calibration: zone", Kind::Hidden, 1, 1e12));
        let lines = block(
            w,
            rows,
            25,
            2e6,
            Some(3e9),
            "command ranking threads: x".to_owned(),
        );
        assert!(lines[0].starts_with("command ranking (LARP_CMD_RANK=1, last ~5 s, per frame): 5.0 s, 200 frames, 40.0 fps, 25.00 ms/frame"), "{}", lines[0]);
        assert!(
            lines[0].ends_with("own cost ~0.010 ms/frame (0.04%)"),
            "{}",
            lines[0]
        );
        // The head, 20 rows, the sum, the threads, the calls.
        assert_eq!(lines.len(), 1 + TOP + 3);
        assert!(
            lines[1].contains("1. larp submit: steps (copies, refreshes, fills)"),
            "{}",
            lines[1]
        );
        assert!(lines[1].contains("5.000 ms/frame"), "{}", lines[1]);
        assert!(
            lines[2].contains(" 2. ") && lines[2].contains(NAMES[29]),
            "{}",
            lines[2]
        );
        let sum = &lines[1 + TOP];
        // Title rows 930e6 ns in all (/ 200 frames = 4.65 ms) + the stage's 5 ms.
        assert!(
            sum.starts_with("command ranking sum: measured 9.65 ms/frame"),
            "{sum}"
        );
        assert!(
            sum.contains("title list, allocator and fence methods 4.65"),
            "{sum}"
        );
        assert!(sum.contains("larp stages 5.00"), "{sum}");
        assert!(
            sum.contains("vs 25.00 ms/frame of wall time (38.6%"),
            "{sum}"
        );
        assert!(sum.ends_with("the presenting thread alone: 15.00 ms/frame measured, 10.00 ms/frame not covered there"), "{sum}");
        assert_eq!(lines[2 + TOP], "command ranking threads: x");
        assert!(
            lines[3 + TOP].starts_with("command ranking calls/frame (every row with calls): "),
            "{}",
            lines[3 + TOP]
        );
        assert!(!lines.iter().any(|l| l.contains("calibration")));
    }

    #[test]
    fn threads_line_format() {
        let w = Window {
            secs: 5.0,
            frames: 100,
        };
        let threads = [
            ThreadRow {
                tid: 7,
                calls: 50_000,
                lists: 3_000,
                title_ns: 2e8,
                larp_ns: 0.0,
                presents: false,
            },
            ThreadRow {
                tid: 9,
                calls: 100,
                lists: 0,
                title_ns: 0.0,
                larp_ns: 5e8,
                presents: true,
            },
            ThreadRow {
                tid: 11,
                calls: 0,
                lists: 0,
                title_ns: 0.0,
                larp_ns: 0.0,
                presents: false,
            },
        ];
        let line = threads_line(w, &threads, 7_100, 150, 7_100, 150);
        assert_eq!(
            line,
            "command ranking threads: 2 threads with calls, 1 recording lists; lists closed 71.0/frame; title \
             submissions (queue.ExecuteCommandLists) 1.50/frame with 47.3 lists each (71.0 lists/frame); larp host \
             submissions (Host::submit) 1.50/frame; per thread: [tid 9 (presents): 0.0 lists/f, 1 calls/f, 5.00 ms/f \
             (title calls 0.00, larp 5.00); tid 7: 30.0 lists/f, 500 calls/f, 2.00 ms/f (title calls 2.00, larp 0.00)]"
        );
    }

    /// Sinks a [`Zones`]' segments into `(row, ns, counted)` triples.
    fn run(steps: &[(&str, u16, u64)]) -> (Vec<(u16, u64, bool)>, Zones) {
        let mut z = Zones::new();
        let mut out = Vec::new();
        for &(what, row, now) in steps {
            let mut sink = |r: u16, ns: u64, c: bool| out.push((r, ns, c));
            match what {
                "enter" => z.enter(row, now, &mut sink),
                "to" => z.to(row, now, &mut sink),
                _ => z.leave(now, &mut sink),
            }
        }
        (out, z)
    }

    #[test]
    fn places_are_exclusive_and_resume() {
        // The title's ExecuteCommandLists (1) from 0 to 100; the submission (2)
        // from 10, its stage 3 from 30; a host call (4) from 40 to 45;
        // submission ends at 60; the queue call goes on until 100.
        let (out, z) = run(&[
            ("enter", 1, 0),
            ("enter", 2, 10),
            ("to", 3, 30),
            ("enter", 4, 40),
            ("leave", 0, 45),
            ("leave", 0, 60),
            ("leave", 0, 100),
        ]);
        let mut ns = std::collections::BTreeMap::<u16, u64>::new();
        let mut calls = std::collections::BTreeMap::<u16, u64>::new();
        for &(r, n, c) in &out {
            *ns.entry(r).or_default() += n;
            *calls.entry(r).or_default() += u64::from(c);
        }
        assert_eq!(ns[&1], 10 + 40, "the queue call outside the submission");
        assert_eq!(ns[&2], 20, "the submission's first stage");
        assert_eq!(ns[&3], 10 + 15, "stage 3, around the host call");
        assert_eq!(ns[&4], 5, "the host call");
        assert_eq!(
            calls.values().sum::<u64>(),
            4,
            "one call each, resumes not counted"
        );
        assert_eq!(
            ns.values().sum::<u64>(),
            100,
            "the segments cover the time once"
        );
        assert_eq!(z.spent, 100);
        assert_eq!(z.depth, 0);
        assert_eq!(z.current, NONE);
    }

    #[test]
    fn a_stage_with_no_place_open_is_ignored_and_depth_is_bounded() {
        let (out, z) = run(&[("to", 3, 5), ("leave", 0, 9)]);
        assert!(out.is_empty());
        assert_eq!(z.depth, 0);
        let mut steps: Vec<(&str, u16, u64)> = (0..MAX_DEPTH as u64 + 3)
            .map(|i| ("enter", i as u16, i))
            .collect();
        steps.extend((0..MAX_DEPTH as u64 + 3).map(|i| ("leave", 0, 100 + i)));
        let (out, z) = run(&steps);
        assert_eq!(z.depth, 0);
        assert_eq!(z.overflow, 0);
        assert_eq!(out.iter().filter(|o| o.2).count(), MAX_DEPTH);
    }

    /// The overhead check: with the switch on, a title call's guard (its
    /// count, its 1-in-64 timing, its flushes) costs a few ns. The figure is
    /// printed (`--nocapture`); the bound is loose for a loaded machine.
    #[test]
    fn the_guard_is_cheap() {
        STATE.store(ON, Relaxed);
        EMPTY_PAIR_NS.store(calibrate_empty_pair(1024), Relaxed);
        let calls = 1u32 << 20;
        let started = Instant::now();
        for _ in 0..calls {
            drop(std::hint::black_box(counted(Row::CalibrationTitle as u16)));
        }
        let per_call = started.elapsed().as_nanos() as f64 / f64::from(calls);
        let (guard, zone) = calibrate_own_cost();
        // A street frame: ~60 000 title calls and ~400 places, 26 ms.
        let frame_ms = (60_000.0 * per_call + 400.0 * zone) / 1e6;
        println!(
            "command ranking overhead: {per_call:.1} ns a title call ({guard:.1} ns calibrated), {zone:.1} ns a place; \
             a frame of 60 000 calls and 400 places: {frame_ms:.3} ms = {:.2}% of 26 ms",
            frame_ms * 100.0 / 26.0
        );
        assert!(per_call < 60.0, "{per_call} ns a call");
    }
}
