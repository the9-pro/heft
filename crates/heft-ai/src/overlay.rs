//! Engine overlay (ustar tar.gz): the "heft" preset and the disk-analyst
//! skill, built in memory from files embedded at compile time.

const FILES: [(&str, &str); 4] = [
    ("home/.agent-presets/heft/preset.yml", include_str!("../agent/preset.yml")),
    ("home/.agent-presets/heft/agent.cordis.yml", include_str!("../agent/agent.cordis.yml")),
    ("workspace/.agents/skills/disk-analyst/SKILL.md", include_str!("../agent/SKILL.md")),
    ("workspace/AGENTS.md", include_str!("../agent/AGENTS.md")),
];

/// compaction-basic's `thresholdRatio` in the preset: the share of the model's window at which the engine
/// compacts by itself. The preset keeps the ratio the binding limit (see agent.cordis.yml).
pub fn compact_ratio() -> f64 {
    FILES[1].1.lines().find_map(|l| l.trim().strip_prefix("thresholdRatio:")?.trim().parse().ok()).unwrap_or(0.8)
}

pub fn build() -> Vec<u8> {
    // The preset names the interface language at boot; each message's note (`lang`) keeps it current.
    let bodies: Vec<String> = FILES.iter().map(|(_, body)| body.replace("{{heft_language}}", heft_i18n::lang().english)).collect();
    dsh_qjs::overlay(FILES.iter().zip(&bodies).map(|((name, _), body)| (*name, body.as_str())))
}
