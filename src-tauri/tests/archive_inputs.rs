use std::{fs, io::Write, path::Path};
use takeout_fixer_lib::pipeline::{stage1_validator::validate_input, stage2_extractor::extract_archives};
use zip::{write::SimpleFileOptions, CompressionMethod, ZipWriter};

fn fixture(path: &Path, entries: &[(&str, &[u8])]) -> String {
    let mut zip = ZipWriter::new(fs::File::create(path).unwrap());
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (name, data) in entries {
        zip.start_file(*name, options).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn reject_damage_after_twenty_entries() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("late.zip");
    let names: Vec<_> = (0..20).map(|i| format!("{i}.jpg")).collect();
    let mut files: Vec<(&str, &[u8])> = names.iter().map(|s| (s.as_str(), &b"ok"[..])).collect();
    files.push(("last.jpg", b"last-payload"));
    let input = vec![fixture(&path, &files)];
    assert!(!validate_input(&input).unwrap().has_errors);
    let mut bytes = fs::read(&path).unwrap();
    let pos = bytes.windows(12).position(|b| b == b"last-payload").unwrap();
    bytes[pos] ^= 1;
    fs::write(&path, bytes).unwrap();
    assert!(validate_input(&input).unwrap().has_errors);
}

#[test]
fn preserve_distinct_segments_and_same_size_files() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let common = vec![7; 1_048_576];
    let a = fixture(&dir.join("a.zip"), &[("common.jpg", &common), ("x.jpg", b"one")]);
    let b = fixture(&dir.join("b.zip"), &[("common.jpg", &common), ("x.jpg", b"two")]);
    let copy = dir.join("copy.zip");
    fs::copy(&a, &copy).unwrap();
    let result = validate_input(&[a.clone(), b.clone(), copy.to_str().unwrap().into()]).unwrap();
    assert_eq!(result.archives.len(), 2);
    let out = tempfile::tempdir().unwrap();
    extract_archives(&[a,b], out.path(), |_,_| {}).unwrap();
    assert_eq!(fs::read(out.path().join("x.jpg")).unwrap(), b"one");
    assert_eq!(fs::read(out.path().join("x_seg2_1.jpg")).unwrap(), b"two");
}

#[test]
fn folder_import_uses_an_independent_copy() {
    let src = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    fs::create_dir(src.path().join("album")).unwrap();
    fs::write(src.path().join("album/test.jpg"), b"original").unwrap();
    extract_archives(&[src.path().to_str().unwrap().into()], out.path(), |_,_| {}).unwrap();
    assert_eq!(fs::read(out.path().join("album/test.jpg")).unwrap(), b"original");
    drop(out);
    assert_eq!(fs::read(src.path().join("album/test.jpg")).unwrap(), b"original");
}

#[test]
fn unicode_and_explicit_siblings_do_not_interrupt_discovery() {
    let tmp = tempfile::tempdir().unwrap();
    let paths: Vec<_> = (1..=3).map(|i| fixture(&tmp.path().join(format!("写真-{i:03}.zip")), &[("img.jpg", &[i as u8])])).collect();
    let result = validate_input(&paths[..2]).unwrap();
    assert_eq!(result.archives.len(), 3);
    assert!(validate_input(&[]).is_err());
}

#[test]
fn preview_leaves_the_source_and_report_untouched() {
    use std::sync::{Arc, atomic::AtomicBool};
    use takeout_fixer_lib::types::{JobConfig, DuplicateAction, OutputMode};
    use takeout_fixer_lib::pipeline::run_pipeline;
    let source = tempfile::tempdir().unwrap();
    let photo = source.path().join("IMG_20230514_154509.jpg");
    fs::write(&photo, b"example").unwrap();
    let mut config = JobConfig {
        input_paths: vec![source.path().to_str().unwrap().into()],
        output_path: source.path().to_str().unwrap().into(),
        dry_run: true, output_mode: OutputMode::Flat,
        duplicate_action: DuplicateAction::MoveToFolder, hw_acceleration: false,
    };
    let (tx, _rx) = tokio::sync::mpsc::channel(64);
    let summary = run_pipeline(config.clone(), tx.clone(), Arc::new(AtomicBool::new(false))).unwrap();
    assert_eq!(summary.processed_ok, 1);
    assert!(summary.log_path.is_empty());
    config.dry_run = false;
    let error = run_pipeline(config, tx, Arc::new(AtomicBool::new(false))).unwrap_err();
    assert!(error.to_string().contains("separate output folder"));
    assert_eq!(fs::read(photo).unwrap(), b"example");
    assert!(!source.path().join("processing-report.log").exists());
}
