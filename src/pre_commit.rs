//! Pre-commit format/lint checks for Rust, Go, and JS/TS repositories.
use crate::git::Repository;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::OsString,
    io::{ErrorKind, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

const TIMEOUT_SECS: u64 = 120;
const MAX_OUTPUT_CHARS: usize = 2000;
pub const CANCELLED_MESSAGE: &str = "已取消提交";

fn is_cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|flag| flag.load(Ordering::SeqCst))
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreCommitSettings {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub rust: bool,
    #[serde(default = "default_true")]
    pub go: bool,
    #[serde(default = "default_true")]
    pub js: bool,
    /// Per-repository custom pre-commit command (repo root -> shell command).
    /// When set and non-empty for a repo, runs instead of auto-detected checks.
    #[serde(default)]
    pub repo_commands: BTreeMap<String, String>,
}

impl Default for PreCommitSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            rust: true,
            go: true,
            js: true,
            repo_commands: BTreeMap::new(),
        }
    }
}

impl PreCommitSettings {
    pub fn custom_command_for(&self, repo_root: &Path) -> Option<&str> {
        let exact = repo_root.to_string_lossy();
        if let Some(cmd) = self
            .repo_commands
            .get(exact.as_ref())
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
        {
            return Some(cmd);
        }
        if let Ok(canonical) = std::fs::canonicalize(repo_root) {
            let key = canonical.to_string_lossy();
            if let Some(cmd) = self
                .repo_commands
                .get(key.as_ref())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
            {
                return Some(cmd);
            }
        }
        None
    }

