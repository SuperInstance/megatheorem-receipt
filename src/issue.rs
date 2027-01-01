//! Issue a certificate from one formal-papers work directory.

use crate::chain::{build_ledger, render_ledger, Stage};
use crate::fold::{fold, verdict_label};
use crate::hex::{digest_hex, sha256_hex};
use crate::job::{parse_job, Job};
use crate::lean::{collect_files, scan_work_tree};
use crate::mav::{render_manifest, write_bodies};
use crate::partition::{has_extra, partition_work, render_partition, Partition};
use crate::receipt::{receipt_refused, render_limits, render_receipt};
use crate::scan::{read_lean_sources, scan_json, scan_sources, scan_verdict, sorry_findings};
use crate::yaml::{parse_status_axioms, render_yaml_axioms};
use honest_core::{Refusal, Verdict};
use manifest_audit_verifier::{tree_digest_hex, TreeFile};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Two-number companions printed beside the verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Companions {
    /// Named theorems whose extra list is empty.
    pub theorems_clean_extra: usize,
    /// Named theorems.
    pub theorems_named: usize,
    /// Hazard-scan sorry findings.
    pub sorry_findings: usize,
    /// Lean files scanned.
    pub files_scanned: usize,
    /// YAML megatheorems unused by the main theorem.
    pub yaml_unused_by_main: usize,
    /// YAML megatheorems.
    pub yaml_megatheorems: usize,
}

/// An issued certificate.
#[derive(Clone, Debug)]
pub struct Certificate {
    /// Fixture or work id.
    pub fixture_id: String,
    /// Job text.
    pub job_text: String,
    /// Attested bodies.
    pub bodies: BTreeMap<String, Vec<u8>>,
    /// MAV2 manifest.
    pub manifest: String,
    /// Stored verdict. Verify re-derives; it does not trust this.
    pub stored_verdict: Verdict,
    /// Companions stored at issue.
    pub companions: Companions,
    /// Ledger root hex.
    pub ledger_root: String,
    /// Ledger text.
    pub ledger_text: String,
    /// Receipt text.
    pub receipt_text: String,
}

/// Why issue failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IssueError {
    /// Unknown fixture.
    UnknownFixture(String),
    /// Work directory or job refused.
    Work(String),
}

impl core::fmt::Display for IssueError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnknownFixture(s) => write!(f, "unknown fixture {s}"),
            Self::Work(s) => write!(f, "{s}"),
        }
    }
}

impl std::error::Error for IssueError {}

/// Derived stages plus companions.
pub struct Derived {
    /// Stages in ledger order.
    pub stages: Vec<Stage>,
    /// Folded verdict of required stages.
    pub verdict: Verdict,
    /// Partition.
    pub partition: Partition,
    /// Receipt text.
    pub receipt_text: String,
    /// Companions.
    pub companions: Companions,
}

/// Issue the Clean fixture.
pub fn issue() -> Result<Certificate, IssueError> {
    issue_named("clean")
}

/// Issue a named fixture shipped under `fixtures/`.
pub fn issue_named(name: &str) -> Result<Certificate, IssueError> {
    let root = fixture_root(name).ok_or_else(|| IssueError::UnknownFixture(name.to_string()))?;
    issue_work(&root, name)
}

/// Issue from an arbitrary work directory.
pub fn issue_work(root: &Path, fixture_id: &str) -> Result<Certificate, IssueError> {
    let derived = derive_from_work(root).map_err(IssueError::Work)?;
    let mut bodies = BTreeMap::new();
    for stage in &derived.stages {
        bodies.insert(
            stage_artifact(stage.action_kind).to_string(),
            stage.body.clone(),
        );
    }
    bodies.insert(
        "receipt.txt".into(),
        derived.receipt_text.clone().into_bytes(),
    );

    let files = collect_files(root).map_err(IssueError::Work)?;
    for (rel, bytes) in files {
        if rel == "formalization.yaml"
            || rel == "lean-toolchain"
            || rel == "job.mtr1"
            || rel.ends_with(".lean")
        {
            bodies.insert(rel, bytes);
        }
    }

    let ledger = build_ledger(&derived.stages).map_err(IssueError::Work)?;
    let ledger_text = render_ledger(&ledger);
    bodies.insert("ledger.txt".into(), ledger_text.clone().into_bytes());

    let manifest = render_manifest(&bodies);
    Ok(Certificate {
        fixture_id: fixture_id.to_string(),
        job_text: String::from_utf8(bodies.get("job.mtr1").cloned().unwrap_or_default())
            .unwrap_or_default(),
        bodies,
        manifest,
        stored_verdict: derived.verdict,
        companions: derived.companions,
        ledger_root: digest_hex(&ledger.root()),
        ledger_text,
        receipt_text: derived.receipt_text,
    })
}

