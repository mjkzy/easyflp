use crate::flp::{op, Event, Flp, Payload};
use crate::info;

pub struct Outcome {
    pub flp: Flp,
    pub notes: Vec<String>,
    pub warnings: Vec<String>,
}

pub const FL20_VERSION: &str = "20.8.4.2576";
pub const FL20_BUILD: u32 = 2576;

/* 20.8's registration blob is 50 bytes. newer versions write a 10-byte stand-in,
   and whether 20.8 accepts that is untested — so we ship the verified 50-byte one. */
const FL20_REGISTRATION: [u8; 50] = [
    0x70, 0x00, 0x62, 0x00, 0x63, 0x00, 0x6B, 0x00, 0x65, 0x00, 0x67, 0x00, 0x5F, 0x00, 0x5B,
    0x00, 0x5E, 0x00, 0x56, 0x00, 0x52, 0x00, 0x5D, 0x00, 0x57, 0x00, 0x58, 0x00, 0x5B, 0x00,
    0x61, 0x00, 0x3D, 0x00, 0x41, 0x00, 0x3B, 0x00, 0x40, 0x00, 0x3A, 0x00, 0x39, 0x00, 0x35,
    0x00, 0x39, 0x00, 0x00, 0x00,
];

/* opcodes 20.8 never writes. derived by byte-diffing the same project saved by 20.8.4 and 25.1.4,
   plus 0xAC (25's fixed-3-byte event). 0x68 is absent on purpose: it converts to 0x16 before
   deletion would apply. 0xD8 was here until two genuine 20.8.4.2576 saves proved it is a
   v20-era event (see FORMAT.md). 0x1A and 0xA0 to 0xA2 hold the pattern loops; the oldest saves
   with them are 20.99.3000. */
const POST_FL20_OPS: [u8; 32] = [
    0x1A, 0x29, 0x2A, 0x2B, 0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32, 0x33, 0x34, 0x65, 0x67,
    0xA0, 0xA1, 0xA2, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xC0, 0xF2, 0xF3, 0xFB,
    0xFC, 0xFD,
];
const PATTERN_LOOP: u8 = 0x1A;
const CHANNEL_LOOP: u8 = 0xA0;

/* every opcode observed in a 20.8 save, plus 20-era events our truth file happens not to use
   (0x0F channel zip flag, 0x19 and 0x48 pattern fields, 0x5E layer child, 0x5F insert icon, 0x87
   and 0x8E sampler root note and fine tune, 0x95/0xCC insert colour+name, 0xC1 pattern name, 0xD2
   TS404 parameters, 0xE6 input name, 0xEF lane name, 0xD0 legacy notes). leftovers outside this
   set are reported, never deleted. */
pub const FL20_KNOWN_OPS: [u8; 111] = [
    0x00, 0x09, 0x0A, 0x0B, 0x0F, 0x11, 0x12, 0x14, 0x15, 0x16, 0x17, 0x19, 0x1C, 0x1D, 0x1E,
    0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x28, 0x40, 0x41, 0x43, 0x45, 0x46,
    0x47, 0x48, 0x4A, 0x4B, 0x4C, 0x50, 0x53, 0x55, 0x56, 0x59, 0x5E, 0x5F, 0x61, 0x62, 0x63,
    0x64, 0x80, 0x83, 0x84, 0x85, 0x87, 0x8A, 0x8B, 0x8E, 0x8F, 0x90, 0x91, 0x92, 0x93, 0x94,
    0x95, 0x96, 0x9A, 0x9B, 0x9C, 0x9D, 0x9E, 0x9F, 0xA4, 0xC1, 0xC2, 0xC3, 0xC4, 0xC5, 0xC7,
    0xC8, 0xC9, 0xCA, 0xCB, 0xCC, 0xCD, 0xCE, 0xCF, 0xD0, 0xD1, 0xD2, 0xD4, 0xD5, 0xD7, 0xD8,
    0xD9, 0xDA, 0xDB, 0xDD, 0xDF, 0xE0, 0xE1, 0xE2, 0xE3, 0xE4, 0xE5, 0xE6, 0xE7, 0xE9, 0xEA,
    0xEB, 0xEC, 0xED, 0xEE, 0xEF, 0xF1,
];

/* the structural differences between the stream a 25/26 save holds and the stream an older
   target version writes. every field rests on the evidence that FORMAT.md lists for its
   target. one pass (`retarget`) applies a layout; profile post-passes handle plugin states. */
pub struct Layout {
    pub label: &'static str,
    pub full_label: &'static str,
    pub major: u32,
    pub version: &'static str,
    pub build: u32,
    pub registration: &'static [u8],
    pub delete_ops: &'static [u8],
    pub known_extra_ops: &'static [u8],
    pub clip_size: usize,
    pub d7_len: usize,
    pub lane_len: usize,
    pub wrapper_state: u32,
    pub stretch_f32: bool,
    pub pattern_markers: bool,
    pub emulate_fades: bool,
    pub reconcile_end_trims: bool,
    pub header_a9: Option<u32>,
}

pub const FL208: Layout = Layout {
    label: "v20",
    full_label: "v20.8",
    major: 20,
    version: FL20_VERSION,
    build: FL20_BUILD,
    registration: &FL20_REGISTRATION,
    delete_ops: &POST_FL20_OPS,
    known_extra_ops: &[],
    clip_size: 32,
    d7_len: 158,
    lane_len: 66,
    wrapper_state: 10,
    stretch_f32: false,
    pattern_markers: false,
    emulate_fades: true,
    reconcile_end_trims: true,
    header_a9: None,
};

/* 21.2 and 24.2 write this 10-byte registration stand-in in 53 of 66 corpus saves. */
const REGISTRATION_STAND_IN: [u8; 10] = [0x20, 0x00, 0x20, 0x00, 0x20, 0x00, 0x20, 0x00, 0x00, 0x00];

/* opcodes that 25.x and 26.x saves hold and that no 24.2 save in the corpus holds. */
const POST_FL24_OPS: [u8; 10] = [0x33, 0x34, 0x67, 0xAA, 0xAB, 0xAC, 0xC0, 0xFB, 0xFC, 0xFD];

/* the POST_FL24_OPS set plus the opcodes that 24.2 saves hold and no 21.2.3 save holds. */
const POST_FL21_OPS: [u8; 14] = [
    0x30, 0x31, 0x32, 0x33, 0x34, 0x67, 0xA9, 0xAA, 0xAB, 0xAC, 0xC0, 0xFB, 0xFC, 0xFD,
];

const FL24_EXTRA_OPS: [u8; 22] = [
    0x1A, 0x29, 0x2A, 0x2B, 0x2C, 0x2D, 0x2E, 0x2F, 0x30, 0x31, 0x32, 0x65, 0xA0, 0xA1, 0xA2,
    0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xF2, 0xF3,
];

const FL21_EXTRA_OPS: [u8; 18] = [
    0x1A, 0x29, 0x2A, 0x2B, 0x2C, 0x2D, 0x2E, 0x2F, 0x65, 0xA0, 0xA1, 0xA2, 0xA5, 0xA6, 0xA7,
    0xA8, 0xF2, 0xF3,
];

pub const FL24_VERSION: &str = "24.2.2.4597";
pub const FL21_VERSION: &str = "21.2.3.4004";

/* 24.2 stores the sampler stretch time as f32 and keeps the 70-byte lane record. its 0xA9
   header event holds 5 (25 writes 7, 26 writes 15). clip fades are native in the 60-byte
   record, so no emulation runs. */
pub const FL24: Layout = Layout {
    label: "v24",
    full_label: "v24.2",
    major: 24,
    version: FL24_VERSION,
    build: 4597,
    registration: &REGISTRATION_STAND_IN,
    delete_ops: &POST_FL24_OPS,
    known_extra_ops: &FL24_EXTRA_OPS,
    clip_size: 60,
    d7_len: 168,
    lane_len: 70,
    wrapper_state: 12,
    stretch_f32: true,
    pattern_markers: true,
    emulate_fades: false,
    reconcile_end_trims: false,
    header_a9: Some(5),
};

pub const FL21: Layout = Layout {
    label: "v21",
    full_label: "v21.2",
    major: 21,
    version: FL21_VERSION,
    build: 4004,
    registration: &REGISTRATION_STAND_IN,
    delete_ops: &POST_FL21_OPS,
    known_extra_ops: &FL21_EXTRA_OPS,
    clip_size: 60,
    d7_len: 168,
    lane_len: 66,
    wrapper_state: 10,
    stretch_f32: false,
    pattern_markers: true,
    emulate_fades: false,
    reconcile_end_trims: false,
    header_a9: None,
};

struct MixerParams {
    existing: std::collections::BTreeMap<(u16, u16, u8), i32>,
    extras: Vec<(u16, Vec<u8>)>,
    verbatim: Vec<Vec<u8>>,
}

/* older versions read the insert blocks by position and always write 127: master, inserts 1 to
   125, current. 25 and 26 write only the inserts that exist (up to 500), with current as the last
   block. without a fit, the current block lands on the first missing insert, and that insert loses
   its route to the master. */
const MIXER_BLOCKS: usize = 127;
const LAST_INSERT: u16 = 125;
const CURRENT_STRIP: u16 = 126;
const CURRENT_STRIP_FL25: u16 = 501;
const INSERT_END: u8 = 0x93;

struct MixerFit {
    missing: usize,
    dropped: usize,
    excess: std::ops::Range<usize>,
    current: usize,
}

fn fit_mixer(src: &Flp) -> Option<MixerFit> {
    let first = src.events.iter().position(|e| e.op == op::INSERT_FLAGS)?;
    let ends: Vec<usize> =
        (first..src.events.len()).filter(|&i| src.events[i].op == INSERT_END).collect();
    if src.is_mixer_preset() || ends.len() < 2 {
        return None;
    }
    let current = ends[ends.len() - 2] + 1;
    Some(MixerFit {
        missing: MIXER_BLOCKS.saturating_sub(ends.len()),
        dropped: ends.len().saturating_sub(MIXER_BLOCKS),
        excess: ends[ends.len().min(MIXER_BLOCKS) - 2] + 1..current,
        current,
    })
}

/* the block of an unused insert, equal in genuine saves from 20.0.5 to 26.1.6. */
fn unused_insert(layout: &Layout) -> Vec<Event> {
    let mut flags = vec![0u8; 12];
    flags[4] = 0x4C;
    let mut routes = vec![0u8; MIXER_BLOCKS];
    routes[0] = 1;
    let mut block = vec![
        Event { op: 0x2A, payload: Payload::U8(0) },
        Event { op: op::INSERT_FLAGS, payload: Payload::Blob(flags) },
    ];
    block.extend((0..10).map(|slot| Event { op: op::SLOT_CLOSE, payload: Payload::U16(slot) }));
    block.extend([
        Event { op: op::ROUTE_TABLE, payload: Payload::Blob(routes) },
        Event { op: 0xA5, payload: Payload::U32(3) },
        Event { op: 0xA6, payload: Payload::U32(1) },
        Event { op: 0x31, payload: Payload::U8(0) },
        Event { op: 0x9A, payload: Payload::U32(u32::MAX) },
        Event { op: INSERT_END, payload: Payload::U32(u32::MAX) },
    ]);
    block.retain(|e| !layout.delete_ops.contains(&e.op));
    block
}

/* the strip that older versions use for a 0x7000-based target, None for an insert above 125. */
fn strip_before_25(target: u16) -> Option<u16> {
    match (target - 0x7000) >> 6 {
        strip @ 0..=LAST_INSERT => Some(strip),
        CURRENT_STRIP_FL25.. => Some(CURRENT_STRIP),
        _ => None,
    }
}

/* 25 rebases targets to 0x7000 (addressing the "current" strip as strip 501). every record is
   sorted into its 0x2000-based strip: canonical (strip, offset, pid) keys, duplicates and
   unrecognised records as extras appended after their strip, out-of-range targets verbatim. */
fn collect_mixer_params(
    b: &[u8],
    rebased: &mut usize,
    strip_of: impl Fn(u16) -> Option<u16>,
) -> MixerParams {
    let mut p = MixerParams {
        existing: std::collections::BTreeMap::new(),
        extras: Vec::new(),
        verbatim: Vec::new(),
    };
    for rec in b.chunks_exact(12) {
        let pid = rec[4];
        let tgt = u16::from_le_bytes([rec[6], rec[7]]);
        let val = i32::from_le_bytes(rec[8..12].try_into().unwrap());
        if tgt == 0x4000 && pid == 0 {
            continue;
        }
        let (base, strip) = if tgt >= 0x7000 {
            let Some(strip) = strip_of(tgt) else { continue };
            *rebased += 1;
            (0x7000u16, strip)
        } else if tgt >= 0x2000 {
            (0x2000u16, ((tgt - 0x2000) >> 6).min(126))
        } else {
            p.verbatim.push(rec.to_vec());
            continue;
        };
        let off = (tgt - base) & 0x3F;
        if p.existing.insert((strip, off, pid), val).is_some() || !canonical_pid(off, pid) {
            let nt = 0x2000 + strip * 0x40 + off;
            let mut r = rec.to_vec();
            r[6..8].copy_from_slice(&nt.to_le_bytes());
            p.extras.push((strip, r));
        }
    }
    p
}

