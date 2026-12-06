//! Language-aware code formatting for changed files in a repository.
use crate::pre_commit::{JsTool, detect_local_js_tool, discover_rust_manifests, enriched_path};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{ErrorKind, Read, Seek},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

const TIMEOUT_SECS: u64 = 120;
const MAX_OUTPUT_CHARS: usize = 2000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatReport {
    pub formatted_files: usize,
    pub tools_used: Vec<String>,
    pub skipped: Vec<String>,
}

impl FormatReport {
    pub fn summary(&self) -> String {
        if self.formatted_files == 0 {
            if self.skipped.is_empty() {
                return "No formattable files in changes".into();
            }
            return format!("No formatter installed for {}", self.skipped.join(", "));
        }
        let unit = if self.formatted_files == 1 {
            "file"
        } else {
            "files"
        };
        let mut msg = format!(
            "Formatted {} {} ({})",
            self.formatted_files,
            unit,
            self.tools_used.join(", ")
        );
        if !self.skipped.is_empty() {
            msg.push_str(&format!("; skipped {}", self.skipped.join(", ")));
        }
        msg
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CommandOutput {
    success: bool,
    stdout: String,
    stderr: String,
}

pub fn format_paths(repo_root: &Path, paths: &[String]) -> Result<FormatReport, String> {
    let existing: Vec<&str> = paths
        .iter()
        .map(String::as_str)
        .filter(|rel| repo_root.join(rel).is_file())
        .collect();
    if existing.is_empty() {
        return Ok(FormatReport {
            formatted_files: 0,
            tools_used: Vec::new(),
            skipped: Vec::new(),
        });
    }

    let mut report = FormatReport {
        formatted_files: 0,
        tools_used: Vec::new(),
        skipped: Vec::new(),
    };

    format_rust(repo_root, &existing, &mut report)?;
    format_go(repo_root, &existing, &mut report)?;
    format_js_web(repo_root, &existing, &mut report)?;
    format_python(repo_root, &existing, &mut report)?;
    format_c_family(repo_root, &existing, &mut report)?;
    format_swift(repo_root, &existing, &mut report)?;
    format_shell(repo_root, &existing, &mut report)?;
    format_toml(repo_root, &existing, &mut report)?;
    format_simple_lang(
        repo_root,
        &existing,
        &["dart"],
        "Dart",
        &[("dart", &["format"])],
        &mut report,
    )?;
    format_simple_lang(
        repo_root,
        &existing,
        &["zig"],
        "Zig",
        &[("zig", &["fmt"])],
        &mut report,
    )?;
    format_simple_lang(
        repo_root,
        &existing,
        &["lua"],
        "Lua",
        &[("stylua", &[])],
        &mut report,
    )?;
    format_simple_lang(
        repo_root,
        &existing,
        &["kt", "kts"],
        "Kotlin",
        &[("ktfmt", &[]), ("ktlint", &["-F"])],
        &mut report,
    )?;
    format_simple_lang(
        repo_root,
        &existing,
        &["java"],
        "Java",
        &[("google-java-format", &["-i"]), ("clang-format", &["-i"])],
        &mut report,
    )?;
    format_simple_lang(
        repo_root,
        &existing,
        &["nix"],
        "Nix",
        &[("nixfmt", &[]), ("alejandra", &[])],
        &mut report,
    )?;
    format_simple_lang(
        repo_root,
        &existing,
        &["rb"],
        "Ruby",
        &[("rufo", &[]), ("rubocop", &["-A"])],
        &mut report,
    )?;

    Ok(report)
}

fn format_rust(
    repo_root: &Path,
    existing: &[&str],
    report: &mut FormatReport,
) -> Result<(), String> {
    let rs_files: Vec<&str> = existing
        .iter()
        .copied()
        .filter(|path| has_extension(path, &["rs"]))
        .collect();
    if rs_files.is_empty() {
        return Ok(());
    }

    let manifests = discover_rust_manifests(repo_root, &rs_files);
    let mut standalone = Vec::new();
    let mut manifest_file_count = 0usize;
    for rel in &rs_files {
        let full = repo_root.join(rel);
        if find_nearest_file(full.parent(), repo_root, "Cargo.toml").is_some() {
            manifest_file_count += 1;
        } else {
            standalone.push(*rel);
        }
    }

    if !manifests.is_empty() {
        if find_in_path("cargo").is_none() {
            push_unique(&mut report.skipped, "Rust (cargo fmt)".into());
        } else {
            for manifest in &manifests {
                let rel = manifest
                    .strip_prefix(repo_root)
                    .unwrap_or(manifest)
                    .to_string_lossy()
                    .into_owned();
                let args = ["fmt", "--manifest-path", rel.as_str()];
                let output = run_process(repo_root, Path::new("cargo"), &args, "cargo fmt")?;
                if !output.success {
                    return Err(format_failure(
                        &format!("Rust: cargo fmt --manifest-path {rel}"),
                        &combined_output(&output),
                    ));
                }
            }
            report.formatted_files += manifest_file_count;
            push_unique(&mut report.tools_used, "Rust: cargo fmt".into());
        }
    }

    if !standalone.is_empty() {
        if let Some(rustfmt) = find_in_path("rustfmt") {
            let output = run_process(repo_root, &rustfmt, &standalone, "rustfmt")?;
            if !output.success {
                return Err(format_failure("Rust: rustfmt", &combined_output(&output)));
            }
            report.formatted_files += standalone.len();
            push_unique(&mut report.tools_used, "Rust: rustfmt".into());
        } else {
            push_unique(&mut report.skipped, "Rust (rustfmt)".into());
        }
    }

    Ok(())
}

fn format_go(repo_root: &Path, existing: &[&str], report: &mut FormatReport) -> Result<(), String> {
    let go_files: Vec<&str> = existing
        .iter()
        .copied()
        .filter(|path| has_extension(path, &["go"]))
        .collect();
    if go_files.is_empty() {
        return Ok(());
    }
    let Some(gofmt) = find_in_path("gofmt") else {
        push_unique(&mut report.skipped, "Go (gofmt)".into());
        return Ok(());
    };
    let mut args = vec!["-w"];
    args.extend(go_files.iter().copied());
    let output = run_process(repo_root, &gofmt, &args, "gofmt")?;
    if !output.success {
        return Err(format_failure("Go: gofmt -w", &combined_output(&output)));
    }
    report.formatted_files += go_files.len();
    push_unique(&mut report.tools_used, "Go: gofmt".into());
    Ok(())
}

fn format_js_web(
    repo_root: &Path,
    existing: &[&str],
    report: &mut FormatReport,
) -> Result<(), String> {
    const JS_EXTS: &[&str] = &["js", "jsx", "ts", "tsx", "mjs", "cjs", "mts", "cts"];
    const WEB_EXTS: &[&str] = &[
        "json", "jsonc", "css", "scss", "less", "html", "vue", "svelte", "yaml", "yml", "md",
        "graphql",
    ];
    const BIOME_WEB_EXTS: &[&str] = &["json", "jsonc", "css", "graphql"];

    let mut groups: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    for rel in existing {
        if !has_extension(rel, JS_EXTS) && !has_extension(rel, WEB_EXTS) {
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
        groups.entry(pkg_root).or_default().push(relative);
    }

    for (pkg_root, files) in groups {
        let js_count = files.iter().filter(|f| has_extension(f, JS_EXTS)).count();
        let tool_opt = detect_local_js_tool(&pkg_root, repo_root).or_else(|| {
            if let Some(bin) = find_in_path("biome") {
                Some((JsTool::Biome, bin))
            } else if let Some(bin) = find_in_path("prettier") {
                Some((JsTool::Prettier, bin))
            } else {
                None
            }
        });

        let Some((tool, binary)) = tool_opt else {
            if js_count > 0 {
                push_unique(&mut report.skipped, "JS/TS (biome/prettier)".into());
            }
            continue;
        };

        let target_files: Vec<String> = files
            .into_iter()
            .filter(|f| match tool {
                JsTool::Biome => has_extension(f, JS_EXTS) || has_extension(f, BIOME_WEB_EXTS),
                JsTool::Prettier => true,
                JsTool::Eslint => has_extension(f, JS_EXTS),
            })
            .collect();
        if target_files.is_empty() {
            continue;
        }

        let mut args: Vec<String> = match tool {
            JsTool::Biome => vec!["format".into(), "--write".into()],
            JsTool::Prettier => vec!["--write".into()],
            JsTool::Eslint => vec!["--fix".into()],
        };
        args.extend(target_files.iter().cloned());
        let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let output = run_process(&pkg_root, &binary, &arg_refs, tool.binary_name())?;
        if !output.success {
            let label = match tool {
                JsTool::Biome => "JS/TS: biome format --write",
                JsTool::Prettier => "JS/TS: prettier --write",
                JsTool::Eslint => "JS/TS: eslint --fix",
            };
            return Err(format_failure(label, &combined_output(&output)));
        }
        report.formatted_files += target_files.len();
        push_unique(
            &mut report.tools_used,
            format!("JS/TS: {}", tool.display_name()),
        );
    }

    Ok(())
}

fn format_python(
    repo_root: &Path,
    existing: &[&str],
    report: &mut FormatReport,
) -> Result<(), String> {
    let py_files: Vec<&str> = existing
        .iter()
        .copied()
        .filter(|path| has_extension(path, &["py", "pyi"]))
        .collect();
    if py_files.is_empty() {
        return Ok(());
    }

    let candidates: &[(&str, &[&str], &str)] = &[
        ("ruff", &["format"], "Python: ruff"),
        ("black", &[], "Python: black"),
        ("yapf", &["-i"], "Python: yapf"),
        ("autopep8", &["-i"], "Python: autopep8"),
    ];

    for (bin_name, prefix_args, label) in candidates {
        if let Some(binary) = find_python_tool(repo_root, bin_name) {
            let mut args: Vec<&str> = prefix_args.to_vec();
            args.extend(py_files.iter().copied());
            let output = run_process(repo_root, &binary, &args, bin_name)?;
            if !output.success {
                return Err(format_failure(label, &combined_output(&output)));
            }
            report.formatted_files += py_files.len();
            push_unique(&mut report.tools_used, (*label).into());
            return Ok(());
        }
    }

    push_unique(&mut report.skipped, "Python (ruff/black)".into());
    Ok(())
}

fn find_python_tool(repo_root: &Path, bin_name: &str) -> Option<PathBuf> {
    for venv in [".venv/bin", "venv/bin"] {
        let candidate = repo_root.join(venv).join(bin_name);
        if is_executable(&candidate) {
            return Some(candidate);
        }
    }
    find_in_path(bin_name)
}

fn format_c_family(
    repo_root: &Path,
    existing: &[&str],
    report: &mut FormatReport,
) -> Result<(), String> {
    const C_EXTS: &[&str] = &["c", "h", "cc", "cpp", "cxx", "hpp", "hh", "hxx", "m", "mm"];
    format_simple_lang(
        repo_root,
        existing,
        C_EXTS,
        "C/C++/ObjC",
        &[("clang-format", &["-i"])],
        report,
    )
}

fn format_swift(
    repo_root: &Path,
    existing: &[&str],
    report: &mut FormatReport,
) -> Result<(), String> {
    let swift_files: Vec<&str> = existing
        .iter()
        .copied()
        .filter(|path| has_extension(path, &["swift"]))
        .collect();
    if swift_files.is_empty() {
        return Ok(());
    }

    if let Some(bin) = find_in_path("swift-format") {
        let mut args = vec!["-i"];
        args.extend(swift_files.iter().copied());
        let output = run_process(repo_root, &bin, &args, "swift-format")?;
        if !output.success {
            return Err(format_failure(
                "Swift: swift-format -i",
                &combined_output(&output),
            ));
        }
        report.formatted_files += swift_files.len();
        push_unique(&mut report.tools_used, "Swift: swift-format".into());
        return Ok(());
    }
    if let Some(bin) = find_in_path("swiftformat") {
        let output = run_process(repo_root, &bin, &swift_files, "swiftformat")?;
        if !output.success {
            return Err(format_failure(
                "Swift: swiftformat",
                &combined_output(&output),
            ));
        }
        report.formatted_files += swift_files.len();
        push_unique(&mut report.tools_used, "Swift: swiftformat".into());
        return Ok(());
    }

    push_unique(
        &mut report.skipped,
        "Swift (swift-format/swiftformat)".into(),
    );
    Ok(())
}

fn format_shell(
    repo_root: &Path,
    existing: &[&str],
    report: &mut FormatReport,
) -> Result<(), String> {
    format_simple_lang(
        repo_root,
        existing,
        &["sh", "bash", "zsh"],
        "Shell",
        &[("shfmt", &["-w"])],
        report,
    )
}

fn format_toml(
    repo_root: &Path,
    existing: &[&str],
    report: &mut FormatReport,
) -> Result<(), String> {
    let toml_files: Vec<&str> = existing
        .iter()
        .copied()
        .filter(|path| has_extension(path, &["toml"]))
        .collect();
    if toml_files.is_empty() {
        return Ok(());
    }
    // TOML formatting is optional; only run when taplo is installed, without nagging if absent.
    let Some(bin) = find_in_path("taplo") else {
        return Ok(());
    };
    let mut args = vec!["fmt"];
    args.extend(toml_files.iter().copied());
    let output = run_process(repo_root, &bin, &args, "taplo")?;
    if !output.success {
        return Err(format_failure("TOML: taplo fmt", &combined_output(&output)));
    }
    report.formatted_files += toml_files.len();
    push_unique(&mut report.tools_used, "TOML: taplo".into());
    Ok(())
}

fn format_simple_lang(
    repo_root: &Path,
    existing: &[&str],
    exts: &[&str],
    lang_name: &str,
    candidates: &[(&str, &[&str])],
    report: &mut FormatReport,
) -> Result<(), String> {
    let files: BTreeSet<&str> = existing
        .iter()
        .copied()
        .filter(|path| has_extension(path, exts))
        .collect();
    if files.is_empty() {
        return Ok(());
    }
    for (bin_name, prefix_args) in candidates {
        if let Some(binary) = find_in_path(bin_name) {
            let mut args: Vec<&str> = prefix_args.to_vec();
            args.extend(files.iter().copied());
            let output = run_process(repo_root, &binary, &args, bin_name)?;
            if !output.success {
                return Err(format_failure(
                    &format!("{lang_name}: {bin_name}"),
                    &combined_output(&output),
                ));
            }
            report.formatted_files += files.len();
            push_unique(&mut report.tools_used, format!("{lang_name}: {bin_name}"));
            return Ok(());
        }
    }
    let names: Vec<&str> = candidates.iter().map(|(name, _)| *name).collect();
    push_unique(
        &mut report.skipped,
        format!("{lang_name} ({})", names.join("/")),
    );
    Ok(())
}

fn find_in_path(binary: &str) -> Option<PathBuf> {
    let path_var = enriched_path();
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(binary);
        if is_executable(&candidate) {
            return Some(candidate);
        }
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

fn push_unique(list: &mut Vec<String>, item: String) {
    if !list.contains(&item) {
        list.push(item);
    }
}

fn run_process(
    cwd: &Path,
    program: &Path,
    args: &[&str],
    display_name: &str,
) -> Result<CommandOutput, String> {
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
                format!("Format failed: `{display_name}` not found.")
            } else {
                format!("Failed to run formatter `{display_name}`: {error}")
            }
        })?;

    let deadline = Instant::now() + Duration::from_secs(TIMEOUT_SECS);
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            break status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!(
                "Formatter `{display_name}` timed out after {TIMEOUT_SECS}s."
            ));
        }
        thread::sleep(Duration::from_millis(10));
    };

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
        format!("{head}\n… (output truncated)")
    } else {
        head
    }
}

