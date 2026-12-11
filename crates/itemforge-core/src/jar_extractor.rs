use crate::models::JarExtractReport;
use anyhow::{Context, Result};
use std::collections::BTreeSet;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use zip::ZipArchive;

/// Statically scans a local Minecraft plugin `.jar` (MMOItems / MythicLib / MythicMobs)
/// by parsing `.class` file names and JVM constant pool UTF-8 entries — zero Java execution.
pub fn extract_schema_from_jar(jar_path: &Path) -> Result<JarExtractReport> {
    let file = File::open(jar_path).with_context(|| format!("Cannot open jar: {}", jar_path.display()))?;
    let mut archive = ZipArchive::new(file).context("Invalid ZIP/JAR archive")?;

    let mut stats = BTreeSet::new();
    let mut skills = BTreeSet::new();
    let mut mechanics = BTreeSet::new();
    let mut targeters = BTreeSet::new();
    let mut conditions = BTreeSet::new();

    let mut is_mmoitems = false;
    let mut is_mythiclib = false;
    let mut is_mythicmobs = false;

    for i in 0..archive.len() {
        let Ok(mut entry) = archive.by_index(i) else {
            continue;
        };
        let name = entry.name().to_string();
        if !name.ends_with(".class") || name.contains('$') {
            continue;
        }

        if name.contains("net/Indyuce/mmoitems/") {
            is_mmoitems = true;
            if name.contains("/stat/") {
                if let Some(stem) = class_stem(&name) {
                    if !stem.ends_with("Stat") || stem.len() > 4 {
                        let key = camel_to_kebab(&stem);
                        if key.len() >= 3 && !key.contains("type") && !key.contains("handler") {
                            stats.insert(key);
                        }
                    }
                }
                // Also inspect constant pool for UPPER_SNAKE stat IDs
                let mut buf = Vec::new();
                if entry.read_to_end(&mut buf).is_ok() {
                    for s in parse_jvm_utf8_constants(&buf) {
                        if is_upper_snake_id(&s) && s.len() >= 4 && s.len() <= 36 {
                            stats.insert(s.to_lowercase().replace('_', "-"));
                        }
                    }
                }
            }
        } else if name.contains("io/lumine/mythic/lib/") {
            is_mythiclib = true;
            if name.contains("/skill/handler/def/") {
                if let Some(stem) = class_stem(&name) {
                    let id = camel_to_upper_snake(&stem);
                    if id.len() >= 3 && !id.ends_with("HANDLER") {
                        skills.insert(id);
                    }
                }
            }
        } else if name.contains("io/lumine/mythic/core/skills/") {
            is_mythicmobs = true;
            if name.contains("/mechanics/") {
                if let Some(stem) = class_stem(&name) {
                    if let Some(clean) = stem.strip_suffix("Mechanic") {
                        if !clean.is_empty() {
                            mechanics.insert(clean.to_lowercase());
                        }
                    }
                }
            } else if name.contains("/targeters/") {
                if let Some(stem) = class_stem(&name) {
                    if let Some(clean) = stem.strip_suffix("Targeter") {
                        if !clean.is_empty() {
                            targeters.insert(format!("@{}", clean));
                        }
                    }
                }
            } else if name.contains("/conditions/") {
                if let Some(stem) = class_stem(&name) {
                    if let Some(clean) = stem.strip_suffix("Condition") {
                        if !clean.is_empty() {
                            conditions.insert(clean.to_lowercase());
                        }
                    }
                }
            }
        }
    }

    let plugin_kind = if is_mmoitems {
        "MMOItems"
    } else if is_mythiclib {
        "MythicLib"
    } else if is_mythicmobs {
        "MythicMobs"
    } else {
        "UnknownPlugin"
    }
    .to_string();

    Ok(JarExtractReport {
        jar_path: jar_path.to_string_lossy().to_string(),
        plugin_kind,
        extracted_stats: stats.into_iter().collect(),
        extracted_skills: skills.into_iter().collect(),
        extracted_mechanics: mechanics.into_iter().collect(),
        extracted_targeters: targeters.into_iter().collect(),
        extracted_conditions: conditions.into_iter().collect(),
    })
}

fn class_stem(path: &str) -> Option<String> {
    let file = path.rsplit('/').next()?;
    file.strip_suffix(".class").map(String::from)
}

fn camel_to_kebab(s: &str) -> String {
    let mut out = String::new();
    for (idx, ch) in s.chars().enumerate() {
        if ch.is_uppercase() && idx > 0 {
            out.push('-');
        }
        out.push(ch.to_ascii_lowercase());
    }
    out
}

fn camel_to_upper_snake(s: &str) -> String {
    let mut out = String::new();
    for (idx, ch) in s.chars().enumerate() {
        if ch.is_uppercase() && idx > 0 {
            out.push('_');
        }
        out.push(ch.to_ascii_uppercase());
    }
    out
}

fn is_upper_snake_id(s: &str) -> bool {
    s.contains('_')
        && s.chars()
            .all(|c| c.is_ascii_uppercase() || c == '_')
        && !s.starts_with('_')
        && !s.ends_with('_')
}

/// Minimal JVM classfile constant-pool reader extracting CONSTANT_Utf8 (tag = 1) strings.
fn parse_jvm_utf8_constants(bytes: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    if bytes.len() < 10 || bytes[0..4] != [0xCA, 0xFE, 0xBA, 0xBE] {
        return out;
    }
    let cp_count = u16::from_be_bytes([bytes[8], bytes[9]]) as usize;
    let mut pos = 10usize;
    let mut idx = 1usize;
    while idx < cp_count && pos < bytes.len() {
        let tag = bytes[pos];
        pos += 1;
        match tag {
            1 => {
                if pos + 2 > bytes.len() {
                    break;
                }
                let len = u16::from_be_bytes([bytes[pos], bytes[pos + 1]]) as usize;
                pos += 2;
                if pos + len > bytes.len() {
                    break;
                }
                if let Ok(s) = std::str::from_utf8(&bytes[pos..pos + len]) {
                    out.push(s.to_string());
                }
                pos += len;
            }
            3 | 4 | 9 | 10 | 11 | 12 | 17 | 18 => pos += 4,
            5 | 6 => {
                pos += 8;
                idx += 1; // Long & Double occupy two slots
            }
            7 | 8 | 16 | 19 | 20 => pos += 2,
            15 => pos += 3,
            _ => break,
        }
        idx += 1;
    }
    out
}
