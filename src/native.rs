/* the targets that share these rules: 20.0.5, 21.2.3 and 24.2.2. the order matters: a target reads
   its own forms and every older one. */
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Era {
    Fl20,
    Fl21,
    Fl24,
}

struct Form(&'static str, Option<u32>, Option<usize>);

const fn both(name: &'static str, marker: u32, len: usize) -> Form {
    Form(name, Some(marker), Some(len))
}

const fn marked(name: &'static str, marker: u32) -> Form {
    Form(name, Some(marker), None)
}

/* the state opens with a parameter value, not with a version, so only the length identifies it. */
const fn sized(name: &'static str, len: usize) -> Form {
    Form(name, None, Some(len))
}

const fn tag(text: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*text)
}

/* some plugins open with u16 3 and a u16 state version. */
const fn v3(version: u32) -> u32 {
    version << 16 | 3
}

const FPC_VERSION: u32 = 512_025_603;

/* forms that a genuine save of 20.0.5 or older holds. */
const FORMS_FL20: &[Form] = &[
    both("3x Osc", 12, 92),
    marked("Autogun", v3(18)),
    both("BassDrum", tag(b"Kik1"), 1384),
    marked("BeepMap", 0),
    both("BooBass", 1, 16),
    marked("Control Surface", 1),
    marked("Dashboard", 2),
    marked("DirectWave", 37),
    both("Drumaxx", tag(b"DMS4"), 21644),
    both("Drumpad", tag(b"DMP3"), 292),
    marked("Edison", v3(12)),
    both("Effector", tag(b"FX01"), 316),
    both("EQUO", 4, 4143),
    marked("FL Keys", 1),
    marked("FPC", FPC_VERSION),
    both("Fruit Kick", 0, 32),
    sized("Fruity Balance", 8),
    both("Fruity Bass Boost", 1, 12),
    both("Fruity Chorus", 1, 52),
    both("Fruity Compressor", 2, 32),
    marked("Fruity Convolver", v3(15)),
    both("Fruity Dance", 1, 40),
    both("Fruity Delay", 1, 28),
    sized("Fruity Delay 2", 32),
    both("Fruity Delay 3", 1, 108),
    both("Fruity Delay Bank", 16, 792),
    both("Fruity DrumSynth Live", 3, 19467),
    both("Fruity DX10", 1, 92),
    marked("Fruity Envelope Controller", v3(6)),
    sized("Fruity Fast Dist", 20),
    both("Fruity Filter", 1, 28),
    both("Fruity Flanger", 1, 52),
    sized("Fruity Flangus", 32),
    marked("Fruity Formula Controller", 4),
    both("Fruity Granulizer", 5, 60),
    marked("Fruity HTML NoteBook", 1),
    both("Fruity Keyboard Controller", 2, 553),
    both("Fruity Limiter", 6, 168),
    sized("Fruity Multiband Compressor", 124),
    marked("Fruity NoteBook", 1000),
    marked("Fruity NoteBook 2", 0),
    sized("Fruity PanOMatic", 24),
    sized("Fruity Parametric EQ", 116),
    both("Fruity Parametric EQ 2", 3, 309),
    sized("Fruity Peak Controller", 42),
    both("Fruity Phaser", 1, 40),
    both("Fruity Reeverb", 1, 44),
    both("Fruity Reeverb 2", 10001, 66),
    sized("Fruity Send", 16),
    marked("Fruity Slicer", 15),
    sized("Fruity Soft Clipper", 8),
    both("Fruity Soundfont Player", 2, 68),
    both("Fruity Spectroman", 100, 19),
    sized("Fruity Squeeze", 52),
    sized("Fruity Stereo Enhancer", 24),
    sized("Fruity Stereo Shaper", 36),
    marked("Fruity Vocoder", 2),
    marked("Fruity WaveShaper", v3(2)),
    marked("Fruity X-Y Controller", 2),
    both("Fruity X-Y-Z Controller", 3, 560),
    both("GMS", tag(b"Syn4"), 4968),
    marked("Gross Beat", v3(8)),
    marked("Hardcore", tag(b"HCR1")),
    marked("Harmless", 12),
    marked("Harmor", v3(19)),
    marked("Maximus", v3(10)),
    marked("MiniSynth", tag(b"SLF\x99")),
    marked("Morphine", tag(b"Mor0")),
    marked("Newtone", 0),
    marked("Ogun", v3(18)),
    marked("Pitcher", tag(b"PTR1")),
    sized("Plucked!", 20),
    both("PoiZone", tag(b"Ver4"), 700),
    both("Sakura", tag(b"Skr1"), 596),
    both("Sawer", tag(b"Swr1"), 620),
    sized("SimSynth", 564),
    marked("Slicex", v3(6)),
    both("Soundgoodizer", 3, 12),
    marked("Sytrus", v3(24)),
    both("Toxic Biohazard", tag(b"TBi2"), 10050),
    both("Transient Processor", 1, 49),
    marked("Transistor Bass", 1),
    marked("Vocodex", v3(8)),
    both("Wasp", 1, 169),
    marked("Wave Candy", 9),
    marked("Wave Traveller", 1000),
];

