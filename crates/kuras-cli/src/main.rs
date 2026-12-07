use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use kuras_cleaner::{CleanMode, CleanRequest, execute_clean};
use kuras_core::format::{format_bytes, format_bytes_binary};
use kuras_core::os::current_provider;
use kuras_core::{CategoryId, Safety};
use kuras_scanner::{ScanOptions, scan_system};

#[derive(Parser)]
#[command(name = "kuras", about = "Kuras — Safe cross-platform disk analyzer & cleaner")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Scan disk, caches, downloads, dev artifacts, apps, and Docker.
    Scan {
        #[arg(long)]
        json: bool,
    },
    /// Explain OS storage breakdown (APFS volumes, swap, System Data).
    Explain,
    /// Clean selected safe items (use --dry-run to preview).
    Clean {
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        category: Option<String>,
        #[arg(long)]
        permanent: bool,
        #[arg(long)]
        yes: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Scan { json } => {
            let report = scan_system(ScanOptions::default());
            if json {
                println!("{}", serde_json::to_string_pretty(&report)?);
                return Ok(());
            }
            let d = &report.storage.disk;
            println!(
                "Disk ({}) — Total: {} ({}) | Used: {} | Free: {}",
                report.storage.os_version,
                format_bytes(d.total_bytes),
                format_bytes_binary(d.total_bytes),
                format_bytes(d.used_bytes),
                format_bytes(d.available_bytes),
            );
            println!("Scan selesai dalam {} ms\n", report.duration_ms);

            println!("Kategori:");
            for c in &report.categories {
                println!(
                    "  {:<28} {:>9}  (Safe: {:>9}, {} item)",
                    c.title,
                    format_bytes(c.total_bytes),
                    format_bytes(c.safe_bytes),
                    c.items.len()
                );
            }

            if !report.recommendations.is_empty() {
                println!("\nSaran Cerdas:");
                for r in &report.recommendations {
                    println!("  - {}: {}", r.title, r.body);
                }
            }
        }
        Cmd::Explain => {
            let provider = current_provider();
            let s = provider.storage_overview();
            println!(
                "{} — {} total, {} tersedia",
                s.os_version,
                format_bytes(s.disk.total_bytes),
                format_bytes(s.disk.available_bytes)
            );
            if !s.volumes.is_empty() {
                println!("\nVolume APFS:");
                for v in &s.volumes {
                    println!("  {:<18} [{:<8}] {:>9} — {}", v.name, v.role, format_bytes(v.used_bytes), v.explanation);
                }
            }
            println!("\nPenjelasan:");
            for e in &s.explainers {
                println!("  * {}\n    {}", e.title, e.body);
            }
        }
        Cmd::Clean { dry_run, category, permanent, yes } => {
            if !dry_run && !yes {
                bail!("Gunakan --dry-run untuk simulasi atau tambahkan --yes untuk eksekusi nyata.");
            }
            let cat_filter = match category {
                Some(ref s) => Some(CategoryId::parse(s).ok_or_else(|| anyhow::anyhow!("Kategori tidak dikenal: {s}"))?),
                None => None,
            };
            let report = scan_system(ScanOptions::default());
            let ids: Vec<String> = report
                .categories
                .iter()
                .filter(|c| cat_filter.is_none_or(|f| f == c.id))
                .flat_map(|c| c.items.iter())
                .filter(|i| i.safety == Safety::Safe)
                .map(|i| i.id.clone())
                .collect();

            let provider = current_provider();
            let res = execute_clean(
                &report,
                &CleanRequest {
                    item_ids: ids,
                    mode: if permanent { CleanMode::Permanent } else { CleanMode::Trash },
                    dry_run,
                    allow_permanent: permanent && yes,
                },
                provider.as_ref(),
            );
            println!(
                "{}: {} item dibersihkan, {} gagal, estimasi ruang bebas {}",
                if res.dry_run { "DRY RUN" } else { "CLEAN" },
                res.items_cleaned,
                res.items_failed,
                format_bytes(res.bytes_freed)
            );
        }
    }
    Ok(())
}