pub(crate) fn push_mixer_param(pid: u8, group: u8, tgt: u16, val: i32, out: &mut Vec<u8>) {
    out.extend_from_slice(&[0, 0, 0, 0, pid, group]);
    out.extend_from_slice(&tgt.to_le_bytes());
    out.extend_from_slice(&val.to_le_bytes());
}

fn push_strip_params(p: &mut MixerParams, strip: u16, run: &[(u8, i32)], out: &mut Vec<u8>) {
    let base = 0x2000 + strip * 0x40;
    let mut get = |off: u16, pid: u8, default: i32| {
        p.existing.remove(&(strip, off, pid)).unwrap_or(default)
    };
    for slot in 0u16..10 {
        let en = get(slot, 0, 1);
        let mix = get(slot, 1, 12800);
        push_mixer_param(0, 0x1F, base + slot, en, out);
        push_mixer_param(1, 0x1F, base + slot, mix, out);
    }
    for &(pid, default) in run {
        let v = get(0, pid, default);
        push_mixer_param(pid, 0x1F, base, v, out);
    }
    for (_, r) in p.extras.iter().filter(|(s, _)| *s == strip) {
        out.extend_from_slice(r);
    }
}

/* 20.8 writes a fixed 4697-record 0xE1 table: a header record, then per strip the ten slot pairs
   and a fixed pid run whose tail shortens on high strips. 25 drops the send/190 tail, so the
   table is rebuilt from scratch: source values where present, stock defaults elsewhere. */
fn rebuild_mixer_params(b: &[u8], rebased: &mut usize) -> Vec<u8> {
    let mut p = collect_mixer_params(b, rebased, strip_before_25);
    let mut out = Vec::with_capacity(4697 * 12);
    push_mixer_param(0, 0x00, 0x4000, 12800, &mut out);
    out.extend(std::mem::take(&mut p.verbatim).into_iter().flatten());
    for strip in 0u16..127 {
        push_strip_params(&mut p, strip, &strip_pid_run(strip), &mut out);
    }
    out
}

/* a mixer preset (header format 0x40) stores the one strip it was saved from: its ten slot
   pairs and the 12-pid run, no 0x4000 header record, no send/190 tail. every version from 12
   to 26 writes this 32-record shape; the program ignores the strip index when it loads the
   preset. a full 4697-record table makes the program read strip 0's stock values instead. */
fn rebuild_preset_mixer_params(b: &[u8], rebased: &mut usize) -> Vec<u8> {
    let mut p = collect_mixer_params(b, rebased, |tgt| Some(((tgt - 0x7000) >> 6).min(126)));
    let strips: Vec<u16> = {
        let mut s: Vec<u16> = p.existing.keys().map(|k| k.0).collect();
        s.dedup();
        s
    };
    let mut out = Vec::with_capacity(32 * 12);
    out.extend(std::mem::take(&mut p.verbatim).into_iter().flatten());
    for strip in strips {
        push_strip_params(&mut p, strip, &STRIP_PID_DEFAULTS, &mut out);
    }
    out
}

pub(crate) const STRIP_PID_DEFAULTS: [(u8, i32); 12] = [
    (192, 12800),
    (193, 0),
    (194, 0),
    (208, 0),
    (209, 0),
    (210, 0),
    (216, 5777),
    (217, 33145),
    (218, 55825),
    (224, 17500),
    (225, 17500),
    (226, 17500),
];

fn strip_pid_run(strip: u16) -> Vec<(u8, i32)> {
    let mut run = STRIP_PID_DEFAULTS.to_vec();
    if strip <= 99 {
        run.extend([(164, 0), (165, 0), (166, 0), (167, 0), (168, 0)]);
    } else if strip <= 104 {
        run.push((168, 0));
    }
    run.push((190, 0));
    run
}

fn canonical_pid(off: u16, pid: u8) -> bool {
    if pid <= 1 {
        return off < 10;
    }
    off == 0
        && matches!(pid, 192 | 193 | 194 | 208..=210 | 216..=218 | 224..=226 | 164..=168 | 190)
}

/* the sampler stretch time (0xD7 offset 96) uses the same 1/768-bar unit in both versions
   (bars*768 + steps*48 + ticks). only the storage type changed: 20.8 stores u32, 25 stores
   f32. the conversion is a reinterpretation, not a rescale — the project ppq does not enter
   it. legit u32 values stay far below 0x1000_0000 (349k bars), while an f32 for any value
   >= 1 has bits >= 0x3F80_0000, so the bit pattern alone separates the two encodings. */
fn stretch_time_units(d7: &[u8]) -> Option<f64> {
    if d7.len() < 100 {
        return None;
    }
    let raw = u32::from_le_bytes(d7[96..100].try_into().unwrap());
    let units = if raw < 0x1000_0000 {
        raw as f64
    } else {
        f32::from_bits(raw) as f64
    };
    (units.is_finite() && units > 0.0 && units < 10_000_000.0).then_some(units)
}

fn fix_stretch_time(
    d7: &mut [u8],
    scale: Option<f64>,
    to_f32: bool,
    fixed: &mut usize,
    scales_folded: &mut usize,
) {
    let Some(mut units) = stretch_time_units(d7) else {
        return;
    };
    let raw = u32::from_le_bytes(d7[96..100].try_into().unwrap());
    if (raw >= 0x1000_0000) != to_f32 {
        *fixed += 1;
    }
    if let Some(scale) = scale {
        units *= scale;
        *scales_folded += 1;
    }
    let v = if to_f32 {
        (units as f32).to_bits()
    } else {
        units.round() as u32
    };
    d7[96..100].copy_from_slice(&v.to_le_bytes());
}

/* 21+ audio clips carry fade-in/fade-out times (f32 milliseconds at record offsets 36/44)
   that v20 has no field for. The fades are emulated the way a v20 user would build them by
   hand: one automation channel per distinct (channel, length, fades) clip shape, linked to
   the audio channel's volume, with a matching clip on a free playlist lane under every
   faded instance. All template bytes below are copied from a genuine 20.8.4.2576 save of
   exactly this construction. The volume knob maps to output amplitude as knob^2.42 (its hint
   reads 0 dB at 100% and -5.2 dB at the 0.78125 default), so a fade that is linear in amplitude
   runs the knob through level*x^(1/2.42) and not through a straight line. It is written as
   tension-0 points, dense near the silent end where that curve bends hardest. */
const FADE_KNOB_GAMMA: f64 = 2.42;
const FADE_GRID: [f64; 10] = [0.005, 0.015, 0.035, 0.07, 0.13, 0.22, 0.35, 0.52, 0.74, 1.0];
const POINT_MID: u32 = 0x0200_0000;
const POINT_LAST: u32 = 0xFF00_0000;
const EA_HEADER: [u8; 17] = [
    0x01, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x03, 0x00,
    0x00, 0x00,
];
const EA_TAIL: [u8; 112] = [
    0x01, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x80, 0x00, 0x00, 0x00, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x80, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0xF0, 0x3F, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFB, 0xB2, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];
const AUTO_D4: [u8; 52] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00,
    0x00, 0x50, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xA8, 0x00, 0x00, 0x00, 0xFC, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];
const AUTO_D1: [u8; 20] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x19, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00,
    0x00, 0x90, 0x00, 0x00, 0x00,
];
const AUTO_DB: [u8; 24] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x32, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];
const AUTO_E5: [u8; 20] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x32, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00,
];
const AUTO_DD: [u8; 9] = [0x01, 0x00, 0x00, 0x00, 0xF4, 0x01, 0x00, 0x00, 0x00];
const AUTO_D7: [u8; 158] = [
    0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF,
    0xFF, 0x3C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x80, 0x3F, 0x00, 0x00,
    0x80, 0x3F, 0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0x00, 0x00, 0x01,
    0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x04, 0x00, 0x00, 0x30, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x01, 0x00, 0xA7, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0xFE, 0xFF, 0xFF, 0xFF,
    0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF0, 0x3F, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x01, 0x01,
];
const AUTO_E4_0: [u8; 16] = [
    0x64, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00,
];
const AUTO_E4_1: [u8; 16] = [
    0x3C, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00,
];
const AUTO_DA: [u8; 68] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x64, 0x00, 0x00, 0x00, 0x20, 0x4E, 0x00,
    0x00, 0x20, 0x4E, 0x00, 0x00, 0x30, 0x75, 0x00, 0x00, 0x32, 0x00, 0x00, 0x00, 0x20, 0x4E,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x64, 0x00, 0x00, 0x00, 0x20, 0x4E, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0xB6, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];
const AUTO_DA_1: [u8; 68] = [
    0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x64, 0x00, 0x00, 0x00, 0x20, 0x4E, 0x00,
    0x00, 0x20, 0x4E, 0x00, 0x00, 0x30, 0x75, 0x00, 0x00, 0x32, 0x00, 0x00, 0x00, 0x20, 0x4E,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x64, 0x00, 0x00, 0x00, 0x20, 0x4E, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0xB6, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x9B, 0xFF, 0xFF, 0xFF,
];

struct FadeGroup {
    chan: u16,
    len_ticks: u32,
    fade_in_bits: u32,
    fade_out_bits: u32,
    auto_idx: u16,
    lane: i32,
    level: f64,
    colour: u32,
    name: String,
    len_beats: f64,
    fade_in_beats: f64,
    fade_out_beats: f64,
}

const AUDIO_CHANNEL_KIND: u32 = 4;
const AUTOMATION_CHANNEL_KIND: u32 = 5;
const CLIP_FADE_IN_OFFSET: usize = 36;
const CLIP_FADE_OUT_OFFSET: usize = 44;
const CLIP_GAIN_OFFSET: usize = 52;
const CLIP_FLAGS_OFFSET: usize = 56;
/* 21 writes 0 to 3 in the clip flags and 24 writes 0. 25 and 26 add higher bits (0x8008 on most
   audio clips), which a 21 save of the same project does not hold. */
const CLIP_FLAGS_BEFORE_25: u32 = 3;
const CLIP_STRETCH_SCALE_OFFSET: usize = 64;

fn fade_time(bits: u32) -> Option<f32> {
    let ms = f32::from_bits(bits);
    (ms.is_finite() && ms > 0.05 && ms < 600_000.0).then_some(ms)
}

fn clip_fade_bits(rec: &[u8]) -> (u32, u32) {
    (
        u32::from_le_bytes(
            rec[CLIP_FADE_IN_OFFSET..CLIP_FADE_IN_OFFSET + 4]
                .try_into()
                .unwrap(),
        ),
        u32::from_le_bytes(
            rec[CLIP_FADE_OUT_OFFSET..CLIP_FADE_OUT_OFFSET + 4]
                .try_into()
                .unwrap(),
        ),
    )
}

fn has_clip_gain(rec: &[u8]) -> bool {
    let gain = f32::from_le_bytes(rec[CLIP_GAIN_OFFSET..CLIP_GAIN_OFFSET + 4].try_into().unwrap());
    (gain - 1.0).abs() > 0.01
}

fn audio_channels(src: &Flp) -> Vec<bool> {
    let mut audio = Vec::new();
    for event in &src.events {
        match event.op {
            op::CHANNEL_NEW => audio.push(false),
            op::CHANNEL_KIND => {
                if let Some(last) = audio.last_mut() {
                    *last = event.value() == Some(AUDIO_CHANNEL_KIND);
                }
            }
            _ => {}
        }
    }
    audio
}

fn clip_stretch_scale(rec: &[u8], clip_size: usize) -> Option<f64> {
    if clip_size < 80 {
        return None;
    }
    let scale = f64::from_le_bytes(
        rec[CLIP_STRETCH_SCALE_OFFSET..CLIP_STRETCH_SCALE_OFFSET + 8]
            .try_into()
            .unwrap(),
    );
    (scale.is_finite() && scale > 0.0).then_some(scale)
}

fn channels_with_stretch_time(src: &Flp) -> Vec<bool> {
    let mut flags = vec![false; usize::from(src.n_channels)];
    let mut channel = None;
    for event in &src.events {
        match event.op {
            op::CHANNEL_NEW => channel = event.value().map(|value| value as usize),
            op::CHANNEL_DECO => {
                if let (Some(channel), Some(d7)) = (channel, event.blob()) {
                    if let Some(slot) = flags.get_mut(channel) {
                        *slot = stretch_time_units(d7).is_some();
                    }
                }
            }
            _ => {}
        }
    }
    flags
}