    pub fn set_repo_command(&mut self, root: &str, command: &str) {
        let root = root.trim();
        if root.is_empty() {
            return;
        }
        let command = command.trim();
        if command.is_empty() {
            self.repo_commands.remove(root);
        } else {
            self.repo_commands
                .insert(root.to_owned(), command.to_owned());
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JsTool {
    Biome,
    Prettier,
    Eslint,
}

impl JsTool {
    pub fn binary_name(&self) -> &'static str {
        match self {
            Self::Biome => "biome",
            Self::Prettier => "prettier",
            Self::Eslint => "eslint",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Biome => "Biome",
            Self::Prettier => "Prettier",
            Self::Eslint => "ESLint",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandOutput {
    success: bool,
    stdout: String,
    stderr: String,
}

pub fn run_for_repo(repo: &Repository, settings: &PreCommitSettings) -> Result<(), String> {
    run_for_repo_with_cancel(repo, settings, None)
}

pub fn run_for_repo_cancellable(
    repo: &Repository,
    settings: &PreCommitSettings,
    cancel: &AtomicBool,
) -> Result<(), String> {
    run_for_repo_with_cancel(repo, settings, Some(cancel))
}

fn run_for_repo_with_cancel(
    repo: &Repository,
    settings: &PreCommitSettings,
    cancel: Option<&AtomicBool>,
) -> Result<(), String> {
    if is_cancelled(cancel) {
        return Err(CANCELLED_MESSAGE.into());
    }
    if !settings.enabled {
        return Ok(());
    }
    if let Some(command) = settings.custom_command_for(&repo.root) {
        return run_custom_command(&repo.root, command, cancel);
    }
    let staged = repo.staged_names()?;
    run_for_paths_with_cancel(&repo.root, &staged, settings, cancel)
}

pub fn run_for_paths(
    repo_root: &Path,
    paths: &[String],
    settings: &PreCommitSettings,
) -> Result<(), String> {
    run_for_paths_with_cancel(repo_root, paths, settings, None)
}

fn run_for_paths_with_cancel(
    repo_root: &Path,
    paths: &[String],
    settings: &PreCommitSettings,
    cancel: Option<&AtomicBool>,
) -> Result<(), String> {
    if is_cancelled(cancel) {
        return Err(CANCELLED_MESSAGE.into());
    }
    if !settings.enabled {
        return Ok(());
    }
    if let Some(command) = settings.custom_command_for(repo_root) {
        return run_custom_command(repo_root, command, cancel);
    }

    let existing: Vec<&str> = paths
        .iter()
        .map(String::as_str)
        .filter(|rel| repo_root.join(rel).is_file())
        .collect();
    if existing.is_empty() {
        return Ok(());
    }

    if settings.rust {
        run_rust_checks(repo_root, &existing, cancel)?;
    }
    if settings.go {
        run_go_checks(repo_root, &existing, cancel)?;
    }
    if settings.js {
        run_js_checks(repo_root, &existing, cancel)?;
    }
    Ok(())
}

fn run_custom_command(
    repo_root: &Path,
    command: &str,
    cancel: Option<&AtomicBool>,
) -> Result<(), String> {
    let output = run_process(
        repo_root,
        Path::new("/bin/sh"),
        &["-c", command],
        "sh",
        cancel,
    )?;
    if !output.success {
        return Err(format_failure(
            &format!("自定义命令: {command}"),
            &combined_output(&output),
        ));
    }
    Ok(())
}

fn run_rust_checks(
    repo_root: &Path,
    existing: &[&str],
    cancel: Option<&AtomicBool>,
) -> Result<(), String> {
    let manifests = discover_rust_manifests(repo_root, existing);
    for manifest in manifests {
        if is_cancelled(cancel) {
            return Err(CANCELLED_MESSAGE.into());
        }
        let rel = manifest
            .strip_prefix(repo_root)
            .unwrap_or(&manifest)
            .to_string_lossy()
            .into_owned();
        let args = ["fmt", "--manifest-path", rel.as_str(), "--", "--check"];
        let output = run_process(repo_root, Path::new("cargo"), &args, "cargo", cancel)?;
        if !output.success {
            return Err(format_failure(
                &format!("Rust: cargo fmt --manifest-path {rel} -- --check"),
                &combined_output(&output),
            ));
        }
    }
    Ok(())
}

fn run_go_checks(
    repo_root: &Path,
    existing: &[&str],
    cancel: Option<&AtomicBool>,
) -> Result<(), String> {
    if is_cancelled(cancel) {
        return Err(CANCELLED_MESSAGE.into());
    }
    let go_files: BTreeSet<&str> = existing
        .iter()
        .copied()
        .filter(|path| has_extension(path, &["go"]))
        .collect();
    if go_files.is_empty() {
        return Ok(());
    }
    let mut args = vec!["-l"];
    args.extend(go_files.iter().copied());
    let output = run_process(repo_root, Path::new("gofmt"), &args, "gofmt", cancel)?;
    if !output.success {
        return Err(format_failure("Go: gofmt -l", &combined_output(&output)));
    }
    let unformatted: Vec<&str> = output
        .stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if !unformatted.is_empty() {
        let files = unformatted.join("\n");
        let fix_hint = unformatted.join(" ");
        return Err(format_failure(
            "Go: gofmt -l",
            &format!("以下文件未格式化：\n{files}\n\n可运行：gofmt -w {fix_hint}"),
        ));
    }
    Ok(())
}

fn run_js_checks(
    repo_root: &Path,
    existing: &[&str],
    cancel: Option<&AtomicBool>,
) -> Result<(), String> {
    let groups = group_js_files_by_package(repo_root, existing);
    for (pkg_root, files) in groups {
        if is_cancelled(cancel) {
            return Err(CANCELLED_MESSAGE.into());
        }
        let Some((tool, binary)) = detect_local_js_tool(&pkg_root, repo_root) else {
            continue;
        };
        let mut args: Vec<String> = match tool {
            JsTool::Biome => vec!["check".into()],
            JsTool::Prettier => vec!["--check".into()],
            JsTool::Eslint => Vec::new(),
        };
        args.extend(files.iter().cloned());
        let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let output = run_process(&pkg_root, &binary, &arg_refs, tool.binary_name(), cancel)?;
        if !output.success {
            let label = match tool {
                JsTool::Biome => format!("JS/TS ({}): biome check", tool.display_name()),
                JsTool::Prettier => format!("JS/TS ({}): prettier --check", tool.display_name()),
                JsTool::Eslint => format!("JS/TS ({}): eslint", tool.display_name()),
            };
            return Err(format_failure(&label, &combined_output(&output)));
        }
    }
    Ok(())
}

pub fn discover_rust_manifests(repo_root: &Path, paths: &[&str]) -> BTreeSet<PathBuf> {
    let mut manifests = BTreeSet::new();
    for rel in paths {
        if !has_extension(rel, &["rs"]) {
            continue;
        }
        let full = repo_root.join(rel);
        if let Some(manifest) = find_nearest_file(full.parent(), repo_root, "Cargo.toml") {
            manifests.insert(manifest);
        }
    }
    manifests
}

pub fn group_js_files_by_package(
    repo_root: &Path,
    paths: &[&str],
) -> BTreeMap<PathBuf, Vec<String>> {
    const JS_EXTS: &[&str] = &["js", "jsx", "ts", "tsx", "mjs", "cjs", "mts", "cts"];
    let mut groups: BTreeMap<PathBuf, BTreeSet<String>> = BTreeMap::new();
    for rel in paths {
        if !has_extension(rel, JS_EXTS) {
            continue;
        }
        let full = repo_root.join(rel);
        let pkg_root = find_nearest_file(full.parent(), repo_root, "package.json")
            .and_then(|p| p.parent().map(Path::to_path_buf))
            .unwrap_or_else(|| repo_root.to_path_buf());
        let relative = full
            .strip_prefix(&pkg_root)
            .unwrap_or(Path::new(rel))
            .to_string_lossy()
            .into_owned();
        groups.entry(pkg_root).or_default().insert(relative);
    }
    groups
        .into_iter()
        .map(|(root, set)| (root, set.into_iter().collect()))
        .collect()
}

pub fn detect_local_js_tool(pkg_root: &Path, repo_root: &Path) -> Option<(JsTool, PathBuf)> {
    let mut current = Some(pkg_root);
    while let Some(dir) = current {
        let bin_dir = dir.join("node_modules").join(".bin");
        for tool in [JsTool::Biome, JsTool::Prettier, JsTool::Eslint] {
            let candidate = bin_dir.join(tool.binary_name());
            if is_executable(&candidate) {
                return Some((tool, candidate));
            }
        }
        if dir == repo_root {
            break;
        }
        current = dir.parent();
    }
    None
}

fn find_nearest_file(start_dir: Option<&Path>, stop_dir: &Path, filename: &str) -> Option<PathBuf> {
    let mut current = start_dir;
    while let Some(dir) = current {
        let candidate = dir.join(filename);
        if candidate.is_file() {
            return Some(candidate);
        }
        if dir == stop_dir {
            break;
        }
        current = dir.parent();
    }
    None
}

fn has_extension(path: &str, exts: &[&str]) -> bool {
    Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| exts.iter().any(|target| ext.eq_ignore_ascii_case(target)))
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

pub fn enriched_path() -> OsString {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|paths| std::env::split_paths(&paths).collect())
        .unwrap_or_default();
    let mut push_unique = |dir: PathBuf| {
        if !dirs.contains(&dir) {
            dirs.push(dir);
        }
    };
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        for sub in [
            ".cargo/bin",
            "go/bin",
            ".volta/bin",
            ".fnm/current/bin",
            ".npm-global/bin",
            ".local/bin",
        ] {
            push_unique(home.join(sub));
        }
    }
    for system in [
        "/opt/homebrew/bin",
        "/usr/local/go/bin",
        "/usr/local/bin",
        "/usr/bin",
        "/bin",
    ] {
        push_unique(PathBuf::from(system));
    }
    std::env::join_paths(dirs).unwrap_or_else(|_| std::env::var_os("PATH").unwrap_or_default())
}

fn run_process(
    cwd: &Path,
    program: &Path,
    args: &[&str],
    display_name: &str,
    cancel: Option<&AtomicBool>,
) -> Result<CommandOutput, String> {
    if is_cancelled(cancel) {
        return Err(CANCELLED_MESSAGE.into());
    }
    let mut stdout_file = tempfile::tempfile().map_err(|e| e.to_string())?;
    let mut stderr_file = tempfile::tempfile().map_err(|e| e.to_string())?;
    let mut child = Command::new(program)
        .current_dir(cwd)
        .args(args)
        .env("PATH", enriched_path())
        .stdin(Stdio::null())
        .stdout(stdout_file.try_clone().map_err(|e| e.to_string())?)
        .stderr(stderr_file.try_clone().map_err(|e| e.to_string())?)
        .spawn()
        .map_err(|error| {
            if error.kind() == ErrorKind::NotFound {
                format!(
                    "提交前检查失败：未找到 `{display_name}`。请确认已安装对应工具链，或在设置中关闭该语言检查。"
                )
            } else {
                format!("无法执行提交前检查 `{display_name}`：{error}")
            }
        })?;

    let deadline = Instant::now() + Duration::from_secs(TIMEOUT_SECS);
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if is_cancelled(cancel) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(CANCELLED_MESSAGE.into());
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!(
                "提交前检查 `{display_name}` 超时（超过 {TIMEOUT_SECS} 秒）。"
            ));
        }
        thread::sleep(Duration::from_millis(10));
    };

