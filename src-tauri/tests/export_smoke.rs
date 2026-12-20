use std::{fs,io::Write,sync::{Arc,atomic::AtomicBool}};
use takeout_fixer_lib::{pipeline::run_pipeline, types::{JobConfig, DuplicateAction, OutputMode}};
#[test]
fn synthetic_export_end_to_end() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("example.zip");
    let output = dir.path().join("result");
    let mut z = zip::ZipWriter::new(fs::File::create(&source).unwrap());
    let opts = zip::write::SimpleFileOptions::default();
    z.start_file("album/photo.bmp",opts).unwrap();
    z.write_all(b"test-only-media").unwrap();
    z.start_file("album/photo.bmp.json",opts).unwrap();
    z.write_all(br#"{"photoTakenTime":{"timestamp":"1700000000"}}"#).unwrap();
    z.finish().unwrap();
    let before = fs::read(&source).unwrap();
    let cfg = JobConfig {
        input_paths: vec![source.to_str().unwrap().into()],
        output_path: output.to_str().unwrap().into(),
        dry_run:false, output_mode:OutputMode::ByYearMonth,
        duplicate_action:DuplicateAction::MoveToFolder,hw_acceleration:false,
    };
    let (tx,_rx) = tokio::sync::mpsc::channel(100);
    let results=run_pipeline(cfg,tx,Arc::new(AtomicBool::new(false))).unwrap();
    assert_eq!(results.processed_ok,1);
    assert_eq!(results.errors,0);
    assert_eq!(results.unmatched_sidecars,0);
    let path=output.join("2023/11 - November/photo.bmp");
    assert_eq!(fs::read(&path).unwrap(),b"test-only-media");
    assert_eq!(fs::metadata(path).unwrap().modified().unwrap().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs(),1700000000);
    assert!(output.join("processing-report.log").exists());
    assert_eq!(fs::read(source).unwrap(),before);
}
