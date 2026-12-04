use std::fs;

use super::{Disk, RealDisk};

fn temp() -> tempfile::TempDir {
    tempfile::tempdir().expect("temp dir")
}

#[test]
fn removes_a_file_and_a_folder_with_its_contents() {
    let dir = temp();
    let file = dir.path().join("file");
    fs::write(&file, b"x").expect("write");
    let folder = dir.path().join("folder");
    fs::create_dir_all(folder.join("deep")).expect("mkdir");
    fs::write(folder.join("deep/inner"), b"x").expect("write");

    RealDisk.remove(&file).expect("remove file");
    RealDisk.remove(&folder).expect("remove folder");
    assert!(!file.exists() && !folder.exists());
}

#[cfg(unix)]
#[test]
fn removes_a_link_not_its_target_even_a_dangling_one() {
    let dir = temp();
    let target = dir.path().join("target");
    fs::create_dir(&target).expect("mkdir");
    fs::write(target.join("kept"), b"x").expect("write");
    let link = dir.path().join("link");
    std::os::unix::fs::symlink(&target, &link).expect("symlink");
    RealDisk.remove(&link).expect("remove link");
    assert!(target.join("kept").exists());

    let dangling = dir.path().join("dangling");
    std::os::unix::fs::symlink(dir.path().join("gone"), &dangling).expect("symlink");
    RealDisk.remove(&dangling).expect("remove dangling link");
    assert!(fs::symlink_metadata(&dangling).is_err());
}

#[test]
fn a_missing_entry_is_an_error() {
    let dir = temp();
    let error = RealDisk
        .remove(&dir.path().join("missing"))
        .expect_err("missing");
    assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
}
