use crate::convert::{push_mixer_param, STRIP_PID_DEFAULTS};
use crate::flp::{self, op, Event, Flp, Payload};

pub struct Preset {
    pub file_name: String,
    pub flp: Flp,
}

const PROJECT_HEADER_OPS: [u8; 5] = [op::VERSION, op::BUILD, 0xA9, 0x1C, 0x25];
const INSERT_HEADER_OPS: [u8; 4] = [0x95, 0x2A, 0x5F, INSERT_NAME];
const INSERT_NAME: u8 = 0xCC;

/* one FL mixer preset for each mixer track that holds an effect. the shape is the one genuine
   21.1 to 25.2 presets hold: the project header events, the track's colour, icon and name, its
   ten effect slots as they are, and the 32 records of its strip. */
pub fn mixer_presets(src: &Flp) -> Vec<Preset> {
    if !src.is_project() {
        return Vec::new();
    }
    let inserts: Vec<usize> =
        (0..src.events.len()).filter(|&i| src.events[i].op == op::INSERT_FLAGS).collect();
    let wide_targets = src.layout_major().is_some_and(|major| major >= 25);
    let mut presets = Vec::new();
    for (index, &flags) in inserts.iter().enumerate() {
        let end = inserts.get(index + 1).copied().unwrap_or(src.events.len());
        let Some(last_slot) = (flags..end).rev().find(|&i| src.events[i].op == op::SLOT_CLOSE) else {
            continue;
        };
        let slots = &src.events[flags..=last_slot];
        if !slots.iter().any(|e| matches!(e.op, op::PLUGIN_INTERNAL_NAME | op::WRAPPER)) {
            continue;
        }
        let mut header = flags;
        while header > 0 && INSERT_HEADER_OPS.contains(&src.events[header - 1].op) {
            header -= 1;
        }
        let current = index > 0 && index + 1 == inserts.len();
        let strip = match (current, wide_targets) {
            (true, true) => 501,
            _ => index as u16,
        };

        let mut events: Vec<Event> = PROJECT_HEADER_OPS
            .iter()
            .filter_map(|&wanted| src.events.iter().find(|e| e.op == wanted).cloned())
            .collect();
        events.extend_from_slice(&src.events[header..flags]);
        events.extend_from_slice(slots);
        events.push(Event { op: op::MIXER_PARAMS, payload: Payload::Blob(strip_params(src, strip)) });

        let mut header_raw = src.header_raw.clone();
        header_raw[0..2].copy_from_slice(&flp::FORMAT_MIXER_PRESET.to_le_bytes());
        let name = src.events[header..flags]
            .iter()
            .find(|e| e.op == INSERT_NAME)
            .and_then(Event::blob)
            .map(flp::utf16z)
            .unwrap_or_default();
        presets.push(Preset {
            file_name: preset_file_name(&name, index, current),
            flp: Flp {
                format: flp::FORMAT_MIXER_PRESET,
                n_channels: src.n_channels,
                ppq: src.ppq,
                header_raw,
                events,
                trailing: Vec::new(),
            },
        });
    }
    presets
}

fn strip_params(src: &Flp, strip: u16) -> Vec<u8> {
    let base: u16 = if src.layout_major().is_some_and(|major| major >= 25) { 0x7000 } else { 0x2000 };
    let first = base + strip * 0x40;
    let records: Vec<&[u8]> = src
        .events
        .iter()
        .filter(|e| e.op == op::MIXER_PARAMS)
        .filter_map(Event::blob)
        .flat_map(|b| b.chunks_exact(12))
        .collect();
    let value = |target: u16, pid: u8, default: i32| {
        records
            .iter()
            .find(|r| r[4] == pid && u16::from_le_bytes([r[6], r[7]]) == target)
            .map_or(default, |r| i32::from_le_bytes([r[8], r[9], r[10], r[11]]))
    };
    let mut out = Vec::with_capacity(32 * 12);
    for slot in 0..10 {
        push_mixer_param(0, 0x1F, first + slot, value(first + slot, 0, 1), &mut out);
        push_mixer_param(1, 0x1F, first + slot, value(first + slot, 1, 12800), &mut out);
    }
    for (pid, default) in STRIP_PID_DEFAULTS {
        push_mixer_param(pid, 0x1F, first, value(first, pid, default), &mut out);
    }
    out
}

fn preset_file_name(name: &str, index: usize, current: bool) -> String {
    let track = match index {
        0 => "master".to_string(),
        _ if current => "current".to_string(),
        _ => format!("insert {index}"),
    };
    let safe: String = name
        .chars()
        .map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c })
        .take(80)
        .collect();
    let safe = safe.trim();
    if safe.is_empty() {
        format!("{track}.fst")
    } else {
        format!("{safe} ({track}).fst")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blob(op: u8, bytes: &[u8]) -> Event {
        Event { op, payload: Payload::Blob(bytes.to_vec()) }
    }

    fn utf16(text: &str) -> Vec<u8> {
        text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect()
    }

    fn slot(index: u16) -> Event {
        Event { op: op::SLOT_CLOSE, payload: Payload::U16(index) }
    }

    #[test]
    fn exports_only_inserts_with_effects() {
        let mut params = Vec::new();
        push_mixer_param(1, 0x1F, 0x7000 + 0x40, 3667, &mut params);
        push_mixer_param(192, 0x1F, 0x7000 + 0x40, 10076, &mut params);
        push_mixer_param(192, 0x1F, 0x7000, 1, &mut params);
        let src = Flp {
            format: flp::FORMAT_PROJECT,
            n_channels: 1,
            ppq: 96,
            header_raw: vec![0, 0, 1, 0, 96, 0],
            events: vec![
                blob(op::VERSION, b"26.1.6.5639\0"),
                blob(op::INSERT_FLAGS, &[0; 12]),
                slot(0),
                blob(INSERT_NAME, &utf16("lead: vox")),
                blob(op::INSERT_FLAGS, &[0; 12]),
                blob(op::PLUGIN_INTERNAL_NAME, &utf16("Fruity Limiter")),
                blob(op::WRAPPER, &[7; 8]),
                slot(0),
                blob(op::ROUTE_TABLE, &[1]),
                blob(op::INSERT_FLAGS, &[0; 12]),
                slot(0),
                blob(op::MIXER_PARAMS, &params),
            ],
            trailing: Vec::new(),
        };
        let presets = mixer_presets(&src);
        assert_eq!(presets.len(), 1);
        let preset = &presets[0];
        assert_eq!(preset.file_name, "lead_ vox (insert 1).fst");
        assert!(preset.flp.is_mixer_preset());
        assert!(preset.flp.events.iter().all(|e| e.op != op::ROUTE_TABLE));
        let table = preset.flp.events.last().and_then(Event::blob).unwrap();
        assert_eq!(table.len(), 32 * 12);
        let value = |record: usize| i32::from_le_bytes(table[record * 12 + 8..][..4].try_into().unwrap());
        assert_eq!((value(1), value(3), value(20)), (3667, 12800, 10076));
        let bytes = flp::serialize(&preset.flp);
        assert!(flp::serialize(&flp::parse(&bytes).unwrap()) == bytes);
    }
}
