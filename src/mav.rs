//! MAV2 pins of attested bodies, plus a registry check of the composed organs.

use crate::hex::sha256_hex;
use manifest_audit_verifier::fs::FsSource;
use manifest_audit_verifier::{parse_manifest, verify, ManifestEntry, Registry, VerifyInput};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Published organs this crate composes, pinned exactly. Fetched 2026-12-31.
pub const ORGAN_SNAPSHOT: &str = "\
# crates.io snapshot of composed organs, fetched 2026-12-31
# https://crates.io/api/v1/crates/<name>
honest-core 0.1.2
lean-trust-scan 0.1.6
manifest-audit-verifier 0.1.1
receipt-ledger 0.1.0
weight-journal 0.1.2
";

/// Deterministic generated_ms for fixture manifests.
pub const GENERATED_MS: u64 = 1_767_225_600_000;

/// Schema ids for attested bodies.
pub fn schema_for(path: &str) -> &'static str {
    match path {
        "scan.json" => "lean-trust-scan/scan/v1",
        "job.mtr1" => "megatheorem-receipt/job/v1",
        "yaml.txt" => "megatheorem-receipt/yaml/v1",
        "partition.txt" => "megatheorem-receipt/partition/v1",
        "receipt.txt" => "megatheorem-receipt/receipt/v1",
        "ledger.txt" => "megatheorem-receipt/ledger/v1",
        "tree.txt" => "megatheorem-receipt/tree/v1",
        "limits.txt" => "megatheorem-receipt/limits/v1",
        _ => "megatheorem-receipt/body/v1",
    }
}

/// Crate that produced a body, for the MAV pin.
pub fn producer_for(path: &str) -> (&'static str, &'static str) {
    match path {
        "scan.json" => ("lean-trust-scan", "0.1.6"),
        _ => ("megatheorem-receipt", "0.1.0"),
    }
}

/// Render a MAV2 manifest over `bodies`.
pub fn render_manifest(bodies: &BTreeMap<String, Vec<u8>>) -> String {
    let mut out = String::from("MAV2\n");
    out.push_str("manifest megatheorem-receipt@0.1.0\n");
    out.push_str("schema megatheorem-receipt/manifest/v2\n");
    out.push_str(&format!("generated_ms {GENERATED_MS}\n"));
    for (path, bytes) in bodies {
        let (krate, ver) = producer_for(path);
        out.push_str(&format!(
            "provides {krate}@{ver} artifact {path} sha256 {} schema {}\n",
            sha256_hex(bytes),
            schema_for(path)
        ));
        out.push_str(&format!(
            "requires {krate}@={ver} artifact {path} by megatheorem-receipt@0.1.0\n"
        ));
    }
    out.push_str("declares lean-trust-scan@=0.1.6 artifact scan.json\n");
    out.push_str("declares receipt-ledger@=0.1.0 artifact ledger.txt\n");
    out.push_str("declares manifest-audit-verifier@=0.1.1 artifact job.mtr1\n");
    out.push_str("declares honest-core@=0.1.2 artifact yaml.txt\n");
    out
}

/// Write bodies to `root` so MAV can re-hash them.
pub fn write_bodies(root: &Path, bodies: &BTreeMap<String, Vec<u8>>) -> std::io::Result<()> {
    fs::create_dir_all(root)?;
    for (path, bytes) in bodies {
        let full = root.join(path);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(full, bytes)?;
    }
    Ok(())
}

/// Verify MAV2 pins against bytes on disk.
pub fn verify_manifest(root: &Path, manifest_text: &str) -> Result<(), String> {
    let manifest = parse_manifest(manifest_text).map_err(|e| format!("MAV parse: {e:?}"))?;
    let registry = Registry::parse(ORGAN_SNAPSHOT).map_err(|e| format!("registry: {e:?}"))?;

    let entry = ManifestEntry {
        label: "manifest.mav".into(),
        root: root.to_string_lossy().into_owned(),
        manifest: manifest.clone(),
    };
    let source = FsSource::new();
    let digest_report = verify(&VerifyInput {
        entries: std::slice::from_ref(&entry),
        registry: None,
        source: &source,
    });
    if !digest_report.is_ok() {
        let first = digest_report
            .findings
            .iter()
            .find(|f| f.severity == manifest_audit_verifier::Severity::Error);
        return Err(match first {
            Some(f) => format!(
                "MAV first bad record: {} {} line {}: {}",
                f.code.as_str(),
                f.artifact,
                f.line,
                f.detail
            ),
            None => "MAV digest check failed".into(),
        });
    }

    for (name, ver) in [
        ("lean-trust-scan", "0.1.6"),
        ("receipt-ledger", "0.1.0"),
        ("manifest-audit-verifier", "0.1.1"),
        ("honest-core", "0.1.2"),
        ("weight-journal", "0.1.2"),
    ] {
        let parsed = manifest_audit_verifier::Version::parse(ver)
            .map_err(|e| format!("version {ver}: {e:?}"))?;
        if !registry.has_version(name, &parsed) {
            return Err(format!("organ {name} {ver} missing from registry snapshot"));
        }
    }

    let report = verify(&VerifyInput {
        entries: std::slice::from_ref(&entry),
        registry: Some(&registry),
        source: &source,
    });
    for f in &report.findings {
        if f.severity != manifest_audit_verifier::Severity::Error {
            continue;
        }
        match f.code {
            manifest_audit_verifier::FindingCode::VersionNotPublished
                if f.crate_name == "megatheorem-receipt" => {}
            _ => {
                return Err(format!(
                    "MAV first bad record: {} {} line {}: {}",
                    f.code.as_str(),
                    f.artifact,
                    f.line,
                    f.detail
                ));
            }
        }
    }
    Ok(())
}