fn format_failure(label: &str, detail: &str) -> String {
    if detail.is_empty() {
        format!("Format failed ({label}).")
    } else {
        format!("Format failed ({label}):\n{detail}")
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
    fn empty_or_unknown_files_returns_no_formattable_summary() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("notes.txt"), "hello\n").unwrap();

        let report = format_paths(root, &["notes.txt".into(), "missing.rs".into()]).unwrap();
        assert_eq!(report.formatted_files, 0);
        assert_eq!(report.summary(), "No formattable files in changes");
    }

    #[cfg(unix)]
    #[test]
    fn formats_js_with_local_prettier_and_reports_summary() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(root.join("package.json"), "{}\n").unwrap();
        fs::write(root.join("src/app.ts"), "const x=1\n").unwrap();
        write_exec(
            &root.join("node_modules/.bin/prettier"),
            "#!/bin/sh\nif [ \"$1\" = \"--write\" ]; then printf 'const x = 1;\\n' > \"$2\"; exit 0; fi\nexit 1\n",
        );

        let report = format_paths(root, &["src/app.ts".into()]).unwrap();
        assert_eq!(report.formatted_files, 1);
        assert_eq!(report.tools_used, vec!["JS/TS: Prettier"]);
        assert_eq!(
            fs::read_to_string(root.join("src/app.ts")).unwrap(),
            "const x = 1;\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn formats_python_with_local_venv_ruff() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("app.py"), "x=1\n").unwrap();
        write_exec(
            &root.join(".venv/bin/ruff"),
            "#!/bin/sh\nif [ \"$1\" = \"format\" ]; then printf 'x = 1\\n' > \"$2\"; exit 0; fi\nexit 1\n",
        );

        let report = format_paths(root, &["app.py".into()]).unwrap();
        assert_eq!(report.formatted_files, 1);
        assert_eq!(report.tools_used, vec!["Python: ruff"]);
        assert_eq!(fs::read_to_string(root.join("app.py")).unwrap(), "x = 1\n");
    }

    #[test]
    fn formats_rust_with_cargo_fmt_when_available() {
        if find_in_path("cargo").is_none() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("src")).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        fs::write(
            root.join("src/lib.rs"),
            "pub fn   add(a:i32,b:i32)->i32{a+b}\n",
        )
        .unwrap();

        let report = format_paths(root, &["src/lib.rs".into()]).unwrap();
        assert_eq!(report.formatted_files, 1);
        assert_eq!(report.tools_used, vec!["Rust: cargo fmt"]);
        assert_eq!(
            fs::read_to_string(root.join("src/lib.rs")).unwrap(),
            "pub fn add(a: i32, b: i32) -> i32 {\n    a + b\n}\n"
        );
    }

    #[test]
    fn formats_go_with_gofmt_when_available() {
        if find_in_path("gofmt").is_none() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(
            root.join("main.go"),
            "package main\nfunc main(){println(1)}\n",
        )
        .unwrap();

        let report = format_paths(root, &["main.go".into()]).unwrap();
        assert_eq!(report.formatted_files, 1);
        assert_eq!(report.tools_used, vec!["Go: gofmt"]);
        assert_eq!(
            fs::read_to_string(root.join("main.go")).unwrap(),
            "package main\n\nfunc main() { println(1) }\n"
        );
    }
}
