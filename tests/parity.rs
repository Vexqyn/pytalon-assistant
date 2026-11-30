//! Replay the recorded session transcripts against the binary.
//!
//! `tests/parity/cases/<name>.in` is the scripted stdin; `<name>.out` is what
//! Pytalon 2.3 (the Python implementation) printed for it. Each case runs in a
//! throwaway folder under the system temp directory, with the output normalised
//! for the sandbox path and timestamps, exactly like the porting harness did.
//!
//! `manifest.json` lists the cases that start without a saved learner profile.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

const PROFILE: &str = "{\n  \"display_name\": \"hi\",\n  \"name\": \"hi\",\n  \"profile_complete\": true,\n  \"schema_version\": 1,\n  \"username\": \"\"\n}";

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn cases_dir() -> PathBuf {
    project_root().join("tests").join("parity").join("cases")
}

fn needs_no_profile(name: &str) -> bool {
    let Ok(text) = fs::read_to_string(project_root().join("tests/parity/manifest.json")) else {
        return false;
    };
    let Ok(manifest) = serde_json::from_str::<serde_json::Value>(&text) else {
        return false;
    };
    manifest
        .get("without_profile")
        .and_then(|list| list.as_array())
        .map(|list| list.iter().any(|entry| entry.as_str() == Some(name)))
        .unwrap_or(false)
}

fn build_sandbox(name: &str) -> (PathBuf, PathBuf) {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let index = COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("pytalon-parity-{}-{}", std::process::id(), index));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("Pytalon_Memory").join("store")).expect("sandbox store");
    // The app finds its project folder by walking up from the executable to the
    // nearest Cargo.toml, so the sandbox needs the binary under target/debug.
    fs::copy(project_root().join("Cargo.toml"), dir.join("Cargo.toml")).expect("sandbox manifest");
    let binary_dir = dir.join("target").join("debug");
    fs::create_dir_all(&binary_dir).expect("sandbox target");
    let source = PathBuf::from(env!("CARGO_BIN_EXE_pytalon"));
    let binary = binary_dir.join(source.file_name().expect("binary name"));
    fs::copy(&source, &binary).expect("sandbox binary");
    if !needs_no_profile(name) {
        fs::write(
            dir.join("Pytalon_Memory")
                .join("store")
                .join("learner_profile.json"),
            PROFILE,
        )
        .expect("sandbox profile");
    }
    (dir, binary)
}

fn normalise(text: &str, root: &Path) -> String {
    let mut text = text.replace("\r\n", "\n");
    let mut variants = vec![root.display().to_string()];
    if let Ok(canonical) = fs::canonicalize(root) {
        let canonical = canonical.display().to_string();
        if !variants.contains(&canonical) {
            variants.push(canonical);
        }
    }
    for variant in variants {
        text = text.replace(&variant, "<ROOT>");
        text = text.replace(&variant.replace('\\', "/"), "<ROOT>");
    }
    let date_time = regex::Regex::new(r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}").expect("regex");
    let stamp = regex::Regex::new(r"\d{4}-\d{2}-\d{2}_\d{6}").expect("regex");
    let text = date_time.replace_all(&text, "<TS>").into_owned();
    stamp.replace_all(&text, "<TS>").into_owned()
}

fn case_names() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(cases_dir())
        .expect("cases folder")
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.strip_suffix(".in").map(|stem| stem.to_string())
        })
        .collect();
    names.sort();
    names
}

#[test]
fn recorded_sessions_match() {
    let names = case_names();
    assert!(!names.is_empty(), "no recorded cases in tests/parity/cases");

    let mut failures = Vec::new();
    for name in names {
        let stdin_text = fs::read_to_string(cases_dir().join(format!("{name}.in"))).expect("stdin");
        // Recorded transcripts are already normalised: they carry <ROOT>/<TS>.
        let expected = fs::read_to_string(cases_dir().join(format!("{name}.out")))
            .expect("transcript")
            .replace("\r\n", "\n");

        let (sandbox, binary) = build_sandbox(&name);
        let mut child = Command::new(&binary)
            .current_dir(&sandbox)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn pytalon");
        child
            .stdin
            .take()
            .expect("stdin")
            .write_all(stdin_text.as_bytes())
            .expect("write stdin");
        let output = child.wait_with_output().expect("run pytalon");

        let actual = normalise(&String::from_utf8_lossy(&output.stdout), &sandbox);
        let stderr = normalise(&String::from_utf8_lossy(&output.stderr), &sandbox);
        let stderr = stderr.trim();
        let _ = fs::remove_dir_all(&sandbox);

        if actual == expected && stderr.is_empty() {
            continue;
        }

        let mut report = format!("{name}:");
        if !stderr.is_empty() {
            report.push_str(&format!(
                "\n  stderr: {}",
                stderr.lines().next().unwrap_or_default()
            ));
        }
        let want: Vec<&str> = expected.lines().collect();
        let got: Vec<&str> = actual.lines().collect();
        let mut shown = 0;
        for index in 0..want.len().max(got.len()) {
            let expected_line = want.get(index).copied().unwrap_or("<missing>");
            let actual_line = got.get(index).copied().unwrap_or("<missing>");
            if expected_line != actual_line && shown < 6 {
                report.push_str(&format!(
                    "\n  line {}\n    py: {expected_line:?}\n    rs: {actual_line:?}",
                    index + 1
                ));
                shown += 1;
            }
        }
        failures.push(report);
    }

    assert!(
        failures.is_empty(),
        "{} recorded session(s) differ:\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
}
