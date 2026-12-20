use std::path::{Path, PathBuf};
use anyhow::{Context, Result};
use std::io::Read;
use crate::types::{ArchiveInfo, ValidationResult, ValidationWarning, WarningKind};

/// Validate input paths: detect segments, CRC-check archives, estimate disk usage.
pub fn validate_input(input_paths: &[String]) -> Result<ValidationResult> {
    let mut paths: Vec<PathBuf> = input_paths
        .iter()
        .map(|p| PathBuf::from(p))
        .collect();

    // If a single directory is given, return it for direct scanning (no ZIP extraction needed)
    if paths.len() == 1 && paths[0].is_dir() {
        return Ok(ValidationResult {
            archives: vec![ArchiveInfo {
                path: paths[0].to_string_lossy().to_string(),
                size_bytes: dir_size(&paths[0]),
                segment_index: None,
                is_valid: true,
                error: None,
            }],
            warnings: vec![],
            estimated_extracted_gb: 0.0,
            has_errors: false,
        });
    }

    // Auto-detect sibling segments if user provides Takeout-001.zip
    paths = expand_segments(paths)?;

    anyhow::ensure!(!paths.is_empty(), "Select at least one archive or folder.");
    paths = deduplicate_archives(paths);

    let mut archives: Vec<ArchiveInfo> = Vec::new();
    let mut warnings: Vec<ValidationWarning> = Vec::new();
    let mut total_compressed: u64 = 0;
    let mut has_errors = false;

    for (idx, path) in paths.iter().enumerate() {

        if !path.exists() {
            archives.push(ArchiveInfo {
                path: path.to_string_lossy().to_string(),
                size_bytes: 0,
                segment_index: Some(idx as u32 + 1),
                is_valid: false,
                error: Some("File not found".to_string()),
            });
            has_errors = true;
            continue;
        }

        let size = path.metadata().map(|m| m.len()).unwrap_or(0);
        total_compressed += size;

        match verify_zip_crc(&path) {
            Ok(()) => {
                archives.push(ArchiveInfo {
                    path: path.to_string_lossy().to_string(),
                    size_bytes: size,
                    segment_index: Some(idx as u32 + 1),
                    is_valid: true,
                    error: None,
                });
            }
            Err(e) => {
                has_errors = true;
                archives.push(ArchiveInfo {
                    path: path.to_string_lossy().to_string(),
                    size_bytes: size,
                    segment_index: Some(idx as u32 + 1),
                    is_valid: false,
                    error: Some(format!("CRC check failed: {}", e)),
                });
                warnings.push(ValidationWarning {
                    kind: WarningKind::CorruptArchive,
                    message: format!(
                        "Archive {} failed CRC check and may be corrupted",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ),
                });
            }
        }
    }

    // Estimated extracted size: compressed × 1.5
    let estimated_bytes = (total_compressed as f64) * 1.5;
    let estimated_gb = estimated_bytes / 1_073_741_824.0;

    // Disk space check
    if let Some(first_path) = paths.first() {
        if let Some(parent) = first_path.parent() {
            if let Ok(free) = free_space(parent) {
                let headroom = free as f64 - estimated_bytes;
                let headroom_pct = headroom / (free as f64 + 1.0);
                if headroom_pct < 0.10 {
                    warnings.push(ValidationWarning {
                        kind: WarningKind::LowDiskSpace,
                        message: format!(
                            "Low disk space: estimated {:.1} GB needed, {:.1} GB free",
                            estimated_gb,
                            free as f64 / 1_073_741_824.0
                        ),
                    });
                }
            }
        }
    }

    Ok(ValidationResult {
        archives,
        warnings,
        estimated_extracted_gb: estimated_gb,
        has_errors,
    })
}