fn stage_artifact(kind: &str) -> &'static str {
    match kind {
        "source-tree" => "tree.txt",
        "yaml-axioms" => "yaml.txt",
        "hazard-scan" => "scan.json",
        "decl-scan" => "decls.txt",
        "partition" => "partition.txt",
        "union-compare" => "union.txt",
        "sorry-policy" => "sorry.txt",
        "live-print-axioms" => "limits.txt",
        "verdict" => "verdict.txt",
        "job" => "job.mtr1",
        _ => "body.txt",
    }
}

/// Re-derive stages from a work directory.
pub fn derive_from_work(root: &Path) -> Result<Derived, String> {
    let job_text =
        fs::read_to_string(root.join("job.mtr1")).map_err(|e| format!("job.mtr1: {e}"))?;
    let job = parse_job(&job_text).map_err(|e| e.to_string())?;
    derive_stages(root, &job, &job_text)
}

/// Re-derive stages from retained bodies written back to a work-shaped tree.
pub fn derive_from_bodies(bodies: &BTreeMap<String, Vec<u8>>) -> Result<Derived, String> {
    let job_bytes = bodies
        .get("job.mtr1")
        .ok_or_else(|| "missing job.mtr1".to_string())?;
    let job_text = String::from_utf8(job_bytes.clone()).map_err(|_| "job utf-8".to_string())?;
    let job = parse_job(&job_text).map_err(|e| e.to_string())?;

    let yaml_text = bodies
        .get("formalization.yaml")
        .ok_or_else(|| "missing formalization.yaml body".to_string())?;
    let yaml_text = String::from_utf8(yaml_text.clone()).map_err(|_| "yaml utf-8".to_string())?;
    let pin = bodies
        .get("lean-toolchain")
        .map(|b| String::from_utf8_lossy(b).into_owned())
        .unwrap_or_default();

    let mut lean_files = Vec::new();
    for (path, bytes) in bodies {
        if path.ends_with(".lean") {
            let src = String::from_utf8(bytes.clone()).map_err(|_| format!("{path}: utf-8"))?;
            lean_files.push((path.clone(), src));
        }
    }
    lean_files.sort_by(|a, b| a.0.cmp(&b.0));

    derive_from_parts(&job, &job_text, &yaml_text, &pin, &lean_files, bodies)
}

fn derive_stages(root: &Path, job: &Job, job_text: &str) -> Result<Derived, String> {
    let yaml_text = fs::read_to_string(root.join("formalization.yaml"))
        .map_err(|e| format!("formalization.yaml: {e}"))?;
    let pin = fs::read_to_string(root.join("lean-toolchain")).unwrap_or_default();
    let lean_files = read_lean_sources(root)?;
    let files = collect_files(root)?;
    let mut bodies = BTreeMap::new();
    bodies.insert("job.mtr1".into(), job_text.as_bytes().to_vec());
    bodies.insert("formalization.yaml".into(), yaml_text.as_bytes().to_vec());
    bodies.insert("lean-toolchain".into(), pin.as_bytes().to_vec());
    for (rel, bytes) in &files {
        if rel.ends_with(".lean") {
            bodies.insert(rel.clone(), bytes.clone());
        }
    }
    let _ = scan_work_tree(root)?;
    derive_from_parts(job, job_text, &yaml_text, &pin, &lean_files, &bodies)
}

