use crate::models::{ItemDocument, TooltipLine, TooltipRenderResult, TooltipSpan, WorkspaceData};
use regex::Regex;
use std::sync::OnceLock;

/// Renders a complete Minecraft Tooltip for an item using the workspace's `lore-format.yml`,
/// tiers, sets, custom stats, and MythicLib skill lore.
pub fn render_item_tooltip(
    item: &ItemDocument,
    ws: &WorkspaceData,
    show_raw_placeholders: bool,
) -> TooltipRenderResult {
    let title = parse_mc_line(&item.name);
    let mut raw_lines: Vec<String> = Vec::new();

    if show_raw_placeholders {
        for tpl in &ws.lore_format {
            raw_lines.push(tpl.clone());
        }
    } else {
        let mut rendered_stat_keys = std::collections::HashSet::new();
        for tpl in &ws.lore_format {
            let trimmed = tpl.trim();
            if trimmed.starts_with('{') && trimmed.ends_with('}') && !trimmed[1..trimmed.len() - 1].contains('{') {
                rendered_stat_keys.insert(trimmed[1..trimmed.len() - 1].to_string());
            }
            let expanded = expand_lore_template_line(tpl, item, ws);
            for line in expanded {
                raw_lines.push(line);
            }
        }
        // Render any remaining numeric stats present on the item that aren't explicitly listed in lore-format.yml
        for (k, v) in &item.numeric_stats {
            if !rendered_stat_keys.contains(k) {
                raw_lines.push(format_stat_lore_line(k, &v.format_display(), ws));
            }
        }
        // Append Elements, Enchantments, and Permanent Effects if not explicitly handled in lore-format
        for (el_name, stats) in &item.elements {
            for (stat_type, val) in stats {
                let color = match el_name.as_str() {
                    "fire" => "&c",
                    "ice" | "water" => "&b",
                    "thunder" | "lightning" => "&e",
                    "earth" => "&6",
                    "wind" => "&a",
                    "darkness" | "dark" => "&5",
                    "light" => "&f",
                    _ => "&d",
                };
                raw_lines.push(format!(
                    "{}✦ Nguyên tố {} ({}): &f+{}",
                    color,
                    el_name.to_uppercase(),
                    stat_type,
                    crate::models::format_num(*val)
                ));
            }
        }
        if !item.enchants.is_empty() && !item.hide_flags {
            for (en, lvl) in &item.enchants {
                raw_lines.push(format!("&9• Phù phép: &7{} {}", en.replace('_', " "), lvl));
            }
        }
        if !item.perm_effects.is_empty() {
            for (eff, lvl) in &item.perm_effects {
                raw_lines.push(format!("&d✧ Hiệu ứng nội tại: &f{} {}", eff, lvl));
            }
        }
    }

    // Collapse consecutive separator bars and leading/trailing bars
    let mut cleaned: Vec<String> = Vec::new();
    for line in raw_lines {
        let is_bar = line == "__BAR__";
        if is_bar {
            if cleaned.is_empty() || cleaned.last().map(|s| s.as_str()) == Some("&8&m--------------------------") {
                continue;
            }
            cleaned.push("&8&m--------------------------".into());
        } else {
            cleaned.push(line);
        }
    }
    while cleaned.last().map(|s| s.as_str()) == Some("&8&m--------------------------") {
        cleaned.pop();
    }

    let lines = cleaned.iter().map(|l| parse_mc_line(l)).collect();
    TooltipRenderResult { title, lines }
}

