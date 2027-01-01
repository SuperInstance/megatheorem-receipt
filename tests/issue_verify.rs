//! Issue / verify: stored verdict is never trusted.

use megatheorem_receipt::{issue, issue_named, verify, Refusal, Verdict};

#[test]
fn clean_issues_and_verifies() {
    let cert = issue().unwrap();
    let report = verify(&cert);
    assert!(report.accepted(), "{}", report.detail());
    assert!(report
        .ledger_outcome()
        .unwrap()
        .starts_with("OK-UNANCHORED"));
    let c = report.companions().unwrap();
    assert_eq!(c.theorems_named, 1);
    assert_eq!(c.sorry_findings, 0);
}

#[test]
fn stored_verdict_is_not_trusted() {
    let mut cert = issue().unwrap();
    cert.stored_verdict = Verdict::refuse(Refusal::Evidence);
    let report = verify(&cert);
    assert!(
        matches!(
            report.verdict(),
            Verdict::Refuse {
                why: Refusal::Inconsistent,
                ..
            }
        ),
        "stored Refuse over a clean re-derivation must Refuse Inconsistent, got {:?} {}",
        report.verdict(),
        report.detail()
    );
}

#[test]
fn tampered_receipt_text_is_refused() {
    let mut cert = issue().unwrap();
    cert.receipt_text.push_str("tamper\n");
    cert.bodies
        .insert("receipt.txt".into(), cert.receipt_text.clone().into_bytes());
    let report = verify(&cert);
    assert!(!report.accepted(), "tampered receipt accepted");
}

#[test]
fn real_2407_clean_paper_partitions() {
    let cert = issue_named("real-2407.14091").unwrap();
    let report = verify(&cert);
    assert!(
        report.accepted(),
        "real 2407.14091: {:?} {}",
        report.verdict(),
        report.detail()
    );
    assert!(cert.receipt_text.contains("yaml-axioms"));
    assert!(cert
        .receipt_text
        .contains("live-print-axioms COULD-NOT-LOOK"));
    assert!(cert.receipt_text.contains("riemann-replay COULD-NOT-LOOK"));
    assert!(!cert
        .receipt_text
        .to_ascii_lowercase()
        .contains("informal claim is verified"));
}

#[test]
fn real_2610_slice_prints_both_lists() {
    let cert = issue_named("real-2610.39637-slice").unwrap();
    let report = verify(&cert);
    assert!(
        report.accepted(),
        "real 2610 slice: {:?} {}",
        report.verdict(),
        report.detail()
    );
    assert!(
        cert.receipt_text
            .contains("PaperLib.MeasureTheory.kmrr_exists_folner_progressive_system"),
        "YAML megatheorem missing from receipt"
    );
    assert!(
        cert.receipt_text.contains("both-lists"),
        "main thm_k_main does not use the YAML megatheorem; both lists must print\n{}",
        cert.receipt_text
    );
    let c = report.companions().unwrap();
    assert_eq!(c.theorems_named, 3);
    assert!(c.yaml_unused_by_main >= 1);
}
