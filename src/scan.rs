//! Hazard scan through lean-trust-scan 0.1.6. A clean scan is not soundness.

use lean_trust_scan::{scan_source_named, HazardKind, ScanOptions, ScanReport};
use std::path::Path;

/// Scan every Lean file already read as `(relpath, source)`.
pub fn scan_sources(files: &[(String, String)]) -> ScanReport {
    let opts = ScanOptions::default();
    let mut report = ScanReport::default();
    for (name, src) in files {
        report.merge(scan_source_named(src, name, &opts));
    }
    report.finalize();
    report
}

/// Canonical JSON of a scan report.
pub fn scan_json(report: &ScanReport) -> String {
    let mut out = String::new();
    report.write_json(&mut out);
    out.push('\n');
    out
}

/// Count active `sorry` / `sorry_in_instance` / `sorry_ax` findings.
pub fn sorry_findings(report: &ScanReport) -> usize {
    report
        .findings
        .iter()
        .filter(|f| {
            matches!(
                f.hazard,
                HazardKind::Sorry | HazardKind::SorryInInstance | HazardKind::SorryAx
            )
        })
        .count()
}

/// Hazard-scan stage verdict: complete coverage Accepts; incomplete is
/// Inconclusive. Findings are recorded; they do not by themselves Refuse
/// this stage. A later sorry-policy stage Refuses a paper-tree `sorry`.
pub fn scan_verdict(report: &ScanReport) -> honest_core::Verdict {
    if report.coverage_complete() {
        honest_core::Verdict::Accept
    } else {
        honest_core::Verdict::Inconclusive
    }
}

/// Read Lean sources from a work directory.
pub fn read_lean_sources(root: &Path) -> Result<Vec<(String, String)>, String> {
    let files = crate::lean::collect_files(root)?;
    let mut out = Vec::new();
    for (rel, bytes) in files {
        if rel.ends_with(".lean") {
            let src = String::from_utf8(bytes).map_err(|_| format!("{rel}: not UTF-8"))?;
            out.push((rel, src));
        }
    }
    Ok(out)
}