fn expand_lore_template_line(tpl: &str, item: &ItemDocument, ws: &WorkspaceData) -> Vec<String> {
    let trimmed = tpl.trim();
    if trimmed == "{bar}" {
        return vec!["__BAR__".into()];
    }
    if trimmed == "{lore}" {
        return item.lore.clone();
    }
    if trimmed == "{ability}" {
        let mut out = Vec::new();
        for ab in &item.abilities {
            let skill_label = ws
                .mythiclib_skills
                .iter()
                .find(|s| s.id.eq_ignore_ascii_case(&ab.skill_type))
                .map(|s| s.name.clone())
                .unwrap_or_else(|| ab.skill_type.replace('_', " "));
            out.push(format!(
                "&6✦ &e{} &8[&7{}&8]",
                skill_label,
                ab.mode.replace('_', " ")
            ));
            if let Some(ml) = ws
                .mythiclib_skills
                .iter()
                .find(|s| s.id.eq_ignore_ascii_case(&ab.skill_type))
            {
                for l in &ml.lore {
                    let mut resolved = l.clone();
                    for (mk, mv) in &ab.modifiers {
                        resolved = resolved.replace(
                            &format!("<modifier.{}>", mk),
                            &crate::models::format_num(*mv),
                        );
                    }
                    out.push(resolved);
                }
            } else if !ab.modifiers.is_empty() {
                let parts: Vec<String> = ab
                    .modifiers
                    .iter()
                    .map(|(k, v)| format!("&7{}: &f{}", k, crate::models::format_num(*v)))
                    .collect();
                out.push(format!("  {}", parts.join(" &8| ")));
            }
        }
        return out;
    }
    if trimmed == "{gem-stones}" {
        return item
            .gem_sockets
            .iter()
            .map(|color| format!("&a◆ &7Lỗ Ngọc Trống (&f{}&7)", color))
            .collect();
    }
    if trimmed == "{set}" {
        if let Some(set_id) = &item.set {
            if let Some(set_def) = ws.sets.iter().find(|s| s.id.eq_ignore_ascii_case(set_id)) {
                if !set_def.lore_tag.is_empty() {
                    return set_def
                        .lore_tag
                        .iter()
                        .map(|l| l.replace("{pieces}", "1"))
                        .collect();
                }
                return vec![format!("&6Bộ: {}", set_def.name)];
            }
        }
        return Vec::new();
    }
    if trimmed == "{required-level}" {
        if let Some(lvl) = item.required_level {
            return vec![format!("&7Yêu cầu cấp độ: &e{}", lvl)];
        }
        return Vec::new();
    }
    if trimmed == "{required-class}" {
        if !item.required_class.is_empty() {
            return vec![format!("&7Hệ phái: &b{}", item.required_class.join(", "))];
        }
        return Vec::new();
    }
    if trimmed == "{soulbound}" {
        if let Some(sb) = item.soulbound_level {
            return vec![format!("&cKhóa Linh Hồn Cấp {}", sb)];
        }
        return Vec::new();
    }

    // Single stat placeholder like `{attack-damage}`
    if trimmed.starts_with('{') && trimmed.ends_with('}') && !trimmed[1..trimmed.len() - 1].contains('{') {
        let key = &trimmed[1..trimmed.len() - 1];
        if let Some(stat) = item.numeric_stats.get(key) {
            let formatted = format_stat_lore_line(key, &stat.format_display(), ws);
            return vec![formatted];
        }
        return Vec::new();
    }

    // Inline replacement (e.g., `&8[ {tier} &8] &7{item-type}`)
    let mut line = tpl.to_string();
    if line.contains("{tier}") {
        if let Some(tid) = item.tier.as_ref().filter(|s| !s.trim().is_empty()) {
            let tier_text = ws
                .tiers
                .iter()
                .find(|t| t.id.eq_ignore_ascii_case(tid))
                .map(|t| t.name.clone())
                .unwrap_or_else(|| tid.clone());
            line = line.replace("{tier}", &tier_text);
        } else {
            // Tier is disabled on this item: strip bracketed `{tier}` cleanly
            line = line
                .replace("&8[ {tier} &8] ", "")
                .replace("[ {tier} ] ", "")
                .replace("[{tier}] ", "")
                .replace("{tier}", "")
                .trim()
                .to_string();
            if line.is_empty() {
                return Vec::new();
            }
        }
    }
    if line.contains("{item-type}") {
        line = line.replace("{item-type}", &item.item_type);
    }
    for (k, v) in &item.numeric_stats {
        let ph = format!("{{{}}}", k);
        if line.contains(&ph) {
            line = line.replace(&ph, &v.format_display());
        }
    }
    vec![line]
}

