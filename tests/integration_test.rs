use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_preseed_file(content: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("sigmaos_preseed_{nanos}.cfg"));
    fs::write(&path, content).expect("write temp preseed");
    path
}

#[test]
fn cli_plan_and_preseed_json_succeed() {
    // Arrange
    let preseed = temp_preseed_file(
        "disk=/dev/nvme0n1\nsize_gib=256\nusername=aaryan\nhostname=sigma-pc\nfirmware=uefi\nencrypt_luks=true\npackages=sigmaos-base,hyprland\n",
    );
    let bin = env!("CARGO_BIN_EXE_SigmaOS-live-installer");

    // Act
    let plan_out = Command::new(bin)
        .args(["plan", "/dev/nvme0n1", "256"])
        .output()
        .expect("run plan");
    let preseed_out = Command::new(bin)
        .args(["preseed", "--json"])
        .arg(&preseed)
        .output()
        .expect("run preseed");
    let _ = fs::remove_file(&preseed);

    // Assert
    assert!(plan_out.status.success());
    assert!(String::from_utf8_lossy(&plan_out.stdout).contains("btrfs"));

    assert!(preseed_out.status.success());
    let stdout = String::from_utf8_lossy(&preseed_out.stdout);
    assert!(stdout.contains("\"firmware\":\"uefi\""));
    assert!(stdout.contains("\"encrypt_luks\":true"));
    assert!(stdout.contains("\"status\":\"done\""));
}

#[test]
fn cli_rejects_too_small_disk_and_invalid_preseed() {
    // Arrange
    let bad_preseed = temp_preseed_file("disk=/etc/shadow\nsize_gib=100\nusername=aaryan\n");
    let bin = env!("CARGO_BIN_EXE_SigmaOS-live-installer");

    // Act
    let small_disk = Command::new(bin)
        .args(["plan", "/dev/sda", "8"])
        .output()
        .expect("run small plan");
    let bad_cfg = Command::new(bin)
        .args(["preseed"])
        .arg(&bad_preseed)
        .output()
        .expect("run bad preseed");
    let _ = fs::remove_file(&bad_preseed);

    // Assert
    assert!(!small_disk.status.success());
    assert!(!bad_cfg.status.success());
}