fn channel_stretch_scales(
    src: &Flp,
    clip_size: usize,
    warnings: &mut Vec<String>,
) -> Vec<Option<f64>> {
    let mut observed: Vec<Option<f64>> = vec![None; usize::from(src.n_channels)];
    let mut conflicts = vec![false; observed.len()];
    for event in src.events.iter().filter(|event| event.op == op::PLAYLIST) {
        let Some(blob) = event.blob() else { continue };
        for rec in blob.chunks_exact(clip_size) {
            let channel = usize::from(u16::from_le_bytes([rec[6], rec[7]]));
            let Some(slot) = observed.get_mut(channel) else {
                continue;
            };
            let Some(scale) = clip_stretch_scale(rec, clip_size) else {
                continue;
            };
            if let Some(previous) = *slot {
                if (previous - scale).abs() > 1e-9 {
                    conflicts[channel] = true;
                }
            } else {
                *slot = Some(scale);
            }
        }
    }

    let has_stretch_time = channels_with_stretch_time(src);

    for channel in 0..observed.len() {
        let unity = observed[channel].is_some_and(|scale| (scale - 1.0).abs() <= 1e-12);
        if conflicts[channel] {
            observed[channel] = None;
            warnings.push(format!(
                "channel {channel} has several clip stretch scales, clips retimed one by one"
            ));
        } else if unity {
            observed[channel] = None;
        } else if observed[channel].is_some() && !has_stretch_time[channel] {
            observed[channel] = None;
            warnings.push(format!(
                "channel {channel} has a clip stretch scale and no sampler stretch time, clips retimed one by one"
            ));
        }
    }
    observed
}

struct ChannelSplit {
    flp: Flp,
    copies: usize,
}

fn split_stretch_channels(src: &Flp, clip_size: usize) -> Option<ChannelSplit> {
    let has_stretch_time = channels_with_stretch_time(src);
    let mut scales: Vec<Vec<(f64, usize)>> = vec![Vec::new(); has_stretch_time.len()];
    for event in src.events.iter().filter(|event| event.op == op::PLAYLIST) {
        let Some(blob) = event.blob() else { continue };
        for rec in blob.chunks_exact(clip_size) {
            let channel = usize::from(u16::from_le_bytes([rec[6], rec[7]]));
            if !has_stretch_time.get(channel).copied().unwrap_or(false) {
                continue;
            }
            let Some(scale) = clip_stretch_scale(rec, clip_size) else {
                continue;
            };
            match scales[channel]
                .iter_mut()
                .find(|(known, _)| (*known - scale).abs() <= 1e-9)
            {
                Some(entry) => entry.1 += 1,
                None => scales[channel].push((scale, 1)),
            }
        }
    }

    let arrangement = src.events.iter().position(|event| event.op == 0x63)?;
    let starts: Vec<(usize, usize)> = src.events[..arrangement]
        .iter()
        .enumerate()
        .filter(|(_, event)| event.op == op::CHANNEL_NEW)
        .filter_map(|(at, event)| Some((event.value()? as usize, at)))
        .collect();
    if starts.len() != usize::from(src.n_channels) {
        return None;
    }

    struct Copy {
        channel: usize,
        scale: f64,
        index: u16,
        block: std::ops::Range<usize>,
    }
    let mut copies: Vec<Copy> = Vec::new();
    let mut next_index = usize::from(src.n_channels);
    for (channel, list) in scales.iter().enumerate() {
        if list.len() < 2 {
            continue;
        }
        let Some(order) = starts.iter().position(|&(value, _)| value == channel) else {
            continue;
        };
        let start = starts[order].1;
        let end = starts.get(order + 1).map_or(arrangement, |&(_, at)| at);
        /* an audio clip channel block of 25 and 26 ends at 0x33. a block with another ending
           holds events that are not the channel's own, so it is not copied. */
        if src.events[end - 1].op != 0x33 {
            continue;
        }
        let keep = (0..list.len())
            .max_by_key(|&i| (list[i].1, std::cmp::Reverse(i)))
            .unwrap_or(0);
        for (i, &(scale, _)) in list.iter().enumerate() {
            if i == keep {
                continue;
            }
            if next_index >= 0x5000 {
                return None;
            }
            copies.push(Copy {
                channel,
                scale,
                index: next_index as u16,
                block: start..end,
            });
            next_index += 1;
        }
    }
    if copies.is_empty() {
        return None;
    }

    let mut events = Vec::with_capacity(src.events.len());
    for (at, event) in src.events.iter().enumerate() {
        if at == arrangement {
            for copy in &copies {
                events.push(Event {
                    op: op::CHANNEL_NEW,
                    payload: Payload::U16(copy.index),
                });
                events.extend(src.events[copy.block.start + 1..copy.block.end].iter().cloned());
            }
        }
        match (event.op, event.blob()) {
            (op::PLAYLIST, Some(blob)) => {
                let mut blob = blob.to_vec();
                for rec in blob.chunks_exact_mut(clip_size) {
                    let channel = usize::from(u16::from_le_bytes([rec[6], rec[7]]));
                    let Some(scale) = clip_stretch_scale(rec, clip_size) else {
                        continue;
                    };
                    if let Some(copy) = copies.iter().find(|copy| {
                        copy.channel == channel && (copy.scale - scale).abs() <= 1e-9
                    }) {
                        rec[6..8].copy_from_slice(&copy.index.to_le_bytes());
                    }
                }
                events.push(Event { op: op::PLAYLIST, payload: Payload::Blob(blob) });
            }
            _ => events.push(event.clone()),
        }
    }

    let n_channels = next_index as u16;
    let mut header_raw = src.header_raw.clone();
    header_raw[2..4].copy_from_slice(&n_channels.to_le_bytes());
    Some(ChannelSplit {
        copies: copies.len(),
        flp: Flp {
            format: src.format,
            n_channels,
            ppq: src.ppq,
            header_raw,
            events,
            trailing: src.trailing.clone(),
        },
    })
}

fn fl20_clip_length(
    rec: &[u8],
    clip_size: usize,
    channel_scales: &[Option<f64>],
) -> (u32, bool) {
    let len = u32::from_le_bytes(rec[8..12].try_into().unwrap());
    let channel = usize::from(u16::from_le_bytes([rec[6], rec[7]]));
    if channel_scales.get(channel).is_some_and(Option::is_some) {
        return (len, false);
    }

    let Some(scale) = clip_stretch_scale(rec, clip_size) else {
        return (len, false);
    };
    if (scale - 1.0).abs() <= 1e-12 {
        return (len, false);
    }

    let minimum = u32::from(len > 0) as f64;
    let converted = (len as f64 / scale).floor().clamp(minimum, u32::MAX as f64) as u32;
    (converted, true)
}

const CLIP_START_TRIM_OFFSET: usize = 24;
const CLIP_END_TRIM_OFFSET: usize = 28;

fn tick_milliseconds(src: &Flp) -> Option<f64> {
    let bpm = src
        .events
        .iter()
        .find(|event| event.op == op::TEMPO)
        .and_then(Event::value)? as f64
        / 1000.0;
    (bpm > 0.0 && src.ppq > 0).then(|| 60_000.0 / (bpm * f64::from(src.ppq)))
}

/* the trims at record offsets 24/28 are milliseconds into the source sample, not ticks, in
   every version from 20 through 25. they are carried through untouched. */
fn clip_trim_window(
    rec: &[u8],
    clip_size: usize,
    channel_scales: &[Option<f64>],
) -> Option<(f64, f64, u32)> {
    let (len, _) = fl20_clip_length(rec, clip_size, channel_scales);
    if len == 0 {
        return None;
    }
    let read = |off: usize| f64::from(f32::from_le_bytes(rec[off..off + 4].try_into().unwrap()));
    let start = read(CLIP_START_TRIM_OFFSET);
    let end = read(CLIP_END_TRIM_OFFSET);
    if !start.is_finite() || !end.is_finite() {
        return None;
    }
    (end - start > 0.0).then_some((start, end - start, len))
}

/* v20.8 recomputes every audio clip length on load when the clip's channel has a nonzero sampler
   stretch time: len = round((end_ms - start_ms) / (R * tick_ms)), with R the source sample length
   divided by its stretched length. R lives in the sample, not the project, so it is estimated per
   channel from the channel's own clips. point estimates (window/len ratios) are biased by the
   rounding phase of the stored lengths — the program rounds len up or down, so every ratio sits
   off R to one side. instead, each clip constrains R to the open interval
   (window/((len+0.5)*tick), window/((len-0.5)*tick)): any R inside makes the recompute land back
   on the stored length. the midpoint of the deepest interval overlap is the estimate; clips whose
   interval misses it are exactly the ones v20 would resize. */
fn channel_playback_ratios(
    src: &Flp,
    clip_size: usize,
    channel_scales: &[Option<f64>],
    tick_ms: f64,
) -> Vec<Option<f64>> {
    let stretched = channels_with_stretch_time(src);
    let mut observed: Vec<Vec<(f64, f64)>> = vec![Vec::new(); stretched.len()];
    for event in src.events.iter().filter(|event| event.op == op::PLAYLIST) {
        let Some(blob) = event.blob() else { continue };
        for rec in blob.chunks_exact(clip_size) {
            let channel = u16::from_le_bytes([rec[6], rec[7]]);
            if channel >= 0x5000 {
                continue;
            }
            let Some(slot) = observed.get_mut(usize::from(channel)) else {
                continue;
            };
            let Some((_, window, len)) = clip_trim_window(rec, clip_size, channel_scales) else {
                continue;
            };
            slot.push((window, f64::from(len)));
        }
    }

    observed
        .into_iter()
        .zip(stretched)
        .map(|(clips, stretched)| {
            if !stretched || clips.len() < 2 {
                return None;
            }
            let mut bounds: Vec<(f64, i32)> = Vec::with_capacity(clips.len() * 2);
            for (window, len) in &clips {
                let lo = window / ((len + 0.5) * tick_ms);
                let hi = window / ((len - 0.5).max(0.5) * tick_ms);
                if lo.is_finite() && hi.is_finite() && lo > 0.0 && hi > lo {
                    bounds.push((lo, 1));
                    bounds.push((hi, -1));
                }
            }
            bounds.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
            let (mut depth, mut best, mut lo, mut span) = (0i32, 0i32, 0.0f64, None);
            for (edge, step) in bounds {
                if step > 0 {
                    depth += step;
                    if depth > best {
                        best = depth;
                        lo = edge;
                        span = None;
                    }
                } else {
                    if depth == best && span.is_none() {
                        span = Some((lo, edge));
                    }
                    depth += step;
                }
            }
            (best >= 2)
                .then_some(span)
                .flatten()
                .map(|(lo, hi)| (lo + hi) / 2.0)
        })
        .collect()
}

