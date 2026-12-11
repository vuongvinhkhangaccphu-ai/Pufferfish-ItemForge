use clap::{Parser, Subcommand};
use itemforge_core::*;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "itemforge",
    version,
    about = "PufferFish ItemForge CLI - Offline validator & balance analyzer for MMOItems/MythicLib/MythicMobs"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate all MMOItems, MythicLib, and MythicMobs configs in a plugins/ directory
    Validate {
        plugins_dir: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Analyze DPS, Effective HP, and power curve outliers for an item type
    Balance {
        plugins_dir: PathBuf,
        #[arg(long = "type", default_value = "SWORD")]
        item_type: String,
        #[arg(long)]
        json: bool,
    },
    /// Statically extract stats/skills/mechanics from a local plugin .jar without running Java
    ExtractJar {
        jar_path: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("[core] Error: {}", e);
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> anyhow::Result<ExitCode> {
    match cli.command {
        Commands::Validate { plugins_dir, json } => {
            let ws = load_workspace(&plugins_dir, None)?;
            let mut schema = SchemaRegistry::embedded();
            schema.merge_workspace(&ws);
            let issues = validate_workspace(&ws, &schema);
            let errors = issues.iter().filter(|i| i.severity == IssueSeverity::Error).count();
            let warnings = issues.iter().filter(|i| i.severity == IssueSeverity::Warning).count();

            if json {
                println!("{}", serde_json::to_string_pretty(&issues)?);
            } else {
                println!(
                    "[core] Validated {} items, {} MythicLib skills, {} MythicMobs skills -> {} errors, {} warnings",
                    ws.items.len(),
                    ws.mythiclib_skills.len(),
                    ws.mythicmobs_skills.len(),
                    errors,
                    warnings
                );
                for issue in &issues {
                    let sev = match issue.severity {
                        IssueSeverity::Error => "ERROR",
                        IssueSeverity::Warning => "WARN ",
                        IssueSeverity::Info => "INFO ",
                    };
                    println!("  [{}] [{}] {} ({})", sev, issue.code, issue.message, issue.file);
                }
            }
            if errors > 0 {
                Ok(ExitCode::from(1))
            } else {
                Ok(ExitCode::SUCCESS)
            }
        }
        Commands::Balance {
            plugins_dir,
            item_type,
            json,
        } => {
            let ws = load_workspace(&plugins_dir, None)?;
            let report = analyze_balance(&ws, &item_type);
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
            } else {
                println!(
                    "[core] Balance Report for {} ({} items, {} outliers)",
                    report.item_type,
                    report.total_items,
                    report.outliers.len()
                );
                println!(
                    "{:<26} {:<11} {:>4} {:>7} {:>9} {:>8} {:>9} {:<12}",
                    "ITEM ID", "TIER", "LVL", "DPS", "CRIT DPS", "EHP", "DEV%", "STATUS"
                );
                for it in &report.items {
                    println!(
                        "{:<26} {:<11} {:>4} {:>7.1} {:>9.1} {:>8.1} {:>+8.1}% {:<12}",
                        it.item_id,
                        it.tier,
                        it.required_level,
                        it.dps,
                        it.crit_dps,
                        it.effective_hp,
                        it.deviation_pct,
                        it.status
                    );
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Commands::ExtractJar { jar_path } => {
            let report = extract_schema_from_jar(&jar_path)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
            Ok(ExitCode::SUCCESS)
        }
    }
}
