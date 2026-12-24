use std::path::{Path, PathBuf};

use crate::convert::Outcome;
use crate::{bitmap, convert10, convert200, convert24, flp, info, package, presets};

pub struct LoadedProject {
    pub path: PathBuf,
    pub zip_entry: Option<String>,
    pub file_size: usize,
    pub flp: flp::Flp,
    pub info: info::ProjectInfo,
    pub roundtrip_ok: bool,
    pub hostile_bitmaps: usize,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    Fl20,
    Fl21,
    Fl24,
    Fl10,
    Clean,
}

impl Target {
    pub fn suffix(self) -> &'static str {
        match self {
            Target::Fl20 => "_easy",
            Target::Fl21 => "_easy21",
            Target::Fl24 => "_easy24",
            Target::Fl10 => "_easy10",
            Target::Clean => "_clean",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Target::Fl20 => "v20",
            Target::Fl21 => "v21",
            Target::Fl24 => "v24",
            Target::Fl10 => "v10",
            Target::Clean => "clean",
        }
    }

    pub fn applicable(self, major: u32, minor: u32) -> bool {
        match self {
            Target::Fl20 => major > 20 || (major == 20 && minor > 0),
            Target::Fl21 => major > 21,
            Target::Fl24 => major > 24,
            Target::Fl10 => major > 10,
            Target::Clean => true,
        }
    }
}

pub struct ConvertDone {
    pub target: Target,
    pub out: PathBuf,
    pub notes: Vec<String>,
    pub warnings: Vec<String>,
    pub presets: Option<Presets>,
}

pub struct Presets {
    pub folder: PathBuf,
    pub count: usize,
}

pub fn load(path: &Path) -> Result<LoadedProject, String> {
    let is_zip = path
        .extension()
        .map(|e| e.eq_ignore_ascii_case("zip"))
        .unwrap_or(false);
    let (zip_entry, bytes) = if is_zip {
        let (name, bytes) = package::read_flp_from_zip(path)?;
        (Some(name), bytes)
    } else {
        (None, std::fs::read(path).map_err(|e| e.to_string())?)
    };

    let parsed = flp::parse(&bytes)?;
    let roundtrip_ok = flp::serialize(&parsed) == bytes;
    let project_info = info::extract(&parsed);
    let mut hostile_bitmaps = bitmap::count(&parsed);
    if let Some(entry) = &zip_entry {
        hostile_bitmaps += package::count_hostile_entries(path, entry)?;
    }
    Ok(LoadedProject {
        path: path.to_path_buf(),
        zip_entry,
        file_size: bytes.len(),
        flp: parsed,
        info: project_info,
        roundtrip_ok,
        hostile_bitmaps,
    })
}

pub fn convert_and_write(l: &LoadedProject, target: Target) -> Result<ConvertDone, String> {
    if target == Target::Clean {
        return clean_and_write(l);
    }
    if !l.roundtrip_ok {
        return Err("file not read byte-exact, conversion off".into());
    }
    let mut outcome = convert(&l.flp, target)?;
    let mut neutralized = bitmap::neutralize(&mut outcome.flp);
    let bytes = flp::serialize(&outcome.flp);
    let out = output_path(l, target);
    neutralized += write_output(l, &bytes, &out)?;
    if neutralized > 0 {
        outcome.warnings.push(format!("{} neutralized", hostile_bitmap_text(neutralized)));
    }
    let presets = write_presets(l, Some(target)).unwrap_or_else(|error| {
        outcome.warnings.push(format!("mixer presets not written: {error}"));
        None
    });
    Ok(ConvertDone { target, out, notes: outcome.notes, warnings: outcome.warnings, presets })
}

fn convert(src: &flp::Flp, target: Target) -> Result<Outcome, String> {
    match target {
        Target::Fl20 => convert200::to_fl200(src),
        Target::Fl21 => convert24::to_fl21(src),
        Target::Fl24 => convert24::to_fl24(src),
        Target::Fl10 => convert10::to_fl10(src),
        Target::Clean => unreachable!(),
    }
}

/* one .fst for each mixer track with effects, in a folder next to the input. no target keeps the
   version of the source. */
pub fn write_presets(l: &LoadedProject, target: Option<Target>) -> Result<Option<Presets>, String> {
    if !l.roundtrip_ok {
        return Err("file not read byte-exact, export off".into());
    }
    let found = presets::mixer_presets(&l.flp);
    if found.is_empty() {
        return Ok(None);
    }
    let stem = l
        .path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "project".into());
    let folder = l.path.with_file_name(format!("{stem}{}_presets", target.map_or("", Target::suffix)));
    let mut count = 0;
    for preset in found {
        let mut out = match target {
            Some(target) => convert(&preset.flp, target)?.flp,
            None => preset.flp,
        };
        /* a target can drop every effect of a track, so nothing is left to save */
        if info::extract(&out).effects.is_empty() {
            continue;
        }
        bitmap::neutralize(&mut out);
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        std::fs::write(folder.join(&preset.file_name), flp::serialize(&out)).map_err(|e| e.to_string())?;
        count += 1;
    }
    Ok((count > 0).then_some(Presets { folder, count }))
}

pub fn hostile_bitmap_text(n: usize) -> String {
    format!(
        "{n} bitmap{} with a negative palette count (the FL 12.5 to 26.1 palette overflow)",
        convert200::plural(n)
    )
}

fn output_path(l: &LoadedProject, target: Target) -> PathBuf {
    let stem = l
        .path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "project".into());
    let ext = if l.zip_entry.is_some() {
        "zip".to_string()
    } else {
        l.path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .filter(|e| e == "fst")
            .unwrap_or_else(|| "flp".into())
    };
    l.path.with_file_name(format!("{stem}{}.{ext}", target.suffix()))
}

fn write_output(l: &LoadedProject, bytes: &[u8], out: &Path) -> Result<usize, String> {
    if let Some(entry) = &l.zip_entry {
        package::write_zip_with_flp(&l.path, entry, bytes, out)
    } else {
        std::fs::write(out, bytes).map_err(|e| e.to_string())?;
        Ok(0)
    }
}

/* Works on the raw bytes, so a file that fails the roundtrip gate can still be cleaned. */
pub fn clean_and_write(l: &LoadedProject) -> Result<ConvertDone, String> {
    let mut bytes = match &l.zip_entry {
        Some(_) => package::read_flp_from_zip(&l.path)?.1,
        None => std::fs::read(&l.path).map_err(|e| e.to_string())?,
    };
    let mut neutralized = bitmap::neutralize_bytes(&mut bytes, false);
    let out = output_path(l, Target::Clean);
    neutralized += write_output(l, &bytes, &out)?;
    let notes = vec![if neutralized > 0 {
        format!("{} neutralized", hostile_bitmap_text(neutralized))
    } else {
        "no hostile bitmaps, file copied unchanged".to_string()
    }];
    Ok(ConvertDone { target: Target::Clean, out, notes, warnings: Vec::new(), presets: None })
}
