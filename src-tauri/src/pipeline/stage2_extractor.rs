use std::path::{Path, PathBuf};
use anyhow::{Context, Result};
use std::io::{Read, Write};
use tracing::info;

/// Extract all archives into a unified temporary workspace.
pub fn extract_archives(
    archive_paths: &[String],
    workspace_dir: &Path,
    progress_cb: impl Fn(u64, u64) + Send + Sync,
) -> Result<()> {
    let mut total_entries: u64 = 0;
    let mut processed: u64 = 0;

    // First pass: count total entries
    for archive_path in archive_paths {
        let path = PathBuf::from(archive_path);
        if path.is_dir() {
            anyhow::ensure!(archive_paths.len() == 1, "Choose one folder or ZIP files");
            // Snapshot the source so later stages only handle private working copies.
            let source = path.canonicalize()?;
            let workspace = workspace_dir.canonicalize()?;
            anyhow::ensure!(!workspace.starts_with(&source), "Choose a folder outside the temporary workspace");
            for item in walkdir::WalkDir::new(&source).follow_links(false) {
                let item = item?;
                if !item.file_type().is_file() { continue; }
                let dest = workspace.join(item.path().strip_prefix(&source)?);
                if let Some(parent) = dest.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let mut input = std::fs::File::open(item.path())?;
                let mut out = std::fs::File::create_new(dest)?;
                std::io::copy(&mut input, &mut out)?;
            }
            return Ok(());
        }
        if let Ok(f) = std::fs::File::open(&path) {
            if let Ok(zip) = zip::ZipArchive::new(f) {
                total_entries += zip.len() as u64;
            }
        }
    }

    for (seg_idx, archive_path) in archive_paths.iter().enumerate() {
        let path = PathBuf::from(archive_path);
        if path.is_dir() {
            continue;
        }

        let file = std::fs::File::open(&path)
            .with_context(|| format!("Cannot open archive: {}", path.display()))?;
        let mut zip = zip::ZipArchive::new(file)
            .with_context(|| format!("Invalid ZIP: {}", path.display()))?;

        for i in 0..zip.len() {
            let mut entry = zip.by_index(i)?;
            let relative = entry.enclosed_name().context("Invalid ZIP path")?;
            if entry.is_dir() { continue; }
            let original = workspace_dir.join(relative);
            let mut dest_path = original.clone();
            // Matching names and sizes do not prove identity. Let the content
            // deduplication stage decide which media are really duplicates.
            let mut collision = 0;
            while dest_path.exists() {
                collision += 1;
                let stem = original.file_stem().context("Missing filename")?.to_string_lossy();
                let ext = original.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
                dest_path = original.with_file_name(format!("{stem}_seg{}_{collision}{ext}", seg_idx + 1));
            }

            // Create parent directories
            if let Some(parent) = dest_path.parent() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("Cannot create dir: {}", parent.display()))?;
            }

            // Stream-copy entry to destination
            let mut out_file = std::fs::File::create_new(&dest_path)
                .with_context(|| format!("Cannot create: {}", dest_path.display()))?;

            let mut buf = vec![0u8; 65_536];
            loop {
                let n = entry.read(&mut buf)?;
                if n == 0 { break; }
                out_file.write_all(&buf[..n])?;
            }

            processed += 1;
            progress_cb(processed, total_entries);
        }

        info!("Extracted segment {}: {}", seg_idx + 1, path.display());
    }

    Ok(())
}
