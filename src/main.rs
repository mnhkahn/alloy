mod app_icon;
mod audio_player;
mod shortcuts;
mod ui;
mod updater;

/// How the process was asked to start: a window, a headless UI check, or a maintenance probe.
pub struct Launch {
    pub check: bool,
    pub initial: String,
    pub fixture: Option<serde_json::Value>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args
        .first()
        .is_some_and(|arg| arg == "--install-agent-integrations")
    {
        if let Err(error) = alloy::awake::install_integrations() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }

    if args.first().is_some_and(|v| v == "--updater-probe") {
        #[cfg(target_os = "macos")]
        #[allow(deprecated)]
        unsafe {
            use cocoa::{appkit::NSApplication, base::nil};
            NSApplication::sharedApplication(nil);
        }
        updater::start();
        if updater::available() {
            println!("Sparkle updater initialized successfully");
        } else {
            eprintln!("Updater is unavailable in this bundle");
            std::process::exit(1);
        }
        return;
    }
    let check = args.first().is_some_and(|v| v == "--check");
    let initial = args
        .iter()
        .find(|v| !v.starts_with('-'))
        .cloned()
        .unwrap_or_default();
    let fixture = if check && !initial.is_empty() {
        match alloy::git::Repository::open(&initial).and_then(|repo| {
            let snapshot = repo.snapshot()?;
            let document = snapshot.files.first().map(|file| repo.document(&file.path, false)).transpose()?;
            Ok(serde_json::json!({"ok":true,"message":"UI check","snapshot":snapshot,"overview":alloy::projects::Overview::from_snapshot(&snapshot),"document":document}))
        }) {
            Ok(value) => Some(value),
            Err(error) => {
                eprintln!("Alloy: {error}");
                std::process::exit(1);
            }
        }
    } else {
        None
    };
    if let Err(error) = ui::launch(Launch {
        check,
        initial,
        fixture,
    }) {
        eprintln!("Alloy: {error}");
        std::process::exit(1);
    }
}