/* forms that a genuine save of 21.2.3 or older holds, and no save of 20.0.5 or older. */
const FORMS_FL21: &[Form] = &[
    both("3x Osc", 14, 460),
    marked("Autogun", v3(19)),
    marked("BeepMap", 1),
    marked("DirectWave", 38),
    marked("Distructor", 5),
    marked("Edison", v3(13)),
    both("FL Slayer", 1, 120),
    both("FLEX", 1, 2707),
    both("Frequency Shifter", 4, 52),
    both("Frequency Splitter", 4, 113),
    both("Fruit Kick", 1, 400),
    both("Fruity Blood Overdrive", 3, 36),
    both("Fruity Dance", 2, 41),
    both("Fruity DrumSynth Live", 4, 19467),
    both("Fruity DX10", 2, 460),
    both("Fruity Fast LP", 1, 12),
    both("Fruity Filter", 2, 29),
    both("Fruity Free Filter", 1, 20),
    both("Fruity Free Filter", 2, 21),
    both("Fruity Limiter", 7, 169),
    marked("Fruity Love Philter", v3(12)),
    both("Fruity Mute 2", 1, 12),
    marked("Fruity Scratcher", SCRATCHER_OLDER),
    both("Fruity Voltage Controller", 2, 115),
    marked("Fruity WaveShaper", v3(4)),
    both("Hyper Chorus", 2, 52),
    both("Kepler", 3, KEPLER_LEN_OLDER),
    both("LuxeVerb", 7, LUXEVERB_LEN_7),
    marked("Maximus", v3(15)),
    both("MIDI Out", 6, 383),
    both("Multiband Delay", 7, 1795),
    marked("Ogun", v3(19)),
    both("Pitch Shifter", 7, 75),
    marked("SoundFont Player", 6),
    marked("Sytrus", v3(25)),
    marked("Transistor Bass", 2),
    both("Vintage Chorus", 1, 72),
    both("Vintage Phaser", 3, 149),
];

/* forms newer than 21.2.3 that 24.2.2 reads. a row that no 24 save holds rests on the release
   notes, or on a constant in the 24.2.2 plugin file. FORMAT.md names those rows. */
const FORMS_FL24: &[Form] = &[
    both("Fruity Keyboard Controller", 3, 554),
    marked("Fruity Scratcher", SCRATCHER_NEWER),
    both("Fruity Voltage Controller", 3, 123),
    both("Kepler", 4, KEPLER_LEN_OLDER),
    both("Kepler Exo", 1, 793),
    both("Low Lifter", 6, 82),
    both("LuxeVerb", 8, LUXEVERB_LEN_8),
    both("MIDI Out", 7, 383),
    both("Spreader", v3(1), 30),
    both("Transporter", 4, 94),
];

/* several generator states end with a copy of the channel's five 0xDA envelopes and 24 more
   bytes. the channel keeps its own 0xDA events, so a state without the copy loses nothing. */
const ENVELOPE_COPY: usize = 364;

