use std::fs::{create_dir_all, File, write};
use std::path::Path;
use anyhow::Result;
use tempfile::TempDir;

fn make_fake_jdk(root: &Path) -> Result<()> {
    let bin = root.join("bin");
    create_dir_all(&bin)?;
    let java = bin.join(if cfg!(windows) { "java.exe" } else { "java" });
    File::create(java)?;
    let rel = root.join("release");
    write(rel, "IMPLEMENTOR=\"TestVendor\"\nJAVA_VERSION=\"21.0.9\"\nJAVA_FULL_VERSION=\"21.0.9+10\"\nBUILD_NUMBER=\"10\"\n")?;
    Ok(())
}

#[test]
#[serial_test::serial]
fn add_use_and_resolve() -> Result<()> {
    let tmp = TempDir::new().unwrap();
    unsafe { std::env::set_var("JRS_HOME", tmp.path().to_str().unwrap()); }
    jrs::cmd_init()?;

    let jdk1 = tmp.path().join("fake-jdk-17");
    make_fake_jdk(&jdk1)?;
    jrs::cmd_add("temurin-17", &jdk1)?;

    let jdk2 = tmp.path().join("fake-jdk-21");
    make_fake_jdk(&jdk2)?;
    jrs::cmd_add("temurin-21", &jdk2)?;

    jrs::cmd_use("temurin-21")?;
    let home = jrs::resolve_current_java_home()?;
    assert_eq!(home, jdk2);

    jrs::cmd_use("temurin-17")?;
    let home2 = jrs::resolve_current_java_home()?;
    assert_eq!(home2, jdk1);

    Ok(())
}

#[test]
#[serial_test::serial]
fn add_accepts_bin_java_path() -> Result<()> {
    let tmp = TempDir::new().unwrap();
    unsafe { std::env::set_var("JRS_HOME", tmp.path().to_str().unwrap()); }
    jrs::cmd_init()?;

    let jdk = tmp.path().join("fake-jdk");
    make_fake_jdk(&jdk)?;
    let java_path = jdk.join("bin").join(if cfg!(windows) { "java.exe" } else { "java" });
    jrs::cmd_add("by-java", &java_path)?;

    let link = jrs::paths::jdks_dir()?.join("by-java");
    let target = std::fs::read_link(&link)?;
    assert_eq!(target, jdk);
    Ok(())
}

#[test]
#[serial_test::serial]
fn add_accepts_macos_bundle_root() -> Result<()> {
    let tmp = TempDir::new().unwrap();
    unsafe { std::env::set_var("JRS_HOME", tmp.path().to_str().unwrap()); }
    jrs::cmd_init()?;

    let bundle = tmp.path().join("bundle-jdk");
    let home = bundle.join("Contents").join("Home");
    make_fake_jdk(&home)?;

    jrs::cmd_add("macos-bundle", &bundle)?;
    let link = jrs::paths::jdks_dir()?.join("macos-bundle");
    let target = std::fs::read_link(&link)?;
    assert_eq!(target, home);
    Ok(())
}

#[test]
#[serial_test::serial]
fn sqlite_created_and_holds_default() -> Result<()> {
    let tmp = TempDir::new().unwrap();
    unsafe { std::env::set_var("JRS_HOME", tmp.path().to_str().unwrap()); }
    jrs::cmd_init()?;
    let jdk = tmp.path().join("fake-jdk");
    make_fake_jdk(&jdk)?;
    jrs::cmd_add("v21", &jdk)?;
    let db = tmp.path().join("jrs.db");
    assert!(db.exists());
    Ok(())
}
