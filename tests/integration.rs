use std::process::Command;

fn bin() -> String {
    env!("CARGO_BIN_EXE_mathstat").to_string()
}

#[test]
fn empty_stdin_exits_with_error() {
    let output = Command::new(bin())
        .stdin(std::process::Stdio::null())
        .output()
        .expect("run mathstat");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.to_lowercase().contains("empty"),
        "expected empty-input error, got: {stderr}"
    );
}

#[test]
fn single_line_all_stats_equal_value() {
    let output = Command::new("sh")
        .arg("-c")
        .arg(format!("printf '7.5\\n' | {} --json", bin()))
        .output()
        .expect("shell pipe");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let v: serde_json::Value = serde_json::from_str(stdout.trim()).expect("json");
    for key in ["mean", "median", "p50", "p90", "p99"] {
        assert_eq!(v[key].as_f64().unwrap(), 7.5, "key={key}");
    }
}

#[test]
fn five_lines_expected_stats() {
    let output = Command::new("sh")
        .arg("-c")
        .arg(format!("printf '1\\n2\\n3\\n4\\n5\\n' | {} --json", bin()))
        .output()
        .expect("shell pipe");
    assert!(
        output.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&output.stderr)
    );
    let v: serde_json::Value =
        serde_json::from_str(String::from_utf8_lossy(&output.stdout).trim()).expect("json");
    assert!((v["mean"].as_f64().unwrap() - 3.0).abs() < f64::EPSILON);
    assert_eq!(v["median"].as_f64().unwrap(), 3.0);
    assert!(v["p90"].as_f64().unwrap() >= 4.0);
}

#[test]
fn non_numeric_line_exits_with_line_number() {
    let output = Command::new("sh")
        .arg("-c")
        .arg(format!("printf '1\\n2\\nnot-a-number\\n' | {}", bin()))
        .output()
        .expect("shell pipe");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("line 3"),
        "expected line-number error, got: {stderr}"
    );
}