const SCRATCHER_NEWER: u32 = 1_001_002;
const SCRATCHER_OLDER: u32 = 1_001_000;
const SCRATCHER_PATH_LEN: usize = 60;
const SCRATCHER_TAIL_DEFAULT: [u8; 6] = [1, 0xFF, 0xFF, 0xFF, 0xFF, 0];

const LUXEVERB_LEN_7: usize = 165;
const LUXEVERB_LEN_8: usize = 169;
const LUXEVERB_LEN_9: usize = 211;

/* Kepler keeps a u64 body length at 4, its version at 25, the parameter count at 29, and one f32
   per parameter from 33. 25.2 adds parameters 34 and 35 in front of a 12-byte tail. */
const KEPLER_BODY_LEN: usize = 4;
const KEPLER_VERSION: usize = 25;
const KEPLER_COUNT: usize = 29;
const KEPLER_ADDED: std::ops::Range<usize> = 169..177;
const KEPLER_LEN_NEWER: usize = 189;
const KEPLER_LEN_OLDER: usize = 181;

/* FPC ends with chunks (u32 id, u64 length, payload). chunk 4 (32 bytes) is always the last one.
   24.2 writes a one-byte chunk 5 in front of it. */
const FPC_LAST_CHUNK: [u8; 12] = [4, 0, 0, 0, 32, 0, 0, 0, 0, 0, 0, 0];
const FPC_ADDED_CHUNK: [u8; 12] = [5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0];

fn read_u32(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at + 4).map(|v| u32::from_le_bytes(v.try_into().unwrap()))
}

