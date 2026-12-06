//! The publish gate of the nightly series (#762): whether a finished run is normal enough to be
//! published without anyone looking at it. Thresholds in `benchmarks/gate.toml`.

use super::{RESULTS, SCENARIOS};
use crate::Result;
use serde_json::Value;
use std::fmt::Write as _;
use std::path::Path;

/// The thresholds of the gate.
struct Limits {
    /// Largest allowed change of a headline against the last published run, in percent.
    band_percent: f64,
    /// Largest allowed spread of repeated runs (their deviation from the median), in percent.
    max_spread_percent: f64,
    /// Per scenario: another band (scenarios whose reference servers scatter more).
    scenario_band: toml::Table,
    /// Errors that are normal: `<scenario>/<server>@<hardware profile>`.
    known_errors: Vec<String>,
}

/// A threshold of the file: a float or a (small) integer.
fn number(v: &toml::Value) -> Option<f64> {
    v.as_float().or_else(|| {
        v.as_integer()
            .and_then(|i| i32::try_from(i).ok())
            .map(f64::from)
    })
}

fn limits(root: &Path) -> Result<Limits> {
    let path = root.join("benchmarks/gate.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let table: toml::Table = text
        .parse()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let num = |key: &str| {
        table
            .get(key)
            .and_then(number)
            .ok_or_else(|| format!("{}: `{key}` (a number) is missing", path.display()))
    };
    Ok(Limits {
        band_percent: num("band_percent")?,
        max_spread_percent: num("max_spread_percent")?,
        scenario_band: table
            .get("band_percent_by_scenario")
            .and_then(toml::Value::as_table)
            .cloned()
            .unwrap_or_default(),
        known_errors: table
            .get("known_errors")
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect(),
    })
}

impl Limits {
    fn band(&self, scenario: &str) -> f64 {
        self.scenario_band
            .get(scenario)
            .and_then(number)
            .unwrap_or(self.band_percent)
    }
}

/// `cargo xtask bench gate <results.json> [--baseline <latest.json>] [--steps <done.txt>]
/// [--present-only]`: checks a finished run against the last published one and prints the
/// verdict; fails when the run is not normal.
pub(super) fn gate(root: &Path, args: &[&str]) -> Result<()> {
    let mut run_path = None;
    let mut baseline_path = root.join(RESULTS).join("latest.json");
    let mut steps_path = None;
    let mut present_only = false;
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match *arg {
            "--baseline" => baseline_path = it.next().ok_or("--baseline needs a file")?.into(),
            "--steps" => steps_path = Some(*it.next().ok_or("--steps needs a file")?),
            "--present-only" => present_only = true,
            file if run_path.is_none() && !file.starts_with("--") => run_path = Some(file),
            _ => return Err(crate::USAGE.to_owned()),
        }
    }
    let run = crate::read_json(Path::new(run_path.ok_or(crate::USAGE)?))?;
    let baseline = crate::read_json(&baseline_path)?;
    let steps = match steps_path {
        Some(p) => std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?,
        None => String::new(),
    };
    let findings = check(&limits(root)?, &run, &baseline, &steps, present_only);
    if findings.is_empty() {
        println!(
            "gate: normal (run {} against the published run {})",
            run["date"].as_str().unwrap_or("?"),
            baseline["date"].as_str().unwrap_or("?"),
        );
        return Ok(());
    }
    let mut text = format!(
        "gate: not normal, run {} not published ({} findings, against the published run {}):\n",
        run["date"].as_str().unwrap_or("?"),
        findings.len(),
        baseline["date"].as_str().unwrap_or("?"),
    );
    for f in &findings {
        let _ = writeln!(text, "- {f}");
    }
    print!("{text}");
    Err(format!("gate: {} findings", findings.len()))
}

/// Everything that makes the run not normal; empty when it is.
fn check(
    limits: &Limits,
    run: &Value,
    baseline: &Value,
    steps: &str,
    present_only: bool,
) -> Vec<String> {
    let mut findings = Vec::new();
    if run["dirty"] == true {
        findings.push("the run was made from a checkout with local changes".to_owned());
    }
    if let (Some(new), Some(old)) = (run["date"].as_str(), baseline["date"].as_str())
        && new <= old
    {
        findings.push(format!(
            "the run ({new}) is not newer than the published one ({old})"
        ));
    }
    // Steps of the series that did not finish (a crash or a timeout of `cargo xtask bench`);
    // the load test is not part of the published results.
    for line in steps.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if let [step, rc, ..] = cols[..]
            && rc != "0"
            && !step.starts_with("loadtest")
        {
            findings.push(format!("step `{step}` exited with {rc}"));
        }
    }
    for scenario in SCENARIOS {
        let name = scenario.name;
        let Some(results) = run["scenarios"][name]["results"].as_object() else {
            if !present_only {
                findings.push(format!("{name}: not in the run"));
            }
            continue;
        };
        for server in scenario.servers {
            let old = &baseline["scenarios"][name]["results"][*server];
            match results.get(*server) {
                Some(r) => result(limits, name, server, r, old, &mut findings),
                None => findings.push(format!("{name}/{server}: not measured")),
            }
        }
    }
    findings
}

/// The findings of one server's result in one scenario.
fn result(
    limits: &Limits,
    name: &str,
    server: &str,
    r: &Value,
    old: &Value,
    findings: &mut Vec<String>,
) {
    let at = format!("{name}/{server}");
    let note = r["note"].as_str().unwrap_or("");
    let status = r["status"].as_str().unwrap_or("?");
    let old_status = old["status"].as_str();
    match status {
        "ok" => {}
        // A capacity scenario's limit (`failed at N players`) or an unsupported command is
        // normal when the published run had the same.
        "failed" | "unsupported" if old_status == Some(status) => {}
        "error"
            if limits.known_errors.contains(&format!(
                "{at}@{}",
                r["limits"]["profile"].as_str().unwrap_or("?")
            )) => {}
        "error" => findings.push(format!("{at}: crashed or timed out ({note})")),
        _ => findings.push(format!(
            "{at}: {status} ({note}), the published run had {}",
            old_status.unwrap_or("no result")
        )),
    }
    if r["load"]["unreliable"] == true {
        findings.push(format!(
            "{at}: host overloaded (load {} per CPU, steal {} %)",
            r["load"]["host_load_per_cpu"], r["load"]["steal_percent"]
        ));
    }
    if let Some(spread) = r["repeats"]["deviation_percent"].as_f64()
        && spread > limits.max_spread_percent
    {
        findings.push(format!(
            "{at}: repeated runs spread {spread} % (limit {} %)",
            limits.max_spread_percent
        ));
    }
    let failed_bots = |r: &Value| -> u64 {
        r["steps"]
            .as_array()
            .map_or(0, |s| s.iter().filter_map(|s| s["failed"].as_u64()).sum())
    };
    if failed_bots(r) > 0 && failed_bots(old) == 0 && status != "failed" {
        findings.push(format!("{at}: {} bot logins failed", failed_bots(r)));
    }
    let new = r["headline"].as_f64();
    match (new, old["headline"].as_f64()) {
        (Some(new), Some(old)) if old != 0.0 => {
            let change = (new - old) / old.abs() * 100.0;
            let band = limits.band(name);
            if change.abs() > band {
                findings.push(format!(
                    "{at}: {old} -> {new} ({change:+.0} %, band ±{band} %): publish by hand with a note"
                ));
            }
        }
        (None, Some(old)) if status == "ok" => {
            findings.push(format!("{at}: no value (published: {old})"));
        }
        _ => {}
    }
}