fn format_stat_lore_line(key: &str, value: &str, ws: &WorkspaceData) -> String {
    if let Some(cs) = ws.custom_stats.iter().find(|c| c.key == key) {
        if let Some(fmt) = &cs.lore_format {
            return fmt.replace("{value}", value);
        }
        return format!("&e✦ {}: &f+{}", cs.name, value);
    }
    match key {
        "attack-damage" => format!("&c⚔ Sát Thương: &f+{}", value),
        "attack-speed" => format!("&e⚡ Tốc Độ Đánh: &f{}", value),
        "critical-strike-chance" => format!("&6✹ Tỉ Lệ Chí Mạng: &f+{}%", value),
        "critical-strike-power" => format!("&6✹ ST Chí Mạng: &f+{}%", value),
        "skill-damage" => format!("&d✦ ST Kỹ Năng: &f+{}%", value),
        "magic-damage" => format!("&b✦ ST Phép Thuật: &f+{}%", value),
        "armor" => format!("&9🛡 Giáp: &f+{}", value),
        "armor-toughness" => format!("&9🛡 Độ Cứng Giáp: &f+{}", value),
        "max-health" => format!("&c❤ Máu Tối Đa: &f+{}", value),
        "defense" => format!("&a🛡 Phòng Thủ: &f+{}", value),
        "movement-speed" => format!("&f» Tốc Độ Chạy: &f+{}", value),
        "max-mana" => format!("&b💧 Mana Tối Đa: &f+{}", value),
        "mana-regeneration" => format!("&b💧 Hồi Mana: &f+{}/s", value),
        "lifesteal" => format!("&4🩸 Hút Máu: &f+{}%", value),
        "cooldown-reduction" => format!("&3⏳ Giảm Hồi Chiêu: &f+{}%", value),
        _ => format!("&7• {}: &f+{}", key.replace('-', " "), value),
    }
}

#[derive(Clone)]
struct StyleState {
    color: String,
    bold: bool,
    italic: bool,
    underlined: bool,
    strikethrough: bool,
    obfuscated: bool,
}

impl Default for StyleState {
    fn default() -> Self {
        Self {
            color: "#AAAAAA".into(),
            bold: false,
            italic: false,
            underlined: false,
            strikethrough: false,
            obfuscated: false,
        }
    }
}

fn gradient_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)<gradient:([^>]+)>(.*?)</gradient>").expect("valid gradient regex")
    })
}