fn write_u32(b: &mut [u8], at: usize, value: u32) {
    b[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

fn marker_offset(name: &str, b: &[u8]) -> usize {
    if b.starts_with(b"SSLF") {
        8
    } else if name.eq_ignore_ascii_case("Kepler") {
        KEPLER_VERSION
    } else {
        0
    }
}

pub fn is_known_form(name: &str, b: &[u8], era: Era) -> bool {
    let marker = read_u32(b, marker_offset(name, b));
    [(Era::Fl20, FORMS_FL20), (Era::Fl21, FORMS_FL21), (Era::Fl24, FORMS_FL24)]
        .iter()
        .filter(|(since, _)| *since <= era)
        .flat_map(|(_, forms)| forms.iter())
        .any(|Form(plugin, version, len)| {
            plugin.eq_ignore_ascii_case(name)
                && version.map_or(true, |v| marker == Some(v))
                && len.map_or(true, |l| b.len() == l)
        })
}

pub struct Older {
    pub state: Vec<u8>,
    pub change: &'static str,
    pub lost: Option<&'static str>,
}

fn older(state: Vec<u8>, change: &'static str) -> Option<Older> {
    Some(Older { state, change, lost: None })
}

fn older_losing(
    state: Vec<u8>,
    change: &'static str,
    in_use: bool,
    setting: &'static str,
) -> Option<Older> {
    Some(Older { state, change, lost: in_use.then_some(setting) })
}

fn cut(b: &[u8], len: usize, version: u32) -> Vec<u8> {
    let mut nb = b[..len].to_vec();
    write_u32(&mut nb, 0, version);
    nb
}

fn retagged(b: &[u8], text: &[u8; 4]) -> Vec<u8> {
    let mut nb = b.to_vec();
    write_u32(&mut nb, 8, tag(text));
    nb
}

fn any_set(b: &[u8]) -> bool {
    b.iter().any(|&x| x != 0)
}

fn kepler(b: &[u8], era: Era) -> Option<Older> {
    let version = read_u32(b, KEPLER_VERSION)?;
    let has_added = b.len() == KEPLER_LEN_NEWER && read_u32(b, KEPLER_COUNT) == Some(36);
    let relabel = era <= Era::Fl21 && version == 4;
    if version != 4 || !(has_added || (relabel && b.len() == KEPLER_LEN_OLDER)) {
        return None;
    }
    let mut nb = b.to_vec();
    if has_added {
        nb.drain(KEPLER_ADDED);
        write_u32(&mut nb, KEPLER_BODY_LEN, (KEPLER_LEN_OLDER - 12) as u32);
        write_u32(&mut nb, KEPLER_COUNT, 34);
    }
    if relabel {
        write_u32(&mut nb, KEPLER_VERSION, 3);
    }
    older_losing(
        nb,
        if relabel { "4 -> 3" } else { "36 -> 34 parameters" },
        has_added && any_set(&b[KEPLER_ADDED]),
        "LFO retrig phase",
    )
}

fn luxeverb(b: &[u8], version: u32, era: Era) -> Option<Older> {
    let feedforward = match (version, b.len()) {
        (9, LUXEVERB_LEN_9) => any_set(&b[LUXEVERB_LEN_8..LUXEVERB_LEN_8 + 4]),
        (8, LUXEVERB_LEN_8) if era < Era::Fl24 => false,
        _ => return None,
    };
    if era == Era::Fl24 {
        return older_losing(
            cut(b, LUXEVERB_LEN_8, 8),
            "9 -> 8",
            feedforward,
            "feedforward pitch mode",
        );
    }
    let saturation_off = !any_set(&b[LUXEVERB_LEN_7..LUXEVERB_LEN_8]);
    older_losing(
        cut(b, LUXEVERB_LEN_7, 7),
        if version == 9 { "9 -> 7" } else { "8 -> 7" },
        feedforward || saturation_off,
        if feedforward { "feedforward pitch mode" } else { "saturation switch" },
    )
}

/* the form of a state that the target's plugin reads, rebuilt from a newer one. None when the
   state needs no change or when no rule covers it. FORMAT.md lists the evidence per plugin. */
pub fn older_form(name: &str, b: &[u8], era: Era) -> Option<Older> {
    let marker = read_u32(b, marker_offset(name, b))?;
    let n = b.len();
    let name = name.to_ascii_lowercase();

    let every_target = match (name.as_str(), marker, n) {
        ("bassdrum", m, _) if m == tag(b"Kik2") => older(retagged(b, b"Kik1"), "Kik2 -> Kik1"),
        ("drumaxx", m, _) if m == tag(b"DMS5") => older(retagged(b, b"DMS4"), "DMS5 -> DMS4"),
        ("fruity compressor", 3, 36) => {
            older_losing(cut(b, 32, 2), "3 -> 2", any_set(&b[32..]), "sidechain input")
        }
        ("fruity granulizer", 7, 428) => older(cut(b, 60, 5), "7 -> 5"),
        ("fruity notebook 2", 1, 17..) => older(cut(b, n - 4, 0), "1 -> 0"),
        ("fruity slicer", 16, _) if n > ENVELOPE_COPY + 4 => {
            older(cut(b, n - ENVELOPE_COPY, 15), "16 -> 15")
        }
        ("kepler", ..) => kepler(b, era),
        ("luxeverb", ..) => luxeverb(b, marker, era),
        _ => None,
    };
    if every_target.is_some() || era > Era::Fl21 {
        return every_target;
    }

    let up_to_21 = match (name.as_str(), marker, n) {
        ("fpc", FPC_VERSION, 58..)
            if b[n - 44..n - 32] == FPC_LAST_CHUNK && b[n - 57..n - 45] == FPC_ADDED_CHUNK =>
        {
            older([&b[..n - 57], &b[n - 44..]].concat(), "chunk 5 removed")
        }
        ("fruity keyboard controller", 3, 554) => {
            older_losing(cut(b, 553, 2), "3 -> 2", b[553] != 0, "link button")
        }
        ("fruity scratcher", SCRATCHER_NEWER, 70..)
            if read_u32(b, SCRATCHER_PATH_LEN) == Some((n - 70) as u32) =>
        {
            older_losing(
                cut(b, n - 6, SCRATCHER_OLDER),
                "1001002 -> 1001000",
                b[n - 6..] != SCRATCHER_TAIL_DEFAULT,
                "timecode setup",
            )
        }
        ("fruity voltage controller", 3, 123) => {
            older_losing(cut(b, 115, 2), "3 -> 2", any_set(&b[115..]), "note colour setting")
        }
        ("midi out", 7, 383) => older(cut(b, n, 6), "7 -> 6"),
        _ => None,
    };
    if up_to_21.is_some() || era > Era::Fl20 {
        return up_to_21;
    }

    match (name.as_str(), marker, n) {
        ("3x osc", 14, 460) => older(cut(b, 92, 12), "14 -> 12"),
        ("fruit kick", 1, 400) => older(cut(b, 32, 0), "1 -> 0"),
        ("fruity dance", 2, 41) => older(cut(b, 40, 1), "2 -> 1"),
        ("fruity dx10", 2, 460) => older(cut(b, 92, 1), "2 -> 1"),
        ("fruity filter", 2, 29) => older(cut(b, 28, 1), "2 -> 1"),
        ("fruity free filter", 2, 21) => older(cut(b, 20, 1), "2 -> 1"),
        ("fruity waveshaper", m, 108..) if m == v3(4) => older(cut(b, n - 2, v3(2)), "4 -> 2"),
        _ => None,
    }
}

#[derive(Default)]
pub struct Rewrites {
    changed: Vec<(String, &'static str, usize)>,
    lost: Vec<(String, &'static str, usize)>,
}

impl Rewrites {
    /* the state for the target, and whether the tables above list its form for that target. */
    pub fn apply(&mut self, name: &str, b: &[u8], era: Era) -> (Option<Vec<u8>>, bool) {
        let Some(older) = older_form(name, b, era) else {
            return (None, is_known_form(name, b, era));
        };
        bump(&mut self.changed, name, older.change);
        if let Some(setting) = older.lost {
            bump(&mut self.lost, name, setting);
        }
        let known = is_known_form(name, &older.state, era);
        (Some(older.state), known)
    }

    pub fn report(&self, target: &str, notes: &mut Vec<String>, warnings: &mut Vec<String>) {
        for (name, change, n) in &self.changed {
            let s = if *n == 1 { "" } else { "s" };
            notes.push(format!("{name} state {change} on {n} plugin{s}"));
        }
        for (name, setting, n) in &self.lost {
            let s = if *n == 1 { "" } else { "s" };
            warnings.push(format!("{setting} lost on {n} {name} plugin{s}, not in {target}"));
        }
    }
}

fn bump(list: &mut Vec<(String, &'static str, usize)>, name: &str, what: &'static str) {
    match list.iter_mut().find(|(n, w, _)| n == name && *w == what) {
        Some(entry) => entry.2 += 1,
        None => list.push((name.to_string(), what, 1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(version: u32, len: usize) -> Vec<u8> {
        let mut b: Vec<u8> = (0..len).map(|i| i as u8).collect();
        write_u32(&mut b, 0, version);
        b
    }

    fn tagged(text: &[u8; 4], len: usize) -> Vec<u8> {
        let mut b = state(0, len);
        b[..4].copy_from_slice(b"SSLF");
        write_u32(&mut b, 8, tag(text));
        b
    }

    #[test]
    fn cut_forms_keep_the_shared_body() {
        for (name, version, len, era, to, to_len) in [
            ("Fruity Slicer", 16, 418, Era::Fl24, 15, 54),
            ("Fruity granulizer", 7, 428, Era::Fl24, 5, 60),
            ("Fruity NoteBook 2", 1, 60, Era::Fl24, 0, 56),
            ("Fruity Compressor", 3, 36, Era::Fl24, 2, 32),
            ("Luxeverb", 9, 211, Era::Fl24, 8, 169),
            ("LuxeVerb", 9, 211, Era::Fl21, 7, 165),
            ("LuxeVerb", 8, 169, Era::Fl21, 7, 165),
            ("Fruity Keyboard Controller", 3, 554, Era::Fl21, 2, 553),
            ("Fruity Voltage Controller", 3, 123, Era::Fl21, 2, 115),
            ("MIDI Out", 7, 383, Era::Fl21, 6, 383),
            ("3x Osc", 14, 460, Era::Fl20, 12, 92),
            ("Fruit Kick", 1, 400, Era::Fl20, 0, 32),
            ("Fruity DX10", 2, 460, Era::Fl20, 1, 92),
            ("Fruity Dance", 2, 41, Era::Fl20, 1, 40),
            ("Fruity Filter", 2, 29, Era::Fl20, 1, 28),
            ("Fruity Free Filter", 2, 21, Era::Fl20, 1, 20),
            ("Fruity WaveShaper", v3(4), 108, Era::Fl20, v3(2), 106),
        ] {
            let b = state(version, len);
            let o = older_form(name, &b, era).unwrap_or_else(|| panic!("{name} not rewritten"));
            assert_eq!(read_u32(&o.state, 0), Some(to), "{name}");
            assert_eq!(o.state.len(), to_len, "{name}");
            assert_eq!(o.state[4..], b[4..to_len], "{name}");
            assert!(is_known_form(name, &o.state, Era::Fl24), "{name}");
        }
    }

    #[test]
    fn a_target_keeps_the_forms_it_writes() {
        for (name, version, len) in [
            ("Fruity Keyboard Controller", 3, 554),
            ("Fruity Voltage Controller", 3, 123),
            ("MIDI Out", 7, 383),
            ("LuxeVerb", 8, 169),
            ("Fruity Scratcher", SCRATCHER_NEWER, 70),
        ] {
            let b = state(version, len);
            assert!(older_form(name, &b, Era::Fl24).is_none(), "{name}");
            assert!(is_known_form(name, &b, Era::Fl24), "{name}");
            assert!(!is_known_form(name, &b, Era::Fl21), "{name}");
        }
        let osc = state(14, 460);
        assert!(older_form("3x Osc", &osc, Era::Fl21).is_none());
        assert!(is_known_form("3x Osc", &osc, Era::Fl21));
        assert!(!is_known_form("3x Osc", &osc, Era::Fl20));
    }

    #[test]
    fn a_new_state_version_is_not_a_known_form() {
        assert!(is_known_form("3x osc", &state(14, 460), Era::Fl24));
        assert!(!is_known_form("3x Osc", &state(15, 460), Era::Fl24));
        assert!(!is_known_form("3x Osc", &state(14, 461), Era::Fl24));
        assert!(is_known_form("Fruity Balance", &state(77, 8), Era::Fl20));
        assert!(!is_known_form("Fruity Balance", &state(77, 12), Era::Fl24));
        assert!(!is_known_form("Fruity Balance", &[], Era::Fl24));
    }

    #[test]
    fn drum_tags_step_back_one_version() {
        for (name, from, to, len) in
            [("Bassdrum", b"Kik2", b"Kik1", 1384), ("Drumaxx", b"DMS5", b"DMS4", 21644)]
        {
            let b = tagged(from, len);
            let o = older_form(name, &b, Era::Fl24).unwrap();
            assert_eq!(o.state, tagged(to, len));
            assert!(is_known_form(name, &o.state, Era::Fl20));
            assert!(older_form(name, &o.state, Era::Fl20).is_none());
        }
        assert_eq!(&tagged(b"Kik2", 16)[8..12], b"2kiK");
    }

    #[test]
    fn fpc_loses_only_chunk_5_and_only_before_24() {
        let mut head = state(FPC_VERSION, 40);
        head.extend_from_slice(&[3, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 7, 7]);
        let last = [&FPC_LAST_CHUNK[..], &[9; 32]].concat();
        let newer = [&head[..], &FPC_ADDED_CHUNK, &[1], &last].concat();
        let expected = [&head[..], &last].concat();
        assert_eq!(older_form("FPC", &newer, Era::Fl21).unwrap().state, expected);
        assert!(older_form("FPC", &newer, Era::Fl24).is_none());
        assert!(older_form("FPC", &expected, Era::Fl21).is_none());
    }

    #[test]
    fn kepler_drops_the_two_added_parameters() {
        let mut b = vec![0u8; KEPLER_LEN_NEWER];
        write_u32(&mut b, KEPLER_BODY_LEN, 177);
        write_u32(&mut b, KEPLER_VERSION, 4);
        write_u32(&mut b, KEPLER_COUNT, 36);
        b[165..169].copy_from_slice(&0.5f32.to_le_bytes());
        b[178..182].copy_from_slice(&1.0f32.to_le_bytes());

        let o = older_form("Kepler", &b, Era::Fl21).unwrap();
        assert_eq!(o.state.len(), KEPLER_LEN_OLDER);
        assert_eq!(read_u32(&o.state, KEPLER_BODY_LEN), Some(169));
        assert_eq!(read_u32(&o.state, KEPLER_VERSION), Some(3));
        assert_eq!(read_u32(&o.state, KEPLER_COUNT), Some(34));
        assert_eq!(o.state[165..169], 0.5f32.to_le_bytes());
        assert_eq!(o.state[170..174], 1.0f32.to_le_bytes());
        assert!(o.lost.is_none());
        assert!(is_known_form("Kepler", &o.state, Era::Fl21));

        let o = older_form("Kepler", &b, Era::Fl24).unwrap();
        assert_eq!(read_u32(&o.state, KEPLER_VERSION), Some(4));
        assert!(is_known_form("Kepler", &o.state, Era::Fl24));
        assert!(older_form("Kepler", &o.state, Era::Fl24).is_none());
        assert_eq!(
            read_u32(&older_form("Kepler", &o.state, Era::Fl21).unwrap().state, KEPLER_VERSION),
            Some(3)
        );

        b[KEPLER_ADDED.start + 3] = 0x3F;
        assert_eq!(older_form("Kepler", &b, Era::Fl21).unwrap().lost, Some("LFO retrig phase"));
    }

    #[test]
    fn scratcher_keeps_its_sample_path() {
        let path = b"%FLStudioData%\\loop.wav";
        let mut b = state(SCRATCHER_NEWER, 64);
        write_u32(&mut b, SCRATCHER_PATH_LEN, path.len() as u32);
        b.extend_from_slice(path);
        let body = b.len();
        b.extend_from_slice(&SCRATCHER_TAIL_DEFAULT);
        let o = older_form("Fruity Scratcher", &b, Era::Fl21).unwrap();
        assert_eq!(o.state.len(), body);
        assert_eq!(read_u32(&o.state, 0), Some(SCRATCHER_OLDER));
        assert_eq!(&o.state[64..], path);
        assert!(o.lost.is_none());
        write_u32(&mut b, SCRATCHER_PATH_LEN, 5);
        assert!(older_form("Fruity Scratcher", &b, Era::Fl21).is_none());
    }

    #[test]
    fn a_setting_without_a_field_in_the_target_is_reported() {
        let mut quiet = vec![0u8; 211];
        write_u32(&mut quiet, 0, 9);
        quiet[165] = 1;
        assert!(older_form("LuxeVerb", &quiet, Era::Fl21).unwrap().lost.is_none());
        let mut b = quiet.clone();
        b[169] = 1;
        assert_eq!(
            older_form("LuxeVerb", &b, Era::Fl24).unwrap().lost,
            Some("feedforward pitch mode")
        );
        let mut b = quiet;
        b[165] = 0;
        assert_eq!(older_form("LuxeVerb", &b, Era::Fl21).unwrap().lost, Some("saturation switch"));
        assert!(older_form("LuxeVerb", &b, Era::Fl24).unwrap().lost.is_none());

        let mut r = Rewrites::default();
        for tail in [0u8, 1, 1] {
            let mut b = vec![0u8; 36];
            write_u32(&mut b, 0, 3);
            b[32] = tail;
            let (state, known) = r.apply("Fruity Compressor", &b, Era::Fl21);
            assert_eq!((state.unwrap().len(), known), (32, true));
        }
        let (mut notes, mut warnings) = (Vec::new(), Vec::new());
        r.report("21.2", &mut notes, &mut warnings);
        assert_eq!(notes, ["Fruity Compressor state 3 -> 2 on 3 plugins"]);
        assert_eq!(warnings, ["sidechain input lost on 2 Fruity Compressor plugins, not in 21.2"]);
    }
}