fn plan_fades(
    src: &Flp,
    clip_size: usize,
    channel_scales: &[Option<f64>],
    warnings: &mut Vec<String>,
) -> Vec<FadeGroup> {
    struct ChanMeta {
        kind: u32,
        vol: u32,
        colour: u32,
        name: String,
        stem: String,
    }

    let mut chans: Vec<ChanMeta> = Vec::new();
    let bpm = src
        .events
        .iter()
        .find(|e| e.op == op::TEMPO)
        .and_then(|e| e.value())
        .map(|v| v as f64 / 1000.0)
        .unwrap_or(120.0);

    for ev in &src.events {
        match ev.op {
            op::CHANNEL_NEW => chans.push(ChanMeta {
                kind: 0,
                vol: 10000,
                colour: 6316174,
                name: String::new(),
                stem: String::new(),
            }),
            0x63 => break,
            op::CHANNEL_KIND => {
                if let (Some(c), Some(v)) = (chans.last_mut(), ev.value()) {
                    c.kind = v;
                }
            }
            0x80 => {
                if let (Some(c), Some(v)) = (chans.last_mut(), ev.value()) {
                    c.colour = v;
                }
            }
            0xDB => {
                if let (Some(c), Some(b)) = (chans.last_mut(), ev.blob()) {
                    if b.len() >= 8 {
                        c.vol = u32::from_le_bytes(b[4..8].try_into().unwrap());
                    }
                }
            }
            op::NAME => {
                if let (Some(c), Some(b)) = (chans.last_mut(), ev.blob()) {
                    c.name = crate::flp::utf16z(b);
                }
            }
            op::SAMPLE_PATH => {
                if let (Some(c), Some(b)) = (chans.last_mut(), ev.blob()) {
                    let path = crate::flp::utf16z(b);
                    let file = path.rsplit(['\\', '/']).next().unwrap_or(&path);
                    c.stem = file.rsplit_once('.').map(|(s, _)| s).unwrap_or(file).to_string();
                }
            }
            _ => {}
        }
    }

    let mut groups: Vec<FadeGroup> = Vec::new();
    let mut min_lane = i32::MAX;
    for ev in src.events.iter().filter(|e| e.op == op::PLAYLIST) {
        let Some(b) = ev.blob() else { continue };
        for rec in b.chunks_exact(clip_size) {
            min_lane = min_lane.min(i32::from_le_bytes(rec[12..16].try_into().unwrap()));
            let chan = u16::from_le_bytes([rec[6], rec[7]]);
            if chan >= 0x5000 || usize::from(chan) >= chans.len() {
                continue;
            }
            /* 26 writes a fade time into automation clip records too (kind 5); the clip has no
               audio to fade. */
            if chans[usize::from(chan)].kind == AUTOMATION_CHANNEL_KIND {
                continue;
            }
            let (fi, fo) = clip_fade_bits(rec);
            let (fi_ms, fo_ms) = (fade_time(fi), fade_time(fo));
            if fi_ms.is_none() && fo_ms.is_none() {
                continue;
            }
            let (len_ticks, _) = fl20_clip_length(rec, clip_size, channel_scales);
            let fi = fi_ms.map_or(0, |_| fi);
            let fo = fo_ms.map_or(0, |_| fo);
            if groups.iter().any(|g| {
                g.chan == chan
                    && g.len_ticks == len_ticks
                    && g.fade_in_bits == fi
                    && g.fade_out_bits == fo
            }) {
                continue;
            }
            let meta = &chans[usize::from(chan)];
            let base = if !meta.name.is_empty() {
                meta.name.clone()
            } else if !meta.stem.is_empty() {
                meta.stem.clone()
            } else {
                format!("Channel {}", chan + 1)
            };
            let len_beats = len_ticks as f64 / src.ppq as f64;
            let ms_to_beats = |ms: Option<f32>| ms.map_or(0.0, |m| m as f64 / 1000.0 * bpm / 60.0);
            let (mut fib, mut fob) = (ms_to_beats(fi_ms), ms_to_beats(fo_ms));
            if fib + fob > len_beats && fib + fob > 0.0 {
                let s = len_beats / (fib + fob);
                fib *= s;
                fob *= s;
            }
            groups.push(FadeGroup {
                chan,
                len_ticks,
                fade_in_bits: fi,
                fade_out_bits: fo,
                auto_idx: 0,
                lane: 0,
                level: (meta.vol.min(12800)) as f64 / 12800.0,
                colour: meta.colour,
                name: format!("{base} - Channel volume"),
                len_beats,
                fade_in_beats: fib,
                fade_out_beats: fob,
            });
        }
    }

    let n_chans = chans.len() as u16;
    let mut kept = Vec::new();
    for (i, mut g) in groups.into_iter().enumerate() {
        let lane = min_lane - 1 - i as i32;
        if lane < 0 {
            warnings.push(format!(
                "clip fades on \"{}\" dropped (no free playlist lane)",
                g.name
            ));
            continue;
        }
        g.auto_idx = n_chans + kept.len() as u16;
        g.lane = lane;
        kept.push(g);
    }
    kept
}

fn fade_ramp(level: f64, span: f64, out: bool) -> Vec<(f64, f64, f32, u32)> {
    let positions: Vec<f64> = if out {
        FADE_GRID
            .iter()
            .rev()
            .skip(1)
            .map(|x| 1.0 - x)
            .chain(std::iter::once(1.0))
            .collect()
    } else {
        FADE_GRID.to_vec()
    };
    let last = positions.len() - 1;
    let mut prev = 0.0;
    let mut pts = Vec::with_capacity(positions.len());
    for (i, &p) in positions.iter().enumerate() {
        let delta = (p - prev) * span;
        if i != last && delta < 0.01 {
            continue;
        }
        let fraction = if out { 1.0 - p } else { p };
        let value = level * fraction.powf(1.0 / FADE_KNOB_GAMMA);
        pts.push((delta, value, 0.0, POINT_MID));
        prev = p;
    }
    pts
}

fn fade_points(g: &FadeGroup) -> Vec<(f64, f64, f32, u32)> {
    let mut pts = Vec::new();
    if g.fade_in_beats > 0.0 {
        pts.push((0.0, 0.0, 0.0, 0));
        pts.extend(fade_ramp(g.level, g.fade_in_beats, false));
    } else {
        pts.push((0.0, g.level, 0.0, 0));
    }
    if g.fade_out_beats > 0.0 {
        let hold = g.len_beats - g.fade_in_beats - g.fade_out_beats;
        if hold > 1e-9 {
            pts.push((hold, g.level, 0.0, POINT_MID));
        }
        pts.extend(fade_ramp(g.level, g.fade_out_beats, true));
        /* zero-width final point: snaps the channel volume back to its knob value the
           instant the clip ends, so later un-faded clips of the same channel stay audible */
        pts.push((0.0, g.level, 0.0, POINT_LAST));
    } else {
        let m = pts.len() - 1;
        pts[m].3 = POINT_LAST;
        let rest = g.len_beats - g.fade_in_beats;
        if rest > 1e-9 {
            pts[m].3 = POINT_MID;
            pts.push((rest, g.level, 0.0, POINT_LAST));
        }
    }
    pts
}

fn fade_automation_events(g: &FadeGroup) -> Vec<Event> {
    let pts = fade_points(g);
    let mut ea = Vec::with_capacity(21 + 24 * pts.len() + EA_TAIL.len());
    ea.extend_from_slice(&EA_HEADER);
    ea.extend_from_slice(&(pts.len() as u32).to_le_bytes());
    for (pos, val, tension, flags) in pts {
        ea.extend_from_slice(&pos.to_le_bytes());
        ea.extend_from_slice(&val.to_le_bytes());
        ea.extend_from_slice(&tension.to_le_bytes());
        ea.extend_from_slice(&flags.to_le_bytes());
    }
    ea.extend_from_slice(&EA_TAIL);

    let mut name: Vec<u8> = g.name.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    name.extend_from_slice(&[0, 0]);

    let u8e = |o: u8, v: u8| Event { op: o, payload: Payload::U8(v) };
    let u16e = |o: u8, v: u16| Event { op: o, payload: Payload::U16(v) };
    let u32e = |o: u8, v: u32| Event { op: o, payload: Payload::U32(v) };
    let blob = |o: u8, b: &[u8]| Event { op: o, payload: Payload::Blob(b.to_vec()) };

    vec![
        u16e(op::CHANNEL_NEW, g.auto_idx),
        u8e(op::CHANNEL_KIND, 5),
        blob(op::PLUGIN_INTERNAL_NAME, &[0, 0]),
        blob(0xD4, &AUTO_D4),
        blob(op::NAME, &name),
        u32e(0x9B, 0),
        u32e(0x80, g.colour),
        u8e(0x00, 1),
        blob(0xD1, &AUTO_D1),
        u32e(0x8A, 8388736),
        u32e(0x8B, 65536),
        u16e(0x59, 0),
        u16e(0x61, 128),
        u16e(0x45, 128),
        u16e(0x56, 256),
        u16e(0x47, 1024),
        u16e(0x53, 0),
        u16e(0x4A, 0),
        u16e(0x4B, 0),
        u16e(0x4C, 0),
        u16e(0x55, 2048),
        u32e(0x83, 8388608),
        u16e(0x46, 0),
        u8e(op::CHANNEL_ROUTE, 0),
        blob(0xDB, &AUTO_DB),
        blob(0xE5, &AUTO_E5),
        blob(0xDD, &AUTO_DD),
        blob(op::CHANNEL_DECO, &AUTO_D7),
        u32e(0x84, 0),
        u32e(0x90, 0),
        u32e(0x91, 1),
        blob(0xEA, &ea),
        u8e(0x20, 0),
        blob(0xE4, &AUTO_E4_0),
        blob(0xE4, &AUTO_E4_1),
        blob(0xDA, &AUTO_DA),
        blob(0xDA, &AUTO_DA_1),
        blob(0xDA, &AUTO_DA),
        blob(0xDA, &AUTO_DA),
        blob(0xDA, &AUTO_DA),
        u32e(0x8F, 3),
        u8e(0x14, 0),
    ]
}

fn fade_link_event(g: &FadeGroup) -> Event {
    let mut b = vec![0u8; 20];
    b[2..4].copy_from_slice(&g.auto_idx.to_le_bytes());
    b[10..12].copy_from_slice(&g.chan.to_le_bytes());
    b[12..16].copy_from_slice(&8u32.to_le_bytes());
    b[16..20].copy_from_slice(&469u32.to_le_bytes());
    Event { op: op::AUTOMATION_LINK, payload: Payload::Blob(b) }
}

fn fade_clip_record(g: &FadeGroup, src_rec: &[u8]) -> [u8; 32] {
    let mut r = [0u8; 32];
    r[0..6].copy_from_slice(&src_rec[0..6]);
    r[6..8].copy_from_slice(&g.auto_idx.to_le_bytes());
    r[8..12].copy_from_slice(&g.len_ticks.to_le_bytes());
    r[12..16].copy_from_slice(&g.lane.to_le_bytes());
    r[16..24].copy_from_slice(&[0x78, 0x00, 0x40, 0x00, 0x40, 0x64, 0x80, 0x80]);
    r[28..32].copy_from_slice(&(g.len_beats as f32).to_le_bytes());
    r
}

pub fn to_fl208(src: &Flp) -> Result<Outcome, String> {
    retarget(src, &FL208)
}