/// Parses a single Minecraft formatted line supporting:
/// - Legacy `&0..&f`, `&l`, `&o`, `&n`, `&m`, `&k`, `&r` (and `§`)
/// - Hex `&#RRGGBB` and `<#RRGGBB>`
/// - MiniMessage `<gradient:#a:#b>...</gradient>`, `<color:#RRGGBB>`, `<bold>`, `<italic>`, `<reset>`
pub fn parse_mc_line(input: &str) -> TooltipLine {
    // Step 1: Expand MiniMessage <gradient:#a:#b>text</gradient> into per-character <#RRGGBB> codes
    let expanded = expand_gradients(input);
    let mut spans: Vec<TooltipSpan> = Vec::new();
    let mut state = StyleState::default();
    let mut buf = String::new();

    let flush = |buf: &mut String, state: &StyleState, spans: &mut Vec<TooltipSpan>| {
        if !buf.is_empty() {
            spans.push(TooltipSpan {
                text: std::mem::take(buf),
                color: state.color.clone(),
                bold: state.bold,
                italic: state.italic,
                underlined: state.underlined,
                strikethrough: state.strikethrough,
                obfuscated: state.obfuscated,
            });
        }
    };

    let chars: Vec<char> = expanded.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        // Legacy & or §
        if (chars[i] == '&' || chars[i] == '§') && i + 1 < chars.len() {
            // Hex &#RRGGBB
            if chars[i + 1] == '#' && i + 7 < chars.len() {
                let hex: String = chars[i + 2..i + 8].iter().collect();
                if hex.chars().all(|c| c.is_ascii_hexdigit()) {
                    flush(&mut buf, &state, &mut spans);
                    state.color = format!("#{}", hex.to_uppercase());
                    i += 8;
                    continue;
                }
            }
            let code = chars[i + 1].to_ascii_lowercase();
            if let Some(hex) = legacy_color_hex(code) {
                flush(&mut buf, &state, &mut spans);
                state.color = hex.into();
                state.bold = false;
                state.italic = false;
                state.underlined = false;
                state.strikethrough = false;
                state.obfuscated = false;
                i += 2;
                continue;
            }
            match code {
                'l' => {
                    flush(&mut buf, &state, &mut spans);
                    state.bold = true;
                    i += 2;
                    continue;
                }
                'o' => {
                    flush(&mut buf, &state, &mut spans);
                    state.italic = true;
                    i += 2;
                    continue;
                }
                'n' => {
                    flush(&mut buf, &state, &mut spans);
                    state.underlined = true;
                    i += 2;
                    continue;
                }
                'm' => {
                    flush(&mut buf, &state, &mut spans);
                    state.strikethrough = true;
                    i += 2;
                    continue;
                }
                'k' => {
                    flush(&mut buf, &state, &mut spans);
                    state.obfuscated = true;
                    i += 2;
                    continue;
                }
                'r' => {
                    flush(&mut buf, &state, &mut spans);
                    state = StyleState::default();
                    i += 2;
                    continue;
                }
                _ => {}
            }
        }

        // MiniMessage tags: <#RRGGBB>, <color:...>, <bold>, </bold>, <italic>, <reset>, etc.
        if chars[i] == '<' {
            if let Some(end_rel) = chars[i + 1..].iter().position(|&c| c == '>') {
                let tag: String = chars[i + 1..i + 1 + end_rel].iter().collect();
                let lower = tag.to_lowercase();
                let mut handled = true;
                if lower.starts_with('#') && lower.len() == 7 && lower[1..].chars().all(|c| c.is_ascii_hexdigit()) {
                    flush(&mut buf, &state, &mut spans);
                    state.color = lower.to_uppercase();
                } else if let Some(val) = lower.strip_prefix("color:") {
                    if let Some(hex) = named_or_hex_color(val) {
                        flush(&mut buf, &state, &mut spans);
                        state.color = hex;
                    } else {
                        handled = false;
                    }
                } else if let Some(hex) = named_or_hex_color(&lower) {
                    flush(&mut buf, &state, &mut spans);
                    state.color = hex;
                } else {
                    match lower.as_str() {
                        "bold" | "b" => {
                            flush(&mut buf, &state, &mut spans);
                            state.bold = true;
                        }
                        "/bold" | "/b" => {
                            flush(&mut buf, &state, &mut spans);
                            state.bold = false;
                        }
                        "italic" | "i" | "em" => {
                            flush(&mut buf, &state, &mut spans);
                            state.italic = true;
                        }
                        "/italic" | "/i" | "/em" => {
                            flush(&mut buf, &state, &mut spans);
                            state.italic = false;
                        }
                        "underlined" | "u" => {
                            flush(&mut buf, &state, &mut spans);
                            state.underlined = true;
                        }
                        "/underlined" | "/u" => {
                            flush(&mut buf, &state, &mut spans);
                            state.underlined = false;
                        }
                        "strikethrough" | "st" => {
                            flush(&mut buf, &state, &mut spans);
                            state.strikethrough = true;
                        }
                        "/strikethrough" | "/st" => {
                            flush(&mut buf, &state, &mut spans);
                            state.strikethrough = false;
                        }
                        "reset" | "/color" => {
                            flush(&mut buf, &state, &mut spans);
                            state = StyleState::default();
                        }
                        _ => handled = false,
                    }
                }
                if handled {
                    i = i + 2 + end_rel;
                    continue;
                }
            }
        }

        buf.push(chars[i]);
        i += 1;
    }

    flush(&mut buf, &state, &mut spans);
    TooltipLine {
        raw: input.to_string(),
        spans,
    }
}