/// Expand Takeout-001.zip → find all Takeout-002.zip, 003, etc. in same directory.
fn expand_segments(mut paths: Vec<PathBuf>) -> Result<Vec<PathBuf>> {
    let mut extra: Vec<PathBuf> = Vec::new();

    for path in &paths {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        // Match pattern like "takeout-20240101T000000Z-001.zip" or "takeout-001.zip"
        if let Some(parent) = path.parent() {
            if let Some((prefix, suffix)) = find_segment_pattern(&name) {
                let mut n = 1u32;
                loop {
                    n += 1;
                    let candidate_name = format!("{}{:03}{}", prefix, n, suffix);
                    let candidate = parent.join(&candidate_name);
                    if !candidate.is_file() { break; }
                    if !paths.contains(&candidate) && !extra.contains(&candidate) {
                        extra.push(candidate);
                    }
                }
            }
        }
    }

    paths.extend(extra);
    paths.sort();
    Ok(paths)
}

/// Try to find a segment pattern like `prefix-NNN.zip` → returns (prefix, suffix)
fn find_segment_pattern(name: &str) -> Option<(String, String)> {
    let (stem, extension) = name.rsplit_once('.')?;
    if !extension.eq_ignore_ascii_case("zip") {
        return None;
    }
    let end = stem.rfind(['-', '_'])? + 1;
    let digits = &stem[end..];
    if digits != "001" {
        return None;
    }
    Some((stem[..end].to_owned(), format!(".{extension}")))
}

// A shared prefix is common when two exports start with the same album.
// Only skip an input when all bytes match. I/O failures go to validation.
fn deduplicate_archives(paths: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut by_size = std::collections::HashMap::<u64, Vec<usize>>::new();
    let mut result: Vec<PathBuf> = Vec::new();
    for path in paths {
        if let Ok(meta) = path.metadata() {
            let candidates = by_size.entry(meta.len()).or_default();
            if candidates.iter().any(|&i| {
                result[i] == path || same_content(&result[i], &path, meta.len()).unwrap_or(false)
            }) {
                continue;
            }
            candidates.push(result.len());
        }
        result.push(path);
    }
    result
}

fn same_content(a: &Path, b: &Path, mut remaining: u64) -> std::io::Result<bool> {
    let mut first = std::fs::File::open(a)?;
    let mut second = std::fs::File::open(b)?;
    let mut left = vec![0; 65536];
    let mut right = vec![0; 65536];
    while remaining > 0 {
        let count = remaining.min(left.len() as u64) as usize;
        first.read_exact(&mut left[..count])?;
        second.read_exact(&mut right[..count])?;
        if left[..count] != right[..count] {
            return Ok(false);
        }
        remaining -= count as u64;
    }
    Ok(first.read(&mut left)? == 0 && second.read(&mut right)? == 0)
}

/// Verify a ZIP file's CRC integrity without fully extracting it.
fn verify_zip_crc(path: &Path) -> Result<()> {
    let file = std::fs::File::open(path)
        .with_context(|| format!("Cannot open {}", path.display()))?;
    let mut zip = zip::ZipArchive::new(file)
        .with_context(|| format!("Not a valid ZIP: {}", path.display()))?;

    anyhow::ensure!(!zip.is_empty(), "Empty ZIP archive");
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)
            .with_context(|| format!("Cannot read entry {} in {}", i, path.display()))?;
        // The ZIP reader checks the checksum only when the stream reaches EOF.
        let read = std::io::copy(&mut entry, &mut std::io::sink())
            .with_context(|| format!("Failed to read entry {i}"))?;
        anyhow::ensure!(read == entry.size(), "Incomplete entry {i}");
    }
    Ok(())
}

fn dir_size(path: &Path) -> u64 {
    walkdir::WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum()
}

#[allow(unused_variables)]
fn free_space(path: &Path) -> Result<u64> {
    // Use statvfs on Unix, GetDiskFreeSpaceEx on Windows — simplified cross-platform
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
        let mut free_bytes_caller: u64 = 0;
        let mut total_bytes: u64 = 0;
        let mut free_bytes_total: u64 = 0;
        unsafe {
            windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut free_bytes_caller,
                &mut total_bytes,
                &mut free_bytes_total,
            );
        }
        Ok(free_bytes_caller)
    }
    #[cfg(not(target_os = "windows"))]
    {
        // Fallback: assume plenty of space
        Ok(u64::MAX)
    }
}
