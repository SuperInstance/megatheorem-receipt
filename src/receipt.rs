//! Human-readable receipt text. The crate emits no faithfulness verdict
//! and refuses a receipt that reports only "kernel-clean".

use crate::fold::verdict_label;
use crate::partition::Partition;
use honest_core::Verdict;

/// Phrases a receipt must never contain.
pub const FORBIDDEN_CLAIMS: &[&str] = &[
    "informal claim is verified",
    "informal claim verified",
    "informal-to-formal faithfulness holds",
];

/// Render the receipt a stranger reads.
pub fn render_receipt(
    work: &str,
    pin: &str,
    partition: &Partition,
    sorry_findings: usize,
    files_scanned: usize,
    verdict: Verdict,
) -> String {
    let mut out = String::from("megatheorem-receipt 0.1.0\n");
    out.push_str("policy declared-extra\n");
    out.push_str(&format!("work {work}\n"));
    out.push_str(&format!("lean-toolchain {pin}"));
    if !pin.ends_with('\n') {
        out.push('\n');
    }
    out.push_str("footprint-kind lexical-scan\n");
    out.push_str("live-print-axioms COULD-NOT-LOOK\n");
    out.push_str("riemann-replay COULD-NOT-LOOK\n");
    out.push_str("faithfulness none\n");
    out.push_str("yaml-axioms");
    for a in &partition.yaml_axioms {
        out.push(' ');
        out.push_str(a);
    }
    out.push('\n');
    out.push_str("yaml-megatheorems");
    if partition.yaml_megatheorems.is_empty() {
        out.push_str(" -\n");
    } else {
        for a in &partition.yaml_megatheorems {
            out.push(' ');
            out.push_str(a);
        }
        out.push('\n');
    }
    for t in &partition.theorems {
        out.push_str(&format!("theorem {}\n", t.name));
        out.push_str("partition-core");
        push_list(&mut out, &t.core);
        out.push_str("partition-megatheorem");
        push_list(&mut out, &t.megatheorem);
        out.push_str("partition-extra");
        push_list(&mut out, &t.extra);
    }
    if !partition.yaml_unused_by_main.is_empty() {
        out.push_str("yaml-union-unused-by-main");
        push_list(&mut out, &partition.yaml_unused_by_main);
        out.push_str("main-megatheorems");
        push_list(&mut out, &partition.main_megatheorems);
        out.push_str("both-lists yaml-megatheorems=");
        out.push_str(&partition.yaml_megatheorems.join(","));
        out.push_str(" main-megatheorems=");
        if partition.main_megatheorems.is_empty() {
            out.push('-');
        } else {
            out.push_str(&partition.main_megatheorems.join(","));
        }
        out.push('\n');
    }
    out.push_str(&format!(
        "hazard-sorry-findings {sorry_findings}/{files_scanned}\n"
    ));
    out.push_str(&format!("verdict {}\n", verdict_label(verdict)));
    out
}

fn push_list(out: &mut String, items: &[String]) {
    if items.is_empty() {
        out.push_str(" -\n");
    } else {
        for a in items {
            out.push(' ');
            out.push_str(a);
        }
        out.push('\n');
    }
}

/// Honest limits body.
pub fn render_limits(pin: &str) -> String {
    let mut out = String::from("MTR-LIMITS1\n");
    out.push_str("live-print-axioms COULD-NOT-LOOK\n");
    out.push_str(&format!(
        "live-print-axioms-reason paper pin {}; this crate does not invoke Lean\n",
        pin.trim()
    ));
    out.push_str("riemann-replay COULD-NOT-LOOK\n");
    out.push_str("riemann-replay-reason local RAM 15 GiB; Riemann-scale replay is not claimed\n");
    out.push_str("faithfulness none\n");
    out
}

/// True when `text` reports only kernel-clean, or claims the informal
/// statement is verified, or omits the partition lists.
pub fn receipt_refused(text: &str) -> Option<&'static str> {
    let lower = text.to_ascii_lowercase();
    for claim in FORBIDDEN_CLAIMS {
        if lower.contains(claim) {
            return Some("receipt text claims the informal statement is verified");
        }
    }
    let has_partition = text.contains("partition-core")
        && text.contains("partition-megatheorem")
        && text.contains("partition-extra")
        && text.contains("yaml-axioms");
    if !has_partition {
        if lower.contains("kernel-clean") {
            return Some("receipt reports only kernel-clean");
        }
        return Some("receipt omits the axiom partition");
    }
    None
}