fn derive_from_parts(
    job: &Job,
    job_text: &str,
    yaml_text: &str,
    pin: &str,
    lean_files: &[(String, String)],
    bodies: &BTreeMap<String, Vec<u8>>,
) -> Result<Derived, String> {
    let yaml = parse_status_axioms(yaml_text).map_err(|e| e.to_string())?;

    // Rebuild a temp-less tree scan from in-memory sources.
    let scan = scan_memory(lean_files);
    let report = scan_sources(lean_files);
    let sorry_n = sorry_findings(&report);
    let files_scanned = lean_files.len();

    let partition = partition_work(&scan, &yaml.axioms, &job.main, &job.theorems)?;

    let tree_files: Vec<TreeFile> = bodies
        .iter()
        .filter(|(p, _)| {
            p.as_str() == "formalization.yaml"
                || p.as_str() == "lean-toolchain"
                || p.as_str() == "job.mtr1"
                || p.ends_with(".lean")
        })
        .map(|(p, b)| (p.clone(), crate::hex::sha256(b)))
        .collect();
    let tree_hex = tree_digest_hex(&tree_files);
    let tree_body = format!("MTR-TREE1\nfiles {}\nsha256 {tree_hex}\n", tree_files.len());

    let yaml_body = render_yaml_axioms(&yaml.axioms);
    let scan_body = scan_json(&report);
    let decls_body = render_decls(&scan);
    let part_body = render_partition(&partition);
    let union_body = render_union(&partition);
    let sorry_body = format!(
        "MTR-SORRY1\nsorry-findings {sorry_n}/{files_scanned}\ncoverage {}\n",
        if report.coverage_complete() {
            "complete"
        } else {
            "incomplete"
        }
    );
    let limits_body = render_limits(pin);

    let yaml_verdict = Verdict::Accept;
    let tree_verdict = Verdict::Accept;
    let hazard_verdict = scan_verdict(&report);
    let decl_verdict = Verdict::Accept;
    let part_verdict = if has_extra(&partition) {
        Verdict::refuse(Refusal::Evidence)
    } else {
        Verdict::Accept
    };
    // Union-compare Accepts when every YAML megatheorem is printed on the
    // receipt lists. Dropping one is a Refuse, scored at verify of the text.
    let union_verdict = if yaml_union_printed(&partition, &part_body) {
        Verdict::Accept
    } else {
        Verdict::refuse(Refusal::Evidence)
    };
    let sorry_verdict = if sorry_n > 0 {
        Verdict::refuse(Refusal::Evidence)
    } else if !report.coverage_complete() {
        Verdict::Inconclusive
    } else {
        Verdict::Accept
    };
    let live_verdict = Verdict::CouldNotLook;

    let required = [
        tree_verdict,
        yaml_verdict,
        hazard_verdict,
        decl_verdict,
        part_verdict,
        union_verdict,
        sorry_verdict,
    ];
    let folded = fold(&required);

    let receipt_text = render_receipt(&job.work, pin, &partition, sorry_n, files_scanned, folded);
    if let Some(why) = receipt_refused(&receipt_text) {
        return Err(why.to_string());
    }
    if !partition.yaml_unused_by_main.is_empty() && !receipt_text.contains("both-lists") {
        return Err("receipt dropped YAML union lists".into());
    }

    let verdict_body = format!(
        "MTR-VERDICT1\nverdict {}\ntheorems-named {}\nsorry-findings {sorry_n}/{files_scanned}\n",
        verdict_label(folded),
        job.theorems.len()
    );

    let stages = vec![
        Stage {
            action_kind: "job",
            body: job_text.as_bytes().to_vec(),
            verdict: Verdict::Accept,
        },
        Stage {
            action_kind: "source-tree",
            body: tree_body.into_bytes(),
            verdict: tree_verdict,
        },
        Stage {
            action_kind: "yaml-axioms",
            body: yaml_body.into_bytes(),
            verdict: yaml_verdict,
        },
        Stage {
            action_kind: "hazard-scan",
            body: scan_body.into_bytes(),
            verdict: hazard_verdict,
        },
        Stage {
            action_kind: "decl-scan",
            body: decls_body.into_bytes(),
            verdict: decl_verdict,
        },
        Stage {
            action_kind: "partition",
            body: part_body.into_bytes(),
            verdict: part_verdict,
        },
        Stage {
            action_kind: "union-compare",
            body: union_body.into_bytes(),
            verdict: union_verdict,
        },
        Stage {
            action_kind: "sorry-policy",
            body: sorry_body.into_bytes(),
            verdict: sorry_verdict,
        },
        Stage {
            action_kind: "live-print-axioms",
            body: limits_body.into_bytes(),
            verdict: live_verdict,
        },
        Stage {
            action_kind: "verdict",
            body: verdict_body.into_bytes(),
            verdict: folded,
        },
    ];

    let companions = Companions {
        theorems_clean_extra: partition
            .theorems
            .iter()
            .filter(|t| t.extra.is_empty())
            .count(),
        theorems_named: partition.theorems.len(),
        sorry_findings: sorry_n,
        files_scanned,
        yaml_unused_by_main: partition.yaml_unused_by_main.len(),
        yaml_megatheorems: partition.yaml_megatheorems.len(),
    };

    Ok(Derived {
        stages,
        verdict: folded,
        partition,
        receipt_text,
        companions,
    })
}

