fn main() {
    println!("cargo:rerun-if-env-changed=ALLOY_VERSION");
    for git_path in [".git/HEAD", ".git/refs/tags", ".git/packed-refs"] {
        if std::path::Path::new(git_path).exists() {
            println!("cargo:rerun-if-changed={git_path}");
        }
    }
    if let Some(version) = build_version() {
        println!("cargo:rustc-env=ALLOY_VERSION={version}");
    }
    println!("cargo:rerun-if-changed=src/updater.m");
    println!("cargo:rerun-if-changed=src/audio_player.m");
    println!("cargo:rerun-if-changed=src/menu_preview.m");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos")
        && std::env::var_os("CARGO_FEATURE_GUI").is_some()
    {
        cc::Build::new()
            .file("src/updater.m")
            .file("src/audio_player.m")
            .file("src/menu_preview.m")
            .flag("-fobjc-arc")
            .flag("-fblocks")
            .compile("alloy_updater");
        println!("cargo:rustc-link-lib=framework=Foundation");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=AVFoundation");
    }
}

fn build_version() -> Option<String> {
    if let Ok(version) = std::env::var("ALLOY_VERSION") {
        let version = version.trim().trim_start_matches(['v', 'V']);
        if !version.is_empty() {
            return Some(version.to_string());
        }
    }
    let output = std::process::Command::new("git")
        .args(["tag", "--sort=-creatordate"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8(output.stdout).ok()?;
    let tag = stdout
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())?;
    let version = tag.trim_start_matches(['v', 'V']);
    (!version.is_empty()).then(|| version.to_string())
}
