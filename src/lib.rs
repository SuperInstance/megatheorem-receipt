//! # megatheorem-receipt
//!
//! An axiom-partition receipt for one formal-papers work directory.
//! Each named theorem's lexical footprint is split into the Lean core
//! three, declared PaperLib megatheorems, and undeclared extras.
//! `formalization.yaml` `status.axioms` is recorded beside that scan.
//! When the YAML union lists a megatheorem the named main theorem does
//! not use, the receipt prints both lists.
//!
//! The crate does not judge informal-to-formal faithfulness. It refuses
//! a receipt that reports only "kernel-clean". Live `#print axioms` is
//! CouldNotLook: this crate does not invoke Lean. Riemann-scale replay
//! is CouldNotLook on 15 GiB and is not claimed.
//!
//! `issue()` writes a receipt chain. `verify()` re-derives that chain
//! from the retained bodies. The stored verdict is never trusted.
//!
//! ```rust
//! use megatheorem_receipt::{issue, verify};
//!
//! let certificate = issue().expect("the clean fixture issues");
//! let report = verify(&certificate);
//! assert!(report.accepted());
//! assert!(certificate.receipt_text.contains("partition-core"));
//! assert!(certificate.receipt_text.contains("yaml-axioms"));
//! assert!(!certificate.receipt_text.to_lowercase().contains("informal claim is verified"));
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod chain;
pub mod fold;
pub mod hex;
pub mod issue;
pub mod job;
pub mod lean;
pub mod mav;
pub mod partition;
pub mod receipt;
pub mod scan;
pub mod verify;
pub mod yaml;

pub use honest_core::{Refusal, Verdict};
pub use issue::{issue, issue_named, issue_work, Certificate, Companions, IssueError};
pub use job::{parse_job, Job};
pub use partition::{classify, AxClass, Partition};
pub use verify::{
    request_faithfulness, request_kernel_clean_only, score_receipt_text, verify, Report,
};
pub use yaml::{parse_status_axioms, YamlAxioms};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