pub fn retarget(src: &Flp, layout: &Layout) -> Result<Outcome, String> {
    let version = src.version().ok_or("file has no version event (0xC7)")?;
    let major = src
        .layout_major()
        .ok_or_else(|| format!("cannot parse version \"{version}\""))?;
    if major <= layout.major {
        return Err(format!("already v{version}, nothing to convert"));
    }
    let label = layout.label;

    let playlist = src
        .events
        .iter()
        .filter(|e| e.op == op::PLAYLIST)
        .filter_map(|e| e.blob())
        .find(|b| !b.is_empty())
        .unwrap_or(&[]);
    let clip_size = info::clip_record_size(major, playlist)
        .ok_or("playlist blob length matches no known clip record size")?;

    let split = split_stretch_channels(src, clip_size);
    let channel_copies = split.as_ref().map_or(0, |split| split.copies);
    let src = split.as_ref().map_or(src, |split| &split.flp);

    /* 0x68 replaces 0x16 in 25 at the same position in the channel param block, so an in-place
       rewrite lands the route where 20.8 expects it. a file carrying both per channel (some
       dual-write exports do this) keeps its 0x16 and drops the 0x68. */
    let mut channel_has_16 = vec![false];
    for ev in &src.events {
        match ev.op {
            op::CHANNEL_NEW => channel_has_16.push(false),
            op::CHANNEL_ROUTE => *channel_has_16.last_mut().unwrap() = true,
            _ => {}
        }
    }

    let mut notes = Vec::new();
    let mut warnings = Vec::new();
    let mut out: Vec<Event> = Vec::with_capacity(src.events.len());

    let channel_scales = channel_stretch_scales(src, clip_size, &mut warnings);
    let rewrite_clips = clip_size > layout.clip_size;
    let tick_ms = (rewrite_clips && layout.reconcile_end_trims)
        .then(|| tick_milliseconds(src))
        .flatten();
    let end_trim_ratios = match tick_ms {
        Some(tick) => channel_playback_ratios(src, clip_size, &channel_scales, tick),
        None => Vec::new(),
    };
    let fade_groups = if rewrite_clips && layout.emulate_fades {
        plan_fades(src, clip_size, &channel_scales, &mut warnings)
    } else {
        Vec::new()
    };
    let mut links_inserted = false;
    let mut channels_inserted = false;
    let mut d8_extended = false;

    let mut chan_idx = 0usize;
    let mut deleted = 0usize;
    let mut loops_lost = 0usize;
    let mut routes_converted = 0usize;
    let mut routes_dropped = 0usize;
    let mut markers = 0usize;
    let mut d7_truncated = 0usize;
    let mut clips_converted = 0usize;
    let mut clip_flags_cleared = 0usize;
    let mut clip_gains_lost = 0usize;
    let mut lanes_truncated = 0usize;
    let mut tables_expanded = 0usize;
    let mut params_rebased = 0usize;
    let mut links_rebased = 0usize;
    let mut e1_rebuilt = 0usize;
    let mut e1_preset_rebuilt = 0usize;
    let mut clip_scales_applied = 0usize;
    let mut channel_scales_folded = 0usize;
    let mut stretch_fixed = 0usize;
    let mut fades_emulated = 0usize;
    let mut end_trims_reconciled = 0usize;
    let mut controls_rebased = 0usize;
    let mut pattern_markers_dropped = 0usize;
    let mut pattern_marker_nondefault = false;
    let mut in_pattern = false;
    let mut in_marker_run = false;
    let mut current_channel = None;
    let mut current_plugin = String::new();
    let mixer = fit_mixer(src);
    let audio = audio_channels(src);

    for (index, ev) in src.events.iter().enumerate() {
        if let Some(fit) = &mixer {
            if fit.excess.contains(&index) {
                continue;
            }
            if index == fit.current && fit.missing > 0 {
                let block = unused_insert(layout);
                out.extend((0..fit.missing).flat_map(|_| block.iter().cloned()));
            }
        }
        if ev.op == op::CHANNEL_NEW && !links_inserted {
            links_inserted = true;
            for g in &fade_groups {
                out.push(fade_link_event(g));
            }
        }
        if ev.op == 0x63 && !channels_inserted {
            channels_inserted = true;
            for g in &fade_groups {
                out.extend(fade_automation_events(g));
            }
        }
        /* 21+ appends a default 4/4 time-signature marker to every pattern metadata block. 20.8
           keeps markers in the arrangement only, and its pattern blocks hold no 0x94 run, so the
           run is dropped here while arrangement markers pass through. */
        if !layout.pattern_markers && !layout.delete_ops.contains(&ev.op) {
            match ev.op {
                op::PATTERN_NEW => {
                    in_pattern = true;
                    in_marker_run = false;
                }
                op::CHANNEL_NEW | 0x63 => {
                    in_pattern = false;
                    in_marker_run = false;
                }
                _ => {}
            }
            if in_marker_run {
                match ev.op {
                    0x21 | 0x22 => {
                        if ev.value() != Some(4) {
                            pattern_marker_nondefault = true;
                        }
                        continue;
                    }
                    0xCD => {
                        in_marker_run = false;
                        continue;
                    }
                    _ => in_marker_run = false,
                }
            }
            if in_pattern && ev.op == 0x94 {
                in_marker_run = true;
                pattern_markers_dropped += 1;
                if ev.value() != Some(0x0800_0000) {
                    pattern_marker_nondefault = true;
                }
                continue;
            }
        }
        match ev.op {
            o if layout.delete_ops.contains(&o) => {
                deleted += 1;
                loops_lost += usize::from(o == PATTERN_LOOP || o == CHANNEL_LOOP);
            }
            /* 26 writes a second 0xAC in the project header, followed by a 0x00 (channel enabled)
               event that precedes every channel. 20.8 writes 0x00 inside channel blocks only. */
            0x00 if chan_idx == 0 => deleted += 1,
            op::CHANNEL_NEW => {
                chan_idx += 1;
                current_channel = ev.value().map(|value| value as usize);
                out.push(ev.clone());
            }
            op::CHANNEL_ROUTE_FL25 => {
                if channel_has_16[chan_idx] {
                    routes_dropped += 1;
                } else {
                    let route = match ev.value().unwrap_or(0) as u16 {
                        CURRENT_STRIP..CURRENT_STRIP_FL25 => 0,
                        route => route.min(255) as u8,
                    };
                    out.push(Event { op: op::CHANNEL_ROUTE, payload: Payload::U8(route) });
                    routes_converted += 1;
                }
            }
            op::VERSION => {
                let mut b = layout.version.as_bytes().to_vec();
                b.push(0);
                out.push(Event { op: op::VERSION, payload: Payload::Blob(b) });
            }
            op::BUILD => out.push(Event { op: op::BUILD, payload: Payload::U32(layout.build) }),
            0xC8 => out.push(Event {
                op: 0xC8,
                payload: Payload::Blob(layout.registration.to_vec()),
            }),
            0xA9 if layout.header_a9.is_some() => out.push(Event {
                op: 0xA9,
                payload: Payload::U32(layout.header_a9.unwrap_or_default()),
            }),
            // saves carry out-of-range selected insert values (216 in both truth files); 126, the "current" strip, is the hand-verified one
            0x85 => out.push(Event {
                op: 0x85,
                payload: Payload::U32(ev.value().unwrap_or(126).min(126)),
            }),
            op::PLUGIN_INTERNAL_NAME => {
                current_plugin = ev.blob().map(crate::flp::utf16z).unwrap_or_default();
                out.push(ev.clone());
            }
            /* only the VST host's 0xD5 opens with a state version (12 in 25, 10 in 20.8). a native
               plugin's first u32 is its own state header — 786435 for Fruity Love Philter, 171 for
               Fruity Fast Dist — and clamping it corrupts the state. the owner is the plugin named
               by the preceding 0xC9. */
            op::WRAPPER => {
                let mut b = ev.blob().ok_or("0xD5 without blob payload")?.to_vec();
                if current_plugin == "Fruity Wrapper" && b.len() >= 4 {
                    let marker = u32::from_le_bytes(b[0..4].try_into().unwrap());
                    if marker > layout.wrapper_state {
                        b[0..4].copy_from_slice(&layout.wrapper_state.to_le_bytes());
                        markers += 1;
                    }
                }
                out.push(Event { op: op::WRAPPER, payload: Payload::Blob(b) });
            }
            op::CHANNEL_DECO => {
                let b = ev.blob().ok_or("0xD7 without blob payload")?;
                let mut nb = if b.len() > layout.d7_len {
                    d7_truncated += 1;
                    b[..layout.d7_len].to_vec()
                } else {
                    b.to_vec()
                };
                let scale = current_channel
                    .and_then(|channel| channel_scales.get(channel))
                    .copied()
                    .flatten();
                fix_stretch_time(
                    &mut nb,
                    scale,
                    layout.stretch_f32,
                    &mut stretch_fixed,
                    &mut channel_scales_folded,
                );
                out.push(Event { op: op::CHANNEL_DECO, payload: Payload::Blob(nb) });
            }
            op::PLAYLIST => {
                let b = ev.blob().ok_or("0xE9 without blob payload")?;
                if !rewrite_clips || b.is_empty() {
                    out.push(ev.clone());
                } else {
                    if b.len() % clip_size != 0 {
                        return Err(format!(
                            "playlist blob of {} bytes is not a multiple of {clip_size}",
                            b.len()
                        ));
                    }
                    let mut nb = Vec::with_capacity(b.len() / clip_size * layout.clip_size);
                    for rec in b.chunks_exact(clip_size) {
                        let (len, scale_applied) =
                            fl20_clip_length(rec, clip_size, &channel_scales);
                        let chan = u16::from_le_bytes([rec[6], rec[7]]);
                        let mut converted = rec[..layout.clip_size].to_vec();
                        converted[8..12].copy_from_slice(&len.to_le_bytes());
                        if layout.clip_size <= CLIP_GAIN_OFFSET
                            && audio.get(usize::from(chan)) == Some(&true)
                            && has_clip_gain(rec)
                        {
                            clip_gains_lost += 1;
                        }
                        if let Some(field) =
                            converted.get_mut(CLIP_FLAGS_OFFSET..CLIP_FLAGS_OFFSET + 4)
                        {
                            let flags = u32::from_le_bytes((&*field).try_into().unwrap());
                            if flags > CLIP_FLAGS_BEFORE_25 {
                                field.copy_from_slice(&(flags & CLIP_FLAGS_BEFORE_25).to_le_bytes());
                                clip_flags_cleared += 1;
                            }
                        }
                        if let (Some(tick), Some(ratio)) = (
                            tick_ms,
                            end_trim_ratios.get(usize::from(chan)).copied().flatten(),
                        ) {
                            if let Some((start, window, final_len)) =
                                clip_trim_window(rec, clip_size, &channel_scales)
                            {
                                let implied = window / (ratio * tick);
                                let final_len = f64::from(final_len);
                                if implied.round() != final_len {
                                    if implied > final_len {
                                        let end = start + final_len * ratio * tick;
                                        converted[CLIP_END_TRIM_OFFSET..CLIP_END_TRIM_OFFSET + 4]
                                            .copy_from_slice(&(end as f32).to_le_bytes());
                                        end_trims_reconciled += 1;
                                    } else if implied < final_len - 0.5 {
                                        let pos =
                                            u32::from_le_bytes(rec[0..4].try_into().unwrap());
                                        warnings.push(format!(
                                            "channel {chan} clip at {pos} is longer than its trim window, {label} shortens it on load"
                                        ));
                                    }
                                }
                            }
                        }
                        nb.extend_from_slice(&converted);
                        clips_converted += 1;
                        if scale_applied {
                            clip_scales_applied += 1;
                        }
                        let (fi, fo) = clip_fade_bits(rec);
                        let fi = fade_time(fi).map_or(0, |_| fi);
                        let fo = fade_time(fo).map_or(0, |_| fo);
                        if let Some(g) = fade_groups.iter().find(|g| {
                            g.chan == chan
                                && g.len_ticks == len
                                && g.fade_in_bits == fi
                                && g.fade_out_bits == fo
                                && (fi != 0 || fo != 0)
                        }) {
                            nb.extend_from_slice(&fade_clip_record(g, rec));
                            fades_emulated += 1;
                        }
                    }
                    out.push(Event { op: op::PLAYLIST, payload: Payload::Blob(nb) });
                }
            }
            op::LANE => {
                let b = ev.blob().ok_or("0xEE without blob payload")?;
                if b.len() > layout.lane_len {
                    lanes_truncated += 1;
                    out.push(Event {
                        op: op::LANE,
                        payload: Payload::Blob(b[..layout.lane_len].to_vec()),
                    });
                } else {
                    out.push(ev.clone());
                }
            }
            op::ROUTE_TABLE => {
                let b = ev.blob().ok_or("0xEB without blob payload")?;
                if b.len() != MIXER_BLOCKS {
                    tables_expanded += 1;
                    let mut nb = b[..b.len().min(usize::from(CURRENT_STRIP))].to_vec();
                    nb.resize(MIXER_BLOCKS, 0);
                    out.push(Event { op: op::ROUTE_TABLE, payload: Payload::Blob(nb) });
                } else {
                    out.push(ev.clone());
                }
            }
            op::MIXER_PARAMS => {
                let b = ev.blob().ok_or("0xE1 without blob payload")?;
                if b.len() % 12 != 0 {
                    warnings.push(format!(
                        "mixer table of {} bytes left unchanged (not a multiple of 12)",
                        b.len()
                    ));
                    out.push(ev.clone());
                } else if src.is_mixer_preset() {
                    let nb = rebuild_preset_mixer_params(b, &mut params_rebased);
                    e1_preset_rebuilt += 1;
                    out.push(Event { op: op::MIXER_PARAMS, payload: Payload::Blob(nb) });
                } else {
                    let nb = rebuild_mixer_params(b, &mut params_rebased);
                    e1_rebuilt += 1;
                    out.push(Event { op: op::MIXER_PARAMS, payload: Payload::Blob(nb) });
                }
            }
            0xD8 => {
                let b = ev.blob().ok_or("0xD8 without blob payload")?;
                let mut nb = Vec::with_capacity(b.len());
                if b.len() % 12 == 0 {
                    for rec in b.chunks_exact(12) {
                        let tgt = u16::from_le_bytes([rec[6], rec[7]]);
                        if tgt < 0x7000 {
                            nb.extend_from_slice(rec);
                        } else if let Some(strip) = strip_before_25(tgt) {
                            let off = (tgt - 0x7000) & 0x3F;
                            let nt = 0x2000 + strip * 0x40 + off;
                            nb.extend_from_slice(&rec[..6]);
                            nb.extend_from_slice(&nt.to_le_bytes());
                            nb.extend_from_slice(&rec[8..]);
                            controls_rebased += 1;
                        }
                    }
                } else {
                    nb.extend_from_slice(b);
                    warnings.push(format!(
                        "control table of {} bytes left unchanged (not a multiple of 12)",
                        nb.len()
                    ));
                }
                if !fade_groups.is_empty() && !d8_extended {
                    d8_extended = true;
                    for g in &fade_groups {
                        nb.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
                        nb.extend_from_slice(&g.chan.to_le_bytes());
                        nb.extend_from_slice(&((g.level * 12800.0).round() as i32).to_le_bytes());
                    }
                }
                out.push(Event { op: 0xD8, payload: Payload::Blob(nb) });
            }
            op::AUTOMATION_LINK => {
                let b = ev.blob().ok_or("0xE3 without blob payload")?;
                let tgt = if b.len() == 20 {
                    u16::from_le_bytes([b[10], b[11]])
                } else {
                    0
                };
                if tgt >= 0x7000 {
                    let Some(strip) = strip_before_25(tgt) else { continue };
                    let off = (tgt - 0x7000) & 0x3F;
                    let nt = 0x2000 + strip * 0x40 + off;
                    let mut nb = b.to_vec();
                    nb[10..12].copy_from_slice(&nt.to_le_bytes());
                    links_rebased += 1;
                    out.push(Event { op: op::AUTOMATION_LINK, payload: Payload::Blob(nb) });
                } else {
                    out.push(ev.clone());
                }
            }
            _ => out.push(ev.clone()),
        }
    }

    let push = |n: usize, msg: String, to: &mut Vec<String>| {
        if n > 0 {
            to.push(msg);
        }
    };
    push(1, format!("version {version} -> {}", layout.version), &mut notes);
    push(deleted, format!("deleted {deleted} post-{label} events"), &mut notes);
    push(
        routes_converted,
        format!("converted {routes_converted} channel routes 0x68 -> 0x16"),
        &mut notes,
    );
    push(
        routes_dropped,
        format!("dropped {routes_dropped} duplicate 0x68 routes (0x16 already present)"),
        &mut notes,
    );
    push(markers, format!("wrapper marker 12 -> {} on {markers} plugins", layout.wrapper_state), &mut notes);
    push(
        clips_converted,
        format!("rewrote {clips_converted} playlist clips {clip_size} -> {} bytes", layout.clip_size),
        &mut notes,
    );
    push(
        clip_flags_cleared,
        format!("cleared the clip flag bits newer than {label} on {clip_flags_cleared} clips"),
        &mut notes,
    );
    if loops_lost > 0 {
        let s = if loops_lost == 1 { "" } else { "s" };
        warnings.push(format!("{loops_lost} pattern loop{s} lost, not in {label}"));
    }
    if clip_gains_lost > 0 {
        let s = if clip_gains_lost == 1 { "" } else { "s" };
        warnings.push(format!("clip gain lost on {clip_gains_lost} audio clip{s}, not in {label}"));
    }
    push(
        lanes_truncated,
        format!("truncated {lanes_truncated} lane records 70 -> {} bytes", layout.lane_len),
        &mut notes,
    );
    if let Some(fit) = &mixer {
        push(
            fit.missing,
            format!("added {} unused mixer inserts, {label} always stores 125", fit.missing),
            &mut notes,
        );
        if fit.dropped > 0 {
            let s = if fit.dropped == 1 { "" } else { "s" };
            warnings.push(format!(
                "{} mixer insert{s} above 125 dropped, not in {label}, channels on them go to the master",
                fit.dropped
            ));
        }
    }
    push(
        tables_expanded,
        format!("expanded {tables_expanded} mixer route tables to 127 bytes"),
        &mut notes,
    );
    push(
        e1_rebuilt,
        format!("rebuilt mixer param table to the {label} canonical 4697-record shape"),
        &mut notes,
    );
    push(
        e1_preset_rebuilt,
        format!("rebuilt mixer preset params to the {label} single-strip shape"),
        &mut notes,
    );
    push(
        params_rebased,
        format!("rebased {params_rebased} mixer param targets 0x7000 -> 0x2000"),
        &mut notes,
    );
    push(
        links_rebased,
        format!("rebased {links_rebased} automation link targets 0x7000 -> 0x2000"),
        &mut notes,
    );
    push(
        controls_rebased,
        format!("rebased {controls_rebased} initialised control targets 0x7000 -> 0x2000"),
        &mut notes,
    );
    push(
        d7_truncated,
        format!("truncated {d7_truncated} channel blobs 0xD7 to {} bytes", layout.d7_len),
        &mut notes,
    );
    push(
        clip_scales_applied,
        format!(
            "retimed {clip_scales_applied} playlist clips whose v25 stretch scale could not move to the channel"
        ),
        &mut notes,
    );
    push(
        channel_copies,
        format!(
            "copied {channel_copies} audio channels so each v25 clip stretch scale has its own channel"
        ),
        &mut notes,
    );
    push(
        channel_scales_folded,
        format!(
            "folded {channel_scales_folded} v25 clip stretch scales into {label} channel stretch times"
        ),
        &mut notes,
    );
    push(
        stretch_fixed,
        if layout.stretch_f32 {
            format!("rewrote {stretch_fixed} sampler stretch times u32 -> f32")
        } else {
            format!("rewrote {stretch_fixed} sampler stretch times f32 -> u32")
        },
        &mut notes,
    );
    push(
        end_trims_reconciled,
        format!(
            "reconciled {end_trims_reconciled} audio clip end trims to the {label} length recompute"
        ),
        &mut notes,
    );
    push(
        pattern_markers_dropped,
        format!("removed {pattern_markers_dropped} pattern time-signature markers (20.8 stores none)"),
        &mut notes,
    );
    if pattern_marker_nondefault {
        warnings.push(
            "a removed pattern time-signature marker was not the default 4/4 — the pattern time signature is lost"
                .into(),
        );
    }
    push(
        fades_emulated,
        format!(
            "emulated {fades_emulated} clip fades with {} channel-volume automation clips",
            fade_groups.len()
        ),
        &mut notes,
    );

    let leftovers: Vec<u8> = {
        let mut seen: Vec<u8> = out
            .iter()
            .map(|e| e.op)
            .filter(|o| !FL20_KNOWN_OPS.contains(o) && !layout.known_extra_ops.contains(o))
            .collect();
        seen.sort_unstable();
        seen.dedup();
        seen
    };
    if !leftovers.is_empty() {
        warnings.push(format!(
            "events kept that {} is not known to write ({})",
            layout.full_label,
            leftovers
                .iter()
                .map(|o| format!("0x{o:02X}"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    let n_channels = src.n_channels + fade_groups.len() as u16;
    let mut header_raw = src.header_raw.clone();
    header_raw[2..4].copy_from_slice(&n_channels.to_le_bytes());

    Ok(Outcome {
        flp: Flp {
            format: src.format,
            n_channels,
            ppq: src.ppq,
            header_raw,
            events: out,
            trailing: src.trailing.clone(),
        },
        notes,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v25_clip(len: u32, fade_in: f32, fade_out: f32, scale: f64) -> Vec<u8> {
        let mut rec = vec![0u8; 80];
        rec[8..12].copy_from_slice(&len.to_le_bytes());
        rec[12..16].copy_from_slice(&499i32.to_le_bytes());
        rec[24..28].copy_from_slice(&1234.5f32.to_le_bytes());
        rec[28..32].copy_from_slice(&2345.5f32.to_le_bytes());
        rec[CLIP_FADE_IN_OFFSET..CLIP_FADE_IN_OFFSET + 4].copy_from_slice(&fade_in.to_le_bytes());
        rec[40..44].copy_from_slice(&(-0.25f32).to_le_bytes());
        rec[CLIP_FADE_OUT_OFFSET..CLIP_FADE_OUT_OFFSET + 4]
            .copy_from_slice(&fade_out.to_le_bytes());
        rec[52..56].copy_from_slice(&1.0f32.to_le_bytes());
        rec[CLIP_STRETCH_SCALE_OFFSET..CLIP_STRETCH_SCALE_OFFSET + 8]
            .copy_from_slice(&scale.to_le_bytes());
        rec
    }

    fn trimmed_clip(pos: u32, len: u32, start_ms: f32, end_ms: f32) -> Vec<u8> {
        let mut rec = v25_clip(len, 0.0, 0.0, 1.0);
        rec[0..4].copy_from_slice(&pos.to_le_bytes());
        rec[CLIP_START_TRIM_OFFSET..CLIP_START_TRIM_OFFSET + 4]
            .copy_from_slice(&start_ms.to_le_bytes());
        rec[CLIP_END_TRIM_OFFSET..CLIP_END_TRIM_OFFSET + 4].copy_from_slice(&end_ms.to_le_bytes());
        rec
    }

    fn test_tick_ms() -> f64 {
        60_000.0 / (148.0 * 96.0)
    }

    fn converted_playlist(flp: &Flp) -> (Vec<u8>, Outcome) {
        let outcome = to_fl208(flp).unwrap();
        let blob = outcome
            .flp
            .events
            .iter()
            .find(|event| event.op == op::PLAYLIST)
            .and_then(Event::blob)
            .unwrap()
            .to_vec();
        (blob, outcome)
    }

    fn source_flp(playlist: Vec<u8>) -> Flp {
        source_flp_with_stretch(playlist, 24576.0)
    }

    fn source_flp_with_stretch(playlist: Vec<u8>, stretch: f32) -> Flp {
        let mut d7 = vec![0u8; 168];
        d7[96..100].copy_from_slice(&stretch.to_le_bytes());
        Flp {
            format: 0,
            n_channels: 1,
            ppq: 96,
            header_raw: vec![0, 0, 1, 0, 96, 0],
            events: vec![
                Event {
                    op: op::VERSION,
                    payload: Payload::Blob(b"25.1.3.4922\0".to_vec()),
                },
                Event {
                    op: op::TEMPO,
                    payload: Payload::U32(148_000),
                },
                Event {
                    op: op::CHANNEL_NEW,
                    payload: Payload::U16(0),
                },
                Event {
                    op: op::CHANNEL_KIND,
                    payload: Payload::U8(4),
                },
                Event { op: op::CHANNEL_DECO, payload: Payload::Blob(d7) },
                Event {
                    op: 0x63,
                    payload: Payload::U16(0),
                },
                Event {
                    op: op::PLAYLIST,
                    payload: Payload::Blob(playlist),
                },
            ],
            trailing: Vec::new(),
        }
    }

    #[test]
    fn converts_v25_fade_in_and_stretch_scale() {
        let source = v25_clip(192, 500.0, 250.0, 0.5);
        let outcome = to_fl208(&source_flp(source.clone())).unwrap();
        let playlist = outcome
            .flp
            .events
            .iter()
            .find(|event| event.op == op::PLAYLIST)
            .and_then(Event::blob)
            .unwrap();

        assert_eq!(outcome.flp.n_channels, 2);
        assert_eq!(playlist.len(), 64);
        assert_eq!(u32::from_le_bytes(playlist[8..12].try_into().unwrap()), 192);
        assert_eq!(&playlist[24..32], &source[24..32]);
        let d7 = outcome
            .flp
            .events
            .iter()
            .find(|event| event.op == op::CHANNEL_DECO)
            .and_then(Event::blob)
            .unwrap();
        assert_eq!(u32::from_le_bytes(d7[96..100].try_into().unwrap()), 12288);
        assert!(outcome.flp.events.iter().any(|event| event.op == 0xEA));
        assert!(outcome
            .notes
            .iter()
            .any(|note| note.contains("emulated 1 clip fades")));
    }

    #[test]
    fn fade_points_ramp_linearly_in_amplitude() {
        let g = FadeGroup {
            chan: 0,
            len_ticks: 0,
            fade_in_bits: 0,
            fade_out_bits: 0,
            auto_idx: 1,
            lane: 0,
            level: 0.78125,
            colour: 0,
            name: String::new(),
            len_beats: 32.0,
            fade_in_beats: 8.0,
            fade_out_beats: 4.0,
        };
        let pts = fade_points(&g);

        assert_eq!(pts[0].1, 0.0);
        assert_eq!(pts[0].3, 0);
        let restore = pts[pts.len() - 1];
        assert_eq!(restore, (0.0, g.level, 0.0, POINT_LAST));
        assert_eq!(pts[pts.len() - 2].1, 0.0);

        assert!(pts.iter().all(|p| p.2 == 0.0), "{pts:?}");
        let total: f64 = pts.iter().map(|p| p.0).sum();
        assert!((total - g.len_beats).abs() < 1e-9, "deltas summed to {total}");

        let exponent = 1.0 / FADE_KNOB_GAMMA;
        let rise = &pts[1..=FADE_GRID.len()];
        for (point, x) in rise.iter().zip(FADE_GRID) {
            assert!((point.1 - g.level * x.powf(exponent)).abs() < 1e-12, "{point:?} at {x}");
        }
        assert!(rise.windows(2).all(|w| w[0].1 < w[1].1), "{rise:?}");

        let fall = &pts[pts.len() - 1 - FADE_GRID.len()..pts.len() - 1];
        assert!(fall.windows(2).all(|w| w[0].1 > w[1].1), "{fall:?}");
        assert!((fall[0].1 - g.level * 0.74f64.powf(exponent)).abs() < 1e-12, "{fall:?}");
    }

    #[test]
    fn reconciles_wide_end_trim_on_stretched_channel() {
        let ratio = 0.5;
        let span = ratio * test_tick_ms();
        let mut playlist = Vec::new();
        for (i, len) in [96u32, 192, 384].into_iter().enumerate() {
            playlist.extend(trimmed_clip(i as u32 * 1000, len, 0.0, (len as f64 * span) as f32));
        }
        playlist.extend(trimmed_clip(9000, 192, 0.0, (194.0 * span) as f32));

        let (blob, outcome) = converted_playlist(&source_flp(playlist.clone()));
        assert_eq!(blob.len(), 4 * 32);
        for i in 0..3 {
            assert_eq!(&blob[i * 32 + 24..i * 32 + 32], &playlist[i * 80 + 24..i * 80 + 32]);
        }
        let end = f32::from_le_bytes(blob[3 * 32 + 28..3 * 32 + 32].try_into().unwrap());
        assert!((f64::from(end) - 192.0 * span).abs() < 0.05, "end trim was {end}");
        assert!(outcome
            .notes
            .iter()
            .any(|note| note == "reconciled 1 audio clip end trims to the v20 length recompute"));
        assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    }

    /* stored lengths come from the program rounding window/(R*tick) up: every window sits ~0.7
       of a tick short of its length. a ratio-averaging estimate of R lands low and rewrites
       trims that v20 would have reproduced exactly; the interval estimate must not touch them. */
    #[test]
    fn keeps_end_trims_whose_lengths_round_back_exactly() {
        let ratio = 1.15191;
        let span = ratio * test_tick_ms();
        let mut playlist = Vec::new();
        for (i, len) in [96u32, 192, 385, 24, 48, 128].into_iter().enumerate() {
            let window = (f64::from(len) - 0.3) * span;
            playlist.extend(trimmed_clip(i as u32 * 1000, len, 3615.0, 3615.0 + window as f32));
        }

        let (blob, outcome) = converted_playlist(&source_flp(playlist.clone()));
        for i in 0..6 {
            assert_eq!(
                &blob[i * 32 + 24..i * 32 + 32],
                &playlist[i * 80 + 24..i * 80 + 32],
                "clip {i} trim bytes changed"
            );
        }
        assert!(!outcome.notes.iter().any(|note| note.starts_with("reconciled")));
        assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    }

    #[test]
    fn warns_about_narrow_end_trim_on_stretched_channel() {
        let ratio = 0.5;
        let span = ratio * test_tick_ms();
        let mut playlist = Vec::new();
        for (i, len) in [96u32, 192, 384].into_iter().enumerate() {
            playlist.extend(trimmed_clip(i as u32 * 1000, len, 0.0, (len as f64 * span) as f32));
        }
        playlist.extend(trimmed_clip(9000, 192, 0.0, (180.0 * span) as f32));

        let (blob, outcome) = converted_playlist(&source_flp(playlist.clone()));
        assert_eq!(&blob[3 * 32 + 24..3 * 32 + 32], &playlist[3 * 80 + 24..3 * 80 + 32]);
        assert!(!outcome
            .notes
            .iter()
            .any(|note| note.starts_with("reconciled")));
        assert_eq!(
            outcome.warnings,
            vec![
                "channel 0 clip at 9000 is longer than its trim window, v20 shortens it on load"
                    .to_string()
            ]
        );
    }

    #[test]
    fn leaves_unstretched_channel_end_trims_alone() {
        let span = 0.5 * test_tick_ms();
        let mut playlist = Vec::new();
        for (i, len) in [96u32, 192, 384].into_iter().enumerate() {
            playlist.extend(trimmed_clip(i as u32 * 1000, len, 0.0, (len as f64 * span) as f32));
        }
        playlist.extend(trimmed_clip(9000, 192, 0.0, (194.0 * span) as f32));

        let source = source_flp_with_stretch(playlist.clone(), 0.0);
        let (blob, outcome) = converted_playlist(&source);
        for i in 0..4 {
            assert_eq!(&blob[i * 32 + 24..i * 32 + 32], &playlist[i * 80 + 24..i * 80 + 32]);
        }
        assert!(!outcome
            .notes
            .iter()
            .any(|note| note.starts_with("reconciled")));
        assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    }

    #[test]
    fn rebases_initialised_control_targets() {
        let span = 0.5 * test_tick_ms();
        let playlist = trimmed_clip(0, 192, 0.0, (192.0 * span) as f32);
        let mut d8 = vec![0u8; 24];
        d8[4] = 0;
        d8[6..8].copy_from_slice(&0x7001u16.to_le_bytes());
        d8[8..12].copy_from_slice(&12800i32.to_le_bytes());
        d8[16] = 1;
        d8[18..20].copy_from_slice(&0x2005u16.to_le_bytes());
        d8[20..24].copy_from_slice(&6400i32.to_le_bytes());

        let mut source = source_flp(playlist);
        source.events.push(Event { op: 0xD8, payload: Payload::Blob(d8) });
        let outcome = to_fl208(&source).unwrap();
        let blob = outcome
            .flp
            .events
            .iter()
            .find(|event| event.op == 0xD8)
            .and_then(Event::blob)
            .unwrap();

        assert_eq!(blob.len(), 24);
        assert_eq!(u16::from_le_bytes(blob[6..8].try_into().unwrap()), 0x2001);
        assert_eq!(u16::from_le_bytes(blob[18..20].try_into().unwrap()), 0x2005);
        assert!(outcome
            .notes
            .iter()
            .any(|note| note == "rebased 1 initialised control targets 0x7000 -> 0x2000"));
    }

    fn wrapper_flp(plugin: &str, marker: u32) -> Flp {
        let span = 0.5 * test_tick_ms();
        let mut source = source_flp(trimmed_clip(0, 192, 0.0, (192.0 * span) as f32));
        let mut name: Vec<u8> = plugin.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        name.extend_from_slice(&[0, 0]);
        let mut state = vec![0u8; 12];
        state[0..4].copy_from_slice(&marker.to_le_bytes());
        state[4..8].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        source.events.push(Event {
            op: op::PLUGIN_INTERNAL_NAME,
            payload: Payload::Blob(name),
        });
        source.events.push(Event { op: op::WRAPPER, payload: Payload::Blob(state) });
        source
    }

    fn converted_wrapper(plugin: &str, marker: u32) -> (Vec<u8>, Outcome) {
        let outcome = to_fl208(&wrapper_flp(plugin, marker)).unwrap();
        let blob = outcome
            .flp
            .events
            .iter()
            .find(|event| event.op == op::WRAPPER)
            .and_then(Event::blob)
            .unwrap()
            .to_vec();
        (blob, outcome)
    }

    #[test]
    fn keeps_native_plugin_wrapper_state_unchanged() {
        let (blob, outcome) = converted_wrapper("Fruity Love Philter", 786_435);
        assert_eq!(
            blob,
            wrapper_flp("Fruity Love Philter", 786_435)
                .events
                .iter()
                .find(|event| event.op == op::WRAPPER)
                .and_then(Event::blob)
                .unwrap()
        );
        assert!(!outcome.notes.iter().any(|note| note.contains("wrapper marker")));
    }

    #[test]
    fn rewrites_fruity_wrapper_state_version() {
        let (blob, outcome) = converted_wrapper("Fruity Wrapper", 12);
        assert_eq!(u32::from_le_bytes(blob[0..4].try_into().unwrap()), 10);
        assert_eq!(u32::from_le_bytes(blob[4..8].try_into().unwrap()), 0x1234_5678);
        assert!(outcome
            .notes
            .iter()
            .any(|note| note == "wrapper marker 12 -> 10 on 1 plugins"));
    }

    fn marker_flp(body: Vec<Event>) -> Flp {
        let mut events = vec![Event {
            op: op::VERSION,
            payload: Payload::Blob(b"25.1.3.4922\0".to_vec()),
        }];
        events.extend(body);
        Flp {
            format: 0,
            n_channels: 1,
            ppq: 96,
            header_raw: vec![0, 0, 1, 0, 96, 0],
            events,
            trailing: Vec::new(),
        }
    }

    fn marker_run(numerator: u8, denominator: u8) -> Vec<Event> {
        vec![
            Event { op: 0x94, payload: Payload::U32(0x0800_0000) },
            Event { op: 0x21, payload: Payload::U8(numerator) },
            Event { op: 0x22, payload: Payload::U8(denominator) },
            Event { op: 0x2E, payload: Payload::U8(0) },
            Event { op: 0x2D, payload: Payload::U8(0) },
            Event { op: 0xA8, payload: Payload::U32(0) },
            Event { op: 0x65, payload: Payload::U16(0) },
            Event {
                op: 0xCD,
                payload: Payload::Blob(vec![0x34, 0, 0x2F, 0, 0x34, 0, 0, 0]),
            },
        ]
    }

    fn converted_ops(flp: &Flp) -> (Vec<u8>, Outcome) {
        let outcome = to_fl208(flp).unwrap();
        let ops = outcome.flp.events.iter().map(|event| event.op).collect();
        (ops, outcome)
    }

    #[test]
    fn drops_pattern_time_signature_marker_run() {
        let mut body = vec![
            Event { op: op::PATTERN_NEW, payload: Payload::U16(1) },
            Event { op: 0x96, payload: Payload::U32(0x4000_0000) },
            Event { op: 0x9D, payload: Payload::U32(0xFFFF_FFFF) },
            Event { op: 0x9E, payload: Payload::U32(0xFFFF_FFFF) },
        ];
        body.extend(marker_run(4, 4));
        body.push(Event { op: 0xA4, payload: Payload::U32(0) });

        let (ops, outcome) = converted_ops(&marker_flp(body));
        assert_eq!(ops, vec![op::VERSION, op::PATTERN_NEW, 0x96, 0x9D, 0x9E, 0xA4]);
        assert!(outcome
            .notes
            .iter()
            .any(|note| note == "removed 1 pattern time-signature markers (20.8 stores none)"));
        assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    }

    #[test]
    fn keeps_arrangement_time_signature_marker() {
        let mut body = vec![
            Event { op: op::PATTERN_NEW, payload: Payload::U16(1) },
            Event { op: 0xA4, payload: Payload::U32(0) },
            Event { op: 0x63, payload: Payload::U16(0) },
        ];
        body.extend(marker_run(4, 4));

        let (ops, outcome) = converted_ops(&marker_flp(body));
        assert_eq!(
            ops,
            vec![op::VERSION, op::PATTERN_NEW, 0xA4, 0x63, 0x94, 0x21, 0x22, 0xCD]
        );
        assert!(!outcome.notes.iter().any(|note| note.starts_with("removed")));
        assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    }

    #[test]
    fn warns_about_dropped_non_default_pattern_marker() {
        let mut body = vec![Event { op: op::PATTERN_NEW, payload: Payload::U16(1) }];
        body.extend(marker_run(3, 4));
        body.push(Event { op: 0xA4, payload: Payload::U32(0) });

        let (ops, outcome) = converted_ops(&marker_flp(body));
        assert_eq!(ops, vec![op::VERSION, op::PATTERN_NEW, 0xA4]);
        assert_eq!(
            outcome.warnings,
            vec![
                "a removed pattern time-signature marker was not the default 4/4 — the pattern time signature is lost"
                    .to_string()
            ]
        );
    }

    #[test]
    fn deletes_post_25_pattern_and_header_events() {
        let body = vec![
            Event { op: 0xC0, payload: Payload::Blob(b"F\0L\0 \0S\0t\0u\0d\0i\0o\0".to_vec()) },
            Event { op: op::PATTERN_NEW, payload: Payload::U16(1) },
            Event { op: 0xA4, payload: Payload::U32(0) },
            Event { op: 0x34, payload: Payload::U8(0) },
            Event { op: 0xAB, payload: Payload::U32(0) },
            Event { op: 0xFC, payload: Payload::Blob(vec![0, 0]) },
            Event { op: 0xFD, payload: Payload::Blob(vec![0; 48]) },
        ];

        let (ops, outcome) = converted_ops(&marker_flp(body));
        assert_eq!(ops, vec![op::VERSION, op::PATTERN_NEW, 0xA4]);
        assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
        assert!(outcome
            .notes
            .iter()
            .any(|note| note == "deleted 5 post-v20 events"));
    }

    #[test]
    fn uses_fl20_length_floor_for_v25_scale() {
        for (len, expected) in [(96, 97), (48, 48), (192, 194), (385, 389)] {
            let rec = v25_clip(len, 0.0, 0.0, 0.988_417_187_181_706);
            assert_eq!(fl20_clip_length(&rec, 80, &[]), (expected, true));
        }
    }

    fn preset_params(base: u16, strip: u16, volume: i32) -> Vec<u8> {
        let mut b = Vec::new();
        let tgt = base + strip * 0x40;
        for slot in 0u16..10 {
            push_mixer_param(0, 0x1F, tgt + slot, 1, &mut b);
            push_mixer_param(1, 0x1F, tgt + slot, 12800, &mut b);
        }
        for (pid, default) in STRIP_PID_DEFAULTS {
            let v = if pid == 192 { volume } else { default };
            push_mixer_param(pid, 0x1F, tgt, v, &mut b);
        }
        b
    }

    fn mixer_preset(params: Vec<u8>) -> Flp {
        let mut flp = marker_flp(vec![Event {
            op: op::MIXER_PARAMS,
            payload: Payload::Blob(params),
        }]);
        flp.format = crate::flp::FORMAT_MIXER_PRESET;
        flp
    }

    fn converted_params(flp: &Flp) -> Vec<u8> {
        to_fl208(flp)
            .unwrap()
            .flp
            .events
            .iter()
            .find(|event| event.op == op::MIXER_PARAMS)
            .and_then(Event::blob)
            .unwrap()
            .to_vec()
    }

    #[test]
    fn mixer_preset_keeps_its_single_strip() {
        let source = preset_params(0x2000, 26, 3930);
        assert_eq!(converted_params(&mixer_preset(source.clone())), source);
    }

    #[test]
    fn mixer_preset_rebases_fl25_targets_in_place() {
        let converted = converted_params(&mixer_preset(preset_params(0x7000, 20, 15233)));
        assert_eq!(converted, preset_params(0x2000, 20, 15233));
    }

    #[test]
    fn project_table_is_still_full_size() {
        let mut flp = mixer_preset(preset_params(0x2000, 26, 3930));
        flp.format = crate::flp::FORMAT_PROJECT;
        assert_eq!(converted_params(&flp).len(), 4697 * 12);
    }

    fn playlist_of(outcome: &Outcome) -> Vec<u8> {
        outcome
            .flp
            .events
            .iter()
            .find(|e| e.op == op::PLAYLIST)
            .and_then(|e| e.blob())
            .unwrap()
            .to_vec()
    }

    fn stretch_of(outcome: &Outcome) -> u32 {
        let d7 = outcome
            .flp
            .events
            .iter()
            .find(|e| e.op == op::CHANNEL_DECO)
            .and_then(|e| e.blob())
            .unwrap();
        u32::from_le_bytes(d7[96..100].try_into().unwrap())
    }

    #[test]
    fn fl24_keeps_native_fades_and_f32_stretch() {
        let source = v25_clip(192, 500.0, 250.0, 0.5);
        let outcome = retarget(&source_flp_with_stretch(source.clone(), 1536.0), &FL24).unwrap();
        let playlist = playlist_of(&outcome);
        assert_eq!(playlist, source[..60]);
        assert_eq!(f32::from_bits(stretch_of(&outcome)), 768.0);
        assert!(outcome.flp.events.iter().all(|e| e.op != 0xEA));
        assert_eq!(outcome.flp.version().as_deref(), Some(FL24_VERSION));
    }

    #[test]
    fn fl21_writes_u32_stretch_and_60_byte_clips() {
        let source = v25_clip(192, 500.0, 0.0, 1.0);
        let outcome = retarget(&source_flp_with_stretch(source.clone(), 1536.0), &FL21).unwrap();
        assert_eq!(playlist_of(&outcome), source[..60]);
        assert_eq!(stretch_of(&outcome), 1536);
        assert_eq!(outcome.flp.version().as_deref(), Some(FL21_VERSION));
    }

    #[test]
    fn clip_flags_keep_the_two_bits_older_targets_write() {
        let mut playlist = Vec::new();
        for flags in [0x8008u32, 0x4001, 2, 0] {
            let mut rec = v25_clip(192, 0.0, 0.0, 1.0);
            rec[CLIP_FLAGS_OFFSET..CLIP_FLAGS_OFFSET + 4].copy_from_slice(&flags.to_le_bytes());
            playlist.extend_from_slice(&rec);
        }
        for layout in [&FL21, &FL24] {
            let outcome = retarget(&source_flp(playlist.clone()), layout).unwrap();
            let flags: Vec<u8> = playlist_of(&outcome)
                .chunks_exact(60)
                .flat_map(|rec| rec[CLIP_FLAGS_OFFSET..].to_vec())
                .collect();
            assert_eq!(flags, [0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0]);
            assert!(outcome.notes.iter().any(|n| n.ends_with("on 2 clips")));
        }
    }

    fn at_version(version: &str, playlist: Vec<u8>) -> Flp {
        let mut flp = source_flp(playlist);
        flp.events[0].payload = Payload::Blob(format!("{version}\0").into_bytes());
        flp
    }

    #[test]
    fn beta_saves_are_read_by_the_structures_they_hold() {
        for (version, major) in [
            ("20.0.5.681", 20),
            ("20.8.4.2576", 20),
            ("20.9.0.2747", 21),
            ("20.99.3000.3031", 21),
            ("21.2.3.4004", 21),
            ("21.2.99.4033", 24),
            ("24.1.2.4430", 24),
            ("24.2.99.4700", 25),
            ("26.1.6.5639", 26),
        ] {
            assert_eq!(at_version(version, Vec::new()).layout_major(), Some(major), "{version}");
        }

        let mut clip = v25_clip(192, 0.0, 0.0, 1.0);
        clip[4..6].copy_from_slice(&20480u16.to_le_bytes());
        /* 8 records of 60 bytes are also 15 records of 32 and 6 of 80 */
        let beta = at_version("20.99.3000.3031", clip[..60].repeat(8));
        assert_eq!(playlist_of(&to_fl208(&beta).unwrap()), clip[..32].repeat(8));
        assert!(retarget(&beta, &FL21).is_err());
        let beta = at_version("24.2.99.4700", clip[..80].repeat(3));
        assert_eq!(playlist_of(&retarget(&beta, &FL24).unwrap()), clip[..60].repeat(3));
    }

    #[test]
    fn pattern_loops_stay_for_21_and_24_and_are_dropped_for_20() {
        let mut flp = source_flp(v25_clip(192, 0.0, 0.0, 1.0));
        let channel = flp.events.iter().position(|e| e.op == op::CHANNEL_NEW).unwrap();
        flp.events.splice(channel..channel, [
            Event { op: op::PATTERN_NEW, payload: Payload::U16(1) },
            Event { op: CHANNEL_LOOP, payload: Payload::U32(0) },
            Event { op: 0xA1, payload: Payload::U32(-3i32 as u32) },
            Event { op: PATTERN_LOOP, payload: Payload::U8(1) },
            Event { op: 0xA2, payload: Payload::U32(1) },
        ]);
        let loops = |o: &Outcome| {
            o.flp.events.iter().filter(|e| [0x1A, 0xA0, 0xA1, 0xA2].contains(&e.op)).count()
        };
        let outcome = to_fl208(&flp).unwrap();
        assert_eq!((loops(&outcome), outcome.warnings), (0, vec!["2 pattern loops lost, not in v20".into()]));
        for layout in [&FL21, &FL24] {
            let outcome = retarget(&flp, layout).unwrap();
            assert_eq!((loops(&outcome), outcome.warnings.len()), (4, 0));
        }
    }

    #[test]
    fn a_lost_clip_gain_is_warned_about_on_audio_clips_only() {
        let mut playlist = Vec::new();
        for (item, gain) in [(0u16, 0.5f32), (0, 1.0), (0x5001, 0.5)] {
            let mut rec = v25_clip(192, 0.0, 0.0, 1.0);
            rec[6..8].copy_from_slice(&item.to_le_bytes());
            rec[CLIP_GAIN_OFFSET..CLIP_GAIN_OFFSET + 4].copy_from_slice(&gain.to_le_bytes());
            playlist.extend_from_slice(&rec);
        }
        let lost = |layout| retarget(&source_flp(playlist.clone()), layout).unwrap().warnings;
        assert_eq!(lost(&FL208), ["clip gain lost on 1 audio clip, not in v20"]);
        assert!(lost(&FL21).is_empty() && lost(&FL24).is_empty());
    }

    /* a 25+ mixer: master, inserts 1.., current. every insert goes to the master, current does not. */
    fn dynamic_mixer(blocks: usize) -> Vec<Event> {
        let mut events = Vec::new();
        for block in 0..blocks {
            let regular = block > 0 && block + 1 < blocks;
            let mut flags = vec![0u8; 12];
            flags[4] = if regular { 0x4C } else { 0x0C };
            flags[8] = (block % 251) as u8;
            events.extend([
                Event { op: 0x2A, payload: Payload::U8(0) },
                Event { op: op::INSERT_FLAGS, payload: Payload::Blob(flags) },
                Event { op: op::SLOT_CLOSE, payload: Payload::U16(0) },
                Event { op: op::ROUTE_TABLE, payload: Payload::Blob(vec![u8::from(regular)]) },
                Event { op: 0x31, payload: Payload::U8(0) },
                Event { op: INSERT_END, payload: Payload::U32(u32::MAX) },
            ]);
        }
        events
    }

    fn insert_blocks(flp: &Flp) -> Vec<(u8, u8, Vec<u8>)> {
        let blobs = |op: u8| flp.events.iter().filter(move |e| e.op == op).filter_map(Event::blob);
        blobs(op::INSERT_FLAGS)
            .zip(blobs(op::ROUTE_TABLE))
            .map(|(flags, routes)| (flags[4], flags[8], routes.to_vec()))
            .collect()
    }

    #[test]
    fn a_short_mixer_grows_to_127_blocks_and_keeps_current_last() {
        for layout in [&FL208, &FL21, &FL24] {
            let mut flp = source_flp(v25_clip(192, 0.0, 0.0, 1.0));
            flp.events.extend(dynamic_mixer(18));
            let outcome = retarget(&flp, layout).unwrap();
            let blocks = insert_blocks(&outcome.flp);
            assert_eq!(blocks.len(), 127, "{}", layout.label);
            assert!(blocks.iter().all(|(_, _, routes)| routes.len() == 127));
            assert_eq!((blocks[16].0, blocks[16].1, blocks[16].2[0]), (0x4C, 16, 1));
            assert!(blocks[17..126].iter().all(|b| (b.0, b.1, b.2[0]) == (0x4C, 0, 1)));
            assert_eq!((blocks[126].0, blocks[126].1, blocks[126].2[0]), (0x0C, 17, 0));
            let ends = outcome.flp.events.iter().filter(|e| e.op == INSERT_END).count();
            assert_eq!(ends, 127, "{}", layout.label);
            assert!(!outcome.flp.events.iter().any(|e| layout.delete_ops.contains(&e.op)));
            assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
        }
    }

    #[test]
    fn inserts_above_125_are_dropped_with_everything_that_targets_them() {
        let param = |strip: u16, pid: u8, value: i32| {
            let mut rec = Vec::new();
            push_mixer_param(pid, 0x1F, 0x7000 + strip * 0x40, value, &mut rec);
            rec
        };
        let link = |strip: u16| {
            let mut b = vec![0u8; 20];
            b[10..12].copy_from_slice(&(0x7000 + strip * 0x40).to_le_bytes());
            Event { op: op::AUTOMATION_LINK, payload: Payload::Blob(b) }
        };
        let mut flp = source_flp(v25_clip(192, 0.0, 0.0, 1.0));
        let channel = flp.events.iter().position(|e| e.op == op::CHANNEL_NEW).unwrap();
        let route = Event { op: op::CHANNEL_ROUTE_FL25, payload: Payload::U16(127) };
        flp.events.insert(channel + 1, route);
        flp.events.extend([link(125), link(127)]);
        flp.events.extend(dynamic_mixer(130));
        let table = [param(125, 192, 1), param(127, 192, 2), param(501, 192, 3)].concat();
        flp.events.push(Event { op: op::MIXER_PARAMS, payload: Payload::Blob(table) });

        let outcome = retarget(&flp, &FL21).unwrap();
        let blocks = insert_blocks(&outcome.flp);
        assert_eq!(blocks.len(), 127);
        assert_eq!((blocks[125].1, blocks[126].0, blocks[126].1), (125, 0x0C, 129));
        let find = |op: u8| outcome.flp.events.iter().filter(move |e| e.op == op);
        assert_eq!(find(op::CHANNEL_ROUTE).next().and_then(Event::value), Some(0));
        assert_eq!(find(op::AUTOMATION_LINK).count(), 1);
        let table = find(op::MIXER_PARAMS).next().and_then(Event::blob).unwrap();
        assert_eq!(table.len(), 4697 * 12);
        let volume = |strip: u16| {
            table
                .chunks_exact(12)
                .find(|r| r[4] == 192 && r[6..8] == (0x2000 + strip * 0x40).to_le_bytes())
                .map(|r| i32::from_le_bytes(r[8..12].try_into().unwrap()))
        };
        assert_eq!((volume(125), volume(126)), (Some(1), Some(3)));
        assert_eq!(
            outcome.warnings,
            ["3 mixer inserts above 125 dropped, not in v21, channels on them go to the master"]
        );

        flp.events[channel + 1].payload = Payload::U16(u16::MAX);
        let outcome = retarget(&flp, &FL21).unwrap();
        let route = outcome.flp.events.iter().find(|e| e.op == op::CHANNEL_ROUTE);
        assert_eq!(route.and_then(Event::value), Some(255));
    }

    #[test]
    fn sampler_fine_tune_survives_every_target() {
        let mut flp = source_flp_with_stretch(v25_clip(192, 0.0, 0.0, 1.0), 1536.0);
        let channel = flp.events.iter().position(|e| e.op == op::CHANNEL_NEW).unwrap();
        flp.events.insert(channel + 1, Event { op: 0x8E, payload: Payload::U32(100) });
        for layout in [&FL208, &FL21, &FL24] {
            let outcome = retarget(&flp, layout).unwrap();
            let kept = outcome.flp.events.iter().find(|e| e.op == 0x8E).map(|e| &e.payload);
            assert!(matches!(kept, Some(Payload::U32(100))), "{}", layout.label);
            assert!(!outcome.warnings.iter().any(|w| w.contains("0x8E")), "{}", layout.label);
            let known = |o: &u8| FL20_KNOWN_OPS.contains(o) || layout.known_extra_ops.contains(o);
            assert!(!layout.delete_ops.iter().any(known), "{}", layout.label);
        }
    }

    #[test]
    fn retarget_refuses_a_source_at_or_below_the_target() {
        let mut flp = source_flp_with_stretch(v25_clip(192, 0.0, 0.0, 1.0), 1536.0);
        flp.events[0].payload = Payload::Blob(b"24.2.2.4597 ".to_vec());
        assert!(retarget(&flp, &FL24).is_err());
        assert!(retarget(&flp, &FL21).is_ok());
    }
}