fn expand_gradients(input: &str) -> String {
    gradient_regex()
        .replace_all(input, |caps: &regex::Captures| {
            let colors_raw = caps.get(1).map(|m| m.as_str()).unwrap_or("#FFFFFF:#AAAAAA");
            let inner = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            let stops: Vec<(u8, u8, u8)> = colors_raw
                .split(':')
                .filter_map(|c| named_or_hex_color(&c.to_lowercase()))
                .filter_map(|hex| parse_hex_rgb(&hex))
                .collect();
            if stops.len() < 2 {
                return inner.to_string();
            }

            // Collect visible characters while preserving inline MiniMessage tags (`<bold>`, `</bold>`, ...)
            let chars: Vec<char> = inner.chars().collect();
            let mut tokens: Vec<(bool, String)> = Vec::new();
            let mut idx = 0;
            while idx < chars.len() {
                if chars[idx] == '<' {
                    if let Some(end_rel) = chars[idx + 1..].iter().position(|&c| c == '>') {
                        let tag: String = chars[idx..=idx + 1 + end_rel].iter().collect();
                        tokens.push((false, tag));
                        idx += end_rel + 2;
                        continue;
                    }
                }
                tokens.push((true, chars[idx].to_string()));
                idx += 1;
            }
            let visible_count = tokens.iter().filter(|(vis, _)| *vis).count().max(1);
            let mut out = String::new();
            let mut vis_i = 0usize;
            for (is_vis, tok) in tokens {
                if !is_vis {
                    out.push_str(&tok);
                } else {
                    let t = if visible_count <= 1 {
                        0.0
                    } else {
                        vis_i as f64 / (visible_count - 1) as f64
                    };
                    let (r, g, b) = sample_gradient(&stops, t);
                    out.push_str(&format!("<#{:02X}{:02X}{:02X}>{}", r, g, b, tok));
                    vis_i += 1;
                }
            }
            out
        })
        .to_string()
}

fn sample_gradient(stops: &[(u8, u8, u8)], t: f64) -> (u8, u8, u8) {
    let segs = (stops.len() - 1) as f64;
    let scaled = (t.clamp(0.0, 1.0) * segs).min(segs - 1e-9);
    let idx = scaled.floor() as usize;
    let frac = scaled - idx as f64;
    let (r1, g1, b1) = stops[idx];
    let (r2, g2, b2) = stops[(idx + 1).min(stops.len() - 1)];
    let lerp = |a: u8, b: u8| -> u8 { ((a as f64) + ((b as f64) - (a as f64)) * frac).round() as u8 };
    (lerp(r1, r2), lerp(g1, g2), lerp(b1, b2))
}

fn parse_hex_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let h = hex.strip_prefix('#')?;
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some((r, g, b))
}

fn legacy_color_hex(code: char) -> Option<&'static str> {
    match code {
        '0' => Some("#000000"),
        '1' => Some("#0000AA"),
        '2' => Some("#00AA00"),
        '3' => Some("#00AAAA"),
        '4' => Some("#AA0000"),
        '5' => Some("#AA00AA"),
        '6' => Some("#FFAA00"),
        '7' => Some("#AAAAAA"),
        '8' => Some("#555555"),
        '9' => Some("#5555FF"),
        'a' => Some("#55FF55"),
        'b' => Some("#55FFFF"),
        'c' => Some("#FF5555"),
        'd' => Some("#FF55FF"),
        'e' => Some("#FFFF55"),
        'f' => Some("#FFFFFF"),
        _ => None,
    }
}

fn named_or_hex_color(name: &str) -> Option<String> {
    if name.starts_with('#') && name.len() == 7 && name[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        return Some(name.to_uppercase());
    }
    let hex = match name {
        "black" => "#000000",
        "dark_blue" => "#0000AA",
        "dark_green" => "#00AA00",
        "dark_aqua" => "#00AAAA",
        "dark_red" => "#AA0000",
        "dark_purple" => "#AA00AA",
        "gold" => "#FFAA00",
        "gray" | "grey" => "#AAAAAA",
        "dark_gray" | "dark_grey" => "#555555",
        "blue" => "#5555FF",
        "green" => "#55FF55",
        "aqua" => "#55FFFF",
        "red" => "#FF5555",
        "light_purple" => "#FF55FF",
        "yellow" => "#FFFF55",
        "white" => "#FFFFFF",
        _ => return None,
    };
    Some(hex.into())
}
