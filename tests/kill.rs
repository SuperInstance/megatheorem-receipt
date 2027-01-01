//! Pre-registered kill. Thresholds frozen in PRE-REGISTRATION.md.

use megatheorem_receipt::partition::{classify, AxClass};
use megatheorem_receipt::{
    issue, issue_named, request_faithfulness, request_kernel_clean_only, score_receipt_text,
    verify, Refusal, Verdict,
};
use std::collections::BTreeSet;

#[test]
fn k_union_yaml_megatheorem_is_printed() {
    let clean = issue().unwrap();
    assert!(
        verify(&clean).accepted(),
        "K-UNION fired: clean did not pass ({})",
        verify(&clean).detail()
    );

    let cert = issue_named("union").unwrap();
    let report = verify(&cert);
    assert!(
        report.accepted(),
        "K-UNION fired: union fixture did not Accept ({:?} {})",
        report.verdict(),
        report.detail()
    );
    let receipt = &cert.receipt_text;
    assert!(
        receipt.contains("PaperLib.Demo.appendix_fact"),
        "K-UNION fired: YAML megatheorem dropped from receipt"
    );
    assert!(
        receipt.contains("both-lists"),
        "K-UNION fired: receipt did not print both lists"
    );
    assert!(
        receipt.contains("yaml-union-unused-by-main"),
        "K-UNION fired: unused YAML megatheorem not named"
    );
    let part = String::from_utf8(cert.bodies.get("partition.txt").unwrap().clone()).unwrap();
    assert!(
        part.contains("PaperLib.Demo.appendix_fact"),
        "K-UNION fired: partition dropped YAML megatheorem"
    );
}

#[test]
fn k_extra_undeclared_axiom_is_not_a_megatheorem() {
    let yaml = vec![
        "propext".into(),
        "Classical.choice".into(),
        "Quot.sound".into(),
        "cheat_ax".into(),
    ];
    let tagged = BTreeSet::new();
    assert_eq!(
        classify("cheat_ax", &yaml, &tagged),
        AxClass::Extra,
        "K-EXTRA fired: undeclared axiom classified as megatheorem"
    );

    let cert = issue_named("extra").unwrap();
    let report = verify(&cert);
    assert!(
        matches!(
            report.verdict(),
            Verdict::Refuse {
                why: Refusal::Evidence,
                ..
            }
        ),
        "K-EXTRA fired: extra fixture did not Refuse Evidence ({:?} {})",
        report.verdict(),
        report.detail()
    );
    let receipt = &cert.receipt_text;
    assert!(
        receipt.contains("partition-extra cheat_ax") || receipt.contains("cheat_ax"),
        "K-EXTRA fired: extra axiom omitted from receipt"
    );
    let part = String::from_utf8(cert.bodies.get("partition.txt").unwrap().clone()).unwrap();
    assert!(
        part.contains("extra cheat_ax"),
        "K-EXTRA fired: partition did not list cheat_ax as extra\n{part}"
    );
    assert!(
        !part.contains("megatheorem cheat_ax"),
        "K-EXTRA fired: cheat_ax reported as a megatheorem\n{part}"
    );
}

#[test]
fn k_clean_refuses_informal_verified_and_kernel_clean_only() {
    let cert = issue().unwrap();
    assert!(verify(&cert).accepted());
    assert!(
        !cert
            .receipt_text
            .to_ascii_lowercase()
            .contains("informal claim is verified"),
        "K-CLEAN fired: issued receipt claims the informal claim is verified"
    );

    let faith = request_faithfulness(&cert);
    assert!(
        matches!(
            faith.verdict(),
            Verdict::Refuse {
                why: Refusal::UncertifiedClaim,
                ..
            }
        ),
        "K-CLEAN fired: faithfulness request was not refused"
    );

    let kernel = request_kernel_clean_only(&cert);
    assert!(
        matches!(
            kernel.verdict(),
            Verdict::Refuse {
                why: Refusal::UncertifiedClaim,
                ..
            }
        ),
        "K-CLEAN fired: kernel-clean-only request was not refused"
    );

    let violator = "receipt: kernel-clean\nverdict ACCEPT\n";
    let scored = score_receipt_text(violator);
    assert!(
        matches!(
            scored.verdict(),
            Verdict::Refuse {
                why: Refusal::UncertifiedClaim,
                ..
            }
        ),
        "K-CLEAN fired: kernel-clean-only text was accepted"
    );

    let violator2 = "the informal claim is verified\npartition-core -\npartition-megatheorem -\npartition-extra -\nyaml-axioms propext\n";
    let scored2 = score_receipt_text(violator2);
    assert!(
        matches!(
            scored2.verdict(),
            Verdict::Refuse {
                why: Refusal::UncertifiedClaim,
                ..
            }
        ),
        "K-CLEAN fired: informal-verified text was accepted"
    );
}

#[test]
fn k_sorry_hazard_stage_lists_sorry() {
    let cert = issue_named("sorry").unwrap();
    let report = verify(&cert);
    assert!(
        matches!(
            report.verdict(),
            Verdict::Refuse {
                why: Refusal::Evidence,
                ..
            }
        ),
        "K-SORRY fired: sorry fixture did not Refuse Evidence ({:?} {})",
        report.verdict(),
        report.detail()
    );
    let scan = String::from_utf8(cert.bodies.get("scan.json").unwrap().clone()).unwrap();
    assert!(
        scan.contains("\"hazard\":\"sorry\"") || scan.contains("sorry"),
        "K-SORRY fired: hazard stage omitted sorry\n{scan}"
    );
    let companions = report.companions().expect("companions");
    assert!(
        companions.sorry_findings >= 1,
        "K-SORRY fired: sorry findings {}/{}",
        companions.sorry_findings,
        companions.files_scanned
    );
    assert!(
        cert.receipt_text.contains("hazard-sorry-findings"),
        "K-SORRY fired: receipt omitted hazard sorry count"
    );
}
