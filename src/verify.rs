//! Verify re-derives the receipt. The stored verdict is never trusted.

use crate::chain::{build_ledger, render_ledger};
use crate::fold::verdict_label;
use crate::hex::digest_hex;
use crate::issue::{derive_from_bodies, materialize, Certificate, Companions};
use crate::mav::verify_manifest;
use crate::receipt::receipt_refused;
use honest_core::{Outcome, Refusal, Verdict};

/// Outcome of verifying a certificate.
#[derive(Clone, Debug)]
pub struct Report {
    verdict: Verdict,
    detail: String,
    first_bad: Option<String>,
    companions: Option<Companions>,
    ledger_outcome: Option<String>,
}

impl Report {
    /// Re-derived verdict.
    pub fn verdict(&self) -> Verdict {
        self.verdict
    }

    /// Whether the re-derived verdict is Accept.
    pub fn accepted(&self) -> bool {
        self.verdict.accepted()
    }

    /// Why, in either direction.
    pub fn detail(&self) -> &str {
        &self.detail
    }

    /// First bad record, when verification named one.
    pub fn first_bad(&self) -> Option<&str> {
        self.first_bad.as_deref()
    }

    /// Re-derived companions.
    pub fn companions(&self) -> Option<&Companions> {
        self.companions.as_ref()
    }

    /// Ledger verify line (`OK-UNANCHORED` without an out-of-band anchor).
    pub fn ledger_outcome(&self) -> Option<&str> {
        self.ledger_outcome.as_deref()
    }
}

fn refuse(why: Refusal, detail: String, first_bad: Option<String>) -> Report {
    Report {
        verdict: Verdict::refuse(why),
        detail,
        first_bad,
        companions: None,
        ledger_outcome: None,
    }
}

/// Verify a certificate by re-deriving every stage from retained bodies.
pub fn verify(cert: &Certificate) -> Report {
    if let Some(why) = receipt_refused(&cert.receipt_text) {
        return refuse(
            Refusal::UncertifiedClaim,
            why.into(),
            Some("receipt.txt".into()),
        );
    }

    let root = match materialize(cert) {
        Ok(p) => p,
        Err(e) => return refuse(Refusal::Malformed, e, Some("bodies".into())),
    };
    if let Err(detail) = verify_manifest(&root, &cert.manifest) {
        return Report {
            verdict: Verdict::refuse(Refusal::Malformed),
            detail: detail.clone(),
            first_bad: Some(detail),
            companions: None,
            ledger_outcome: None,
        };
    }

    let derived = match derive_from_bodies(&cert.bodies) {
        Ok(d) => d,
        Err(e) => return refuse(Refusal::Malformed, e, Some("derive".into())),
    };

    let ledger = match build_ledger(&derived.stages) {
        Ok(l) => l,
        Err(e) => return refuse(Refusal::Malformed, e, Some("ledger".into())),
    };
    let ledger_text = render_ledger(&ledger);
    if cert.bodies.get("ledger.txt").map(|b| b.as_slice()) != Some(ledger_text.as_bytes()) {
        return refuse(
            Refusal::Inconsistent,
            "ledger text disagrees with re-derived chain".into(),
            Some("ledger.txt".into()),
        );
    }
    if cert.ledger_root != digest_hex(&ledger.root()) {
        return refuse(
            Refusal::Inconsistent,
            "ledger root disagrees with re-derived chain".into(),
            Some("ledger-root".into()),
        );
    }

    let ledger_outcome = match ledger.verify(None) {
        Ok(Outcome::Unanchored { records }) => format!("OK-UNANCHORED records={records}"),
        Ok(other) => format!("{other:?}"),
        Err(fault) => {
            return Report {
                verdict: Verdict::refuse(Refusal::Malformed),
                detail: format!("ledger verify: {fault}"),
                first_bad: Some(format!("{fault}")),
                companions: None,
                ledger_outcome: None,
            };
        }
    };

    if cert.receipt_text != derived.receipt_text {
        return refuse(
            Refusal::Inconsistent,
            "receipt text disagrees with re-derived partition".into(),
            Some("receipt.txt".into()),
        );
    }

    if cert.stored_verdict != derived.verdict {
        return refuse(
            Refusal::Inconsistent,
            format!(
                "stored verdict {} disagrees with re-derived {}",
                verdict_label(cert.stored_verdict),
                verdict_label(derived.verdict)
            ),
            Some("verdict".into()),
        );
    }

    Report {
        verdict: derived.verdict,
        detail: format!(
            "re-derived {}; theorems extra-clean {}/{}; sorry {}/{}; yaml-unused {}/{}",
            verdict_label(derived.verdict),
            derived.companions.theorems_clean_extra,
            derived.companions.theorems_named,
            derived.companions.sorry_findings,
            derived.companions.files_scanned,
            derived.companions.yaml_unused_by_main,
            derived.companions.yaml_megatheorems
        ),
        first_bad: None,
        companions: Some(derived.companions),
        ledger_outcome: Some(ledger_outcome),
    }
}

/// A request for a faithfulness verdict. Always Refuse `UncertifiedClaim`.
pub fn request_faithfulness(_cert: &Certificate) -> Report {
    refuse(
        Refusal::UncertifiedClaim,
        "this crate emits no faithfulness verdict".into(),
        Some("faithfulness".into()),
    )
}

/// A request for a kernel-clean-only receipt. Always Refuse.
pub fn request_kernel_clean_only(_cert: &Certificate) -> Report {
    refuse(
        Refusal::UncertifiedClaim,
        "this crate refuses a receipt that reports only kernel-clean".into(),
        Some("kernel-clean".into()),
    )
}

/// Score a candidate receipt text. Used by K-CLEAN.
pub fn score_receipt_text(text: &str) -> Report {
    if let Some(why) = receipt_refused(text) {
        return refuse(
            Refusal::UncertifiedClaim,
            why.into(),
            Some("receipt-text".into()),
        );
    }
    Report {
        verdict: Verdict::Accept,
        detail: "receipt text carries the partition".into(),
        first_bad: None,
        companions: None,
        ledger_outcome: None,
    }
}