    use std::io::Seek;
    stdout_file.rewind().map_err(|e| e.to_string())?;
    stderr_file.rewind().map_err(|e| e.to_string())?;
    let mut stdout = String::new();
    let mut stderr = String::new();
    stdout_file
        .read_to_string(&mut stdout)
        .map_err(|e| e.to_string())?;
    stderr_file
        .read_to_string(&mut stderr)
        .map_err(|e| e.to_string())?;

    Ok(CommandOutput {
        success: status.success(),
        stdout,
        stderr,
    })
}

fn combined_output(output: &CommandOutput) -> String {
    let stderr = output.stderr.trim();
    let stdout = output.stdout.trim();
    let combined = match (stderr.is_empty(), stdout.is_empty()) {
        (true, true) => String::new(),
        (false, true) => stderr.to_owned(),
        (true, false) => stdout.to_owned(),
        (false, false) => format!("{stderr}\n{stdout}"),
    };
    truncate_chars(&combined, MAX_OUTPUT_CHARS)
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let mut chars = text.chars();
    let head: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{head}\n…（输出已截断）")
    } else {
        head
    }
}

fn format_failure(label: &str, detail: &str) -> String {
    if detail.is_empty() {
        format!("提交前检查未通过（{label}）。")
    } else {
        format!("提交前检查未通过（{label}）：\n{detail}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[cfg(unix)]
    fn write_exec(path: &Path, content: &str) {
        use std::os::unix::fs::PermissionsExt;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, content).unwrap();
        let mut perms = fs::metadata(path).unwrap().permissions();
        perms.set_mode(0o755);
        fs::set_permissions(path, perms).unwrap();
    }

    #[test]
    fn discovers_nearest_cargo_toml_for_nested_rust_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("shared/core/src")).unwrap();
        fs::write(
            root.join("shared/core/Cargo.toml"),
            "[package]\nname=\"core\"\n",
        )
        .unwrap();
        fs::write(root.join("shared/core/src/lib.rs"), "pub fn x() {}\n").unwrap();
        fs::write(root.join("README.md"), "hello").unwrap();

        let manifests = discover_rust_manifests(root, &["shared/core/src/lib.rs", "README.md"]);
        assert_eq!(manifests.len(), 1);
        assert!(manifests.contains(&root.join("shared/core/Cargo.toml")));
    }

    #[test]
    fn detects_local_js_tool_with_biome_prettier_eslint_priority() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let pkg = root.join("packages/web");
        fs::create_dir_all(&pkg).unwrap();

        // None installed -> None
        assert!(detect_local_js_tool(&pkg, root).is_none());

        #[cfg(unix)]
        {
            // Hoisted eslint at repo root
            write_exec(
                &root.join("node_modules/.bin/eslint"),
                "#!/bin/sh\nexit 0\n",
            );
            assert_eq!(
                detect_local_js_tool(&pkg, root).map(|(t, _)| t),
                Some(JsTool::Eslint)
            );

            // Prettier beats eslint
            write_exec(
                &root.join("node_modules/.bin/prettier"),
                "#!/bin/sh\nexit 0\n",
            );
            assert_eq!(
                detect_local_js_tool(&pkg, root).map(|(t, _)| t),
                Some(JsTool::Prettier)
            );

            // Biome beats prettier
            write_exec(&pkg.join("node_modules/.bin/biome"), "#!/bin/sh\nexit 0\n");
            assert_eq!(
                detect_local_js_tool(&pkg, root).map(|(t, _)| t),
                Some(JsTool::Biome)
            );
        }
    }

    #[test]
    fn skips_js_check_when_no_local_tool_installed() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("src/index.ts"), "export const x = 1;\n").unwrap();

        let settings = PreCommitSettings::default();
        assert!(run_for_paths(root, &["src/index.ts".into()], &settings).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn runs_local_js_tool_and_reports_failure() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("package.json"), "{}\n").unwrap();
        fs::write(root.join("src/app.tsx"), "const a=1\n").unwrap();
        write_exec(
            &root.join("node_modules/.bin/prettier"),
            "#!/bin/sh\necho 'src/app.tsx needs formatting' >&2\nexit 1\n",
        );

        let settings = PreCommitSettings::default();
        let err = run_for_paths(root, &["src/app.tsx".into()], &settings).unwrap_err();
        assert!(err.contains("Prettier"));
        assert!(err.contains("src/app.tsx needs formatting"));
    }

    #[cfg(unix)]
    #[test]
    fn custom_repo_command_overrides_auto_detection() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("main.go"), "package main\n").unwrap();

        let mut settings = PreCommitSettings::default();
        settings.set_repo_command(&root.to_string_lossy(), "echo custom-fail >&2 && exit 1");

        let err = run_for_paths(root, &["main.go".into()], &settings).unwrap_err();
        assert!(err.contains("自定义命令"));
        assert!(err.contains("custom-fail"));

        // Disabled skips even custom command
        settings.enabled = false;
        assert!(run_for_paths(root, &["main.go".into()], &settings).is_ok());
    }

    #[test]
    fn rust_cargo_fmt_check_blocks_unformatted_and_allows_formatted() {
        if Command::new("cargo")
            .args(["fmt", "--version"])
            .env("PATH", enriched_path())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_err()
        {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("shared/core/src")).unwrap();
        fs::write(
            root.join("shared/core/Cargo.toml"),
            "[package]\nname = \"core\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        fs::write(
            root.join("shared/core/src/lib.rs"),
            "pub fn   add(a:i32,b:i32)->i32{a+b}\n",
        )
        .unwrap();

        let settings = PreCommitSettings::default();
        let err = run_for_paths(root, &["shared/core/src/lib.rs".into()], &settings).unwrap_err();
        assert!(err.contains("cargo fmt --manifest-path shared/core/Cargo.toml -- --check"));

        fs::write(
            root.join("shared/core/src/lib.rs"),
            "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n",
        )
        .unwrap();
        assert!(run_for_paths(root, &["shared/core/src/lib.rs".into()], &settings).is_ok());
    }

    #[test]
    fn go_gofmt_check_blocks_unformatted_and_allows_formatted() {
        if Command::new("gofmt")
            .arg("-h")
            .env("PATH", enriched_path())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_err()
        {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(
            root.join("main.go"),
            "package main\nfunc main(){println(1)}\n",
        )
        .unwrap();

        let settings = PreCommitSettings::default();
        let err = run_for_paths(root, &["main.go".into()], &settings).unwrap_err();
        assert!(err.contains("Go: gofmt -l"));
        assert!(err.contains("main.go"));

        fs::write(
            root.join("main.go"),
            "package main\n\nfunc main() { println(1) }\n",
        )
        .unwrap();
        assert!(run_for_paths(root, &["main.go".into()], &settings).is_ok());
    }

    #[test]
    fn cancelling_pre_commit_aborts_running_command_promptly() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let mut settings = PreCommitSettings::default();
        settings.set_repo_command(&root.to_string_lossy(), "sleep 10");

        let cancel = std::sync::Arc::new(AtomicBool::new(false));
        let trigger = cancel.clone();
        let started = Instant::now();
        let handle = thread::spawn(move || {
            thread::sleep(Duration::from_millis(80));
            trigger.store(true, Ordering::SeqCst);
        });

        let err = run_for_paths_with_cancel(root, &[], &settings, Some(&cancel)).unwrap_err();
        handle.join().unwrap();
        assert_eq!(err, CANCELLED_MESSAGE);
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "cancellation should abort sleep promptly, took {:?}",
            started.elapsed()
        );
    }
}