fn yaml_union_printed(partition: &Partition, part_body: &str) -> bool {
    for m in &partition.yaml_megatheorems {
        if !part_body.contains(m) {
            return false;
        }
    }
    if !partition.yaml_unused_by_main.is_empty() && !part_body.contains("both-lists") {
        return false;
    }
    true
}

fn render_union(p: &Partition) -> String {
    let mut out = String::from("MTR-UNION1\n");
    out.push_str("yaml-megatheorems");
    if p.yaml_megatheorems.is_empty() {
        out.push_str(" -\n");
    } else {
        for a in &p.yaml_megatheorems {
            out.push(' ');
            out.push_str(a);
        }
        out.push('\n');
    }
    out.push_str("main-megatheorems");
    if p.main_megatheorems.is_empty() {
        out.push_str(" -\n");
    } else {
        for a in &p.main_megatheorems {
            out.push(' ');
            out.push_str(a);
        }
        out.push('\n');
    }
    if !p.yaml_unused_by_main.is_empty() {
        out.push_str("both-lists printed\n");
    }
    out
}

fn render_decls(scan: &crate::lean::TreeScan) -> String {
    let mut out = String::from("MTR-DECL1\n");
    out.push_str(&format!("files {}\n", scan.files.len()));
    for name in &scan.tagged_megatheorems {
        out.push_str(&format!("tagged-megatheorem {name}\n"));
    }
    for name in &scan.axiom_decls {
        out.push_str(&format!("axiom-decl {name}\n"));
    }
    for d in &scan.decls {
        out.push_str(&format!("decl {} {} {}\n", d.kind, d.name, d.file));
    }
    out
}

fn scan_memory(lean_files: &[(String, String)]) -> crate::lean::TreeScan {
    // Reuse the file scanner by writing... avoid disk: parse each source
    // through a tiny in-memory path by calling scan_work_tree's internals.
    // scan_source is private; reconstruct via a temp-free duplicate walk.
    let mut scan = crate::lean::TreeScan::default();
    for (rel, src) in lean_files {
        crate::lean::scan_source_into(rel, src, &mut scan);
        scan.files.push(rel.clone());
    }
    scan
}

/// Fixture directory under CARGO_MANIFEST_DIR.
pub fn fixture_root(name: &str) -> Option<PathBuf> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name);
    if root.is_dir() {
        Some(root)
    } else {
        None
    }
}

/// Temp directory for MAV re-hash. Uses TMPDIR. Each call gets a unique
/// directory so parallel verify runs cannot clobber one another.
pub fn temp_root(label: &str) -> std::io::Result<PathBuf> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let mut dir = std::env::temp_dir();
    dir.push(format!(
        "megatheorem-receipt-{}-{}-{}-{}",
        label,
        sha256_hex(label.as_bytes()).get(..8).unwrap_or("00000000"),
        std::process::id(),
        n
    ));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Write certificate bodies for MAV.
pub fn materialize(cert: &Certificate) -> Result<PathBuf, String> {
    let root = temp_root(&cert.fixture_id).map_err(|e| e.to_string())?;
    write_bodies(&root, &cert.bodies).map_err(|e| e.to_string())?;
    fs::write(root.join("manifest.mav"), cert.manifest.as_bytes()).map_err(|e| e.to_string())?;
    Ok(root)
}
