//! Partition a lexical footprint into Lean core three, declared megatheorem,
//! and undeclared extra.

use crate::lean::{find_decl, lexical_closure, TreeScan};
use std::collections::BTreeSet;

/// Lean foundational axioms.
pub const CORE_THREE: &[&str] = &["propext", "Classical.choice", "Quot.sound"];

/// One name's class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxClass {
    /// `propext`, `Classical.choice`, or `Quot.sound`.
    Core,
    /// Declared PaperLib megatheorem (YAML public name or `@[megatheorem]`).
    Megatheorem,
    /// Anything else.
    Extra,
}

/// Partition of one theorem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TheoremPartition {
    /// Theorem name.
    pub name: String,
    /// Core-three names that appeared.
    pub core: Vec<String>,
    /// Declared megatheorem names that appeared.
    pub megatheorem: Vec<String>,
    /// Undeclared extras that appeared.
    pub extra: Vec<String>,
}

/// Whole-work partition plus YAML union.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Partition {
    /// YAML `status.axioms`.
    pub yaml_axioms: Vec<String>,
    /// YAML names classified as megatheorems.
    pub yaml_megatheorems: Vec<String>,
    /// Per-theorem partitions.
    pub theorems: Vec<TheoremPartition>,
    /// Main theorem name.
    pub main: String,
    /// YAML megatheorems the main theorem's lexical footprint does not use.
    pub yaml_unused_by_main: Vec<String>,
    /// Main theorem lexical megatheorem list.
    pub main_megatheorems: Vec<String>,
}

/// Classify `name`.
///
/// A name is a declared megatheorem only when it is tagged in the tree or
/// listed in YAML as a `PaperLib.*` public name (or a `.megatheoremAx`
/// backing of such a name). An undeclared axiom is never a megatheorem.
pub fn classify(name: &str, yaml: &[String], tagged: &BTreeSet<String>) -> AxClass {
    if CORE_THREE.contains(&name) {
        return AxClass::Core;
    }
    if tagged.contains(name) {
        return AxClass::Megatheorem;
    }
    if let Some(public) = name.strip_suffix(".megatheoremAx") {
        if tagged.contains(public) || yaml.iter().any(|y| y == public) {
            return AxClass::Megatheorem;
        }
    }
    if yaml.iter().any(|y| y == name) && is_paperlib_megatheorem_name(name) {
        return AxClass::Megatheorem;
    }
    AxClass::Extra
}

/// Formal-papers YAML records megatheorems by public `PaperLib.*` names.
pub fn is_paperlib_megatheorem_name(name: &str) -> bool {
    name.starts_with("PaperLib.") && name != "PaperLib"
}

fn sorted(set: BTreeSet<String>) -> Vec<String> {
    set.into_iter().collect()
}

/// Partition named theorems.
pub fn partition_work(
    scan: &TreeScan,
    yaml: &[String],
    main: &str,
    theorems: &[String],
) -> Result<Partition, String> {
    let yaml_megatheorems: Vec<String> = yaml
        .iter()
        .filter(|a| classify(a, yaml, &scan.tagged_megatheorems) == AxClass::Megatheorem)
        .cloned()
        .collect();

    let mut parts = Vec::new();
    for thm in theorems {
        if find_decl(scan, thm).is_none() {
            return Err(format!("named theorem not found in paper tree: {thm}"));
        }
        let closure = lexical_closure(scan, thm);
        let mut core = BTreeSet::new();
        let mut mega = BTreeSet::new();
        let mut extra = BTreeSet::new();
        for name in &closure {
            match classify(name, yaml, &scan.tagged_megatheorems) {
                AxClass::Core => {
                    core.insert(name.clone());
                }
                AxClass::Megatheorem => {
                    mega.insert(name.clone());
                }
                AxClass::Extra => {
                    if scan.axiom_decls.contains(name)
                        || name == "sorryAx"
                        || yaml.iter().any(|y| y == name)
                    {
                        extra.insert(name.clone());
                    }
                }
            }
        }
        // YAML-listed PaperLib names that appear as a dotted ref.
        for y in yaml {
            if classify(y, yaml, &scan.tagged_megatheorems) == AxClass::Megatheorem
                && (closure.contains(y) || closure.contains(y.rsplit('.').next().unwrap_or(y)))
            {
                mega.insert(y.clone());
            }
        }
        parts.push(TheoremPartition {
            name: thm.clone(),
            core: sorted(core),
            megatheorem: sorted(mega),
            extra: sorted(extra),
        });
    }

    let main_part = parts
        .iter()
        .find(|p| p.name == main)
        .ok_or_else(|| format!("main theorem missing from partition: {main}"))?;
    let main_megatheorems = main_part.megatheorem.clone();
    let yaml_unused_by_main: Vec<String> = yaml_megatheorems
        .iter()
        .filter(|m| !main_megatheorems.iter().any(|u| u == *m))
        .cloned()
        .collect();

    Ok(Partition {
        yaml_axioms: yaml.to_vec(),
        yaml_megatheorems,
        theorems: parts,
        main: main.to_string(),
        yaml_unused_by_main,
        main_megatheorems,
    })
}

/// Canonical partition body. Both YAML and main lists are always printed
/// when the YAML union contains a megatheorem the main theorem does not use.
pub fn render_partition(p: &Partition) -> String {
    let mut out = String::from("MTR-PART1\n");
    out.push_str("policy declared-extra\n");
    out.push_str(&format!("main {}\n", p.main));
    out.push_str("yaml-axioms");
    for a in &p.yaml_axioms {
        out.push(' ');
        out.push_str(a);
    }
    out.push('\n');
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
    for t in &p.theorems {
        out.push_str(&format!("theorem {}\n", t.name));
        out.push_str(&format!("core {}\n", join_or_dash(&t.core)));
        out.push_str(&format!("megatheorem {}\n", join_or_dash(&t.megatheorem)));
        out.push_str(&format!("extra {}\n", join_or_dash(&t.extra)));
    }
    if !p.yaml_unused_by_main.is_empty() {
        out.push_str("yaml-union-unused-by-main");
        for a in &p.yaml_unused_by_main {
            out.push(' ');
            out.push_str(a);
        }
        out.push('\n');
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
        out.push_str("both-lists yaml-megatheorems=");
        out.push_str(&p.yaml_megatheorems.join(","));
        out.push_str(" main-megatheorems=");
        out.push_str(&if p.main_megatheorems.is_empty() {
            "-".into()
        } else {
            p.main_megatheorems.join(",")
        });
        out.push('\n');
    }
    out
}

fn join_or_dash(v: &[String]) -> String {
    if v.is_empty() {
        "-".into()
    } else {
        v.join(" ")
    }
}

/// True when any named theorem has an undeclared extra.
pub fn has_extra(p: &Partition) -> bool {
    p.theorems.iter().any(|t| !t.extra.is_empty())
}

/// True when any extra is classified... used by K-EXTRA tests via classify.
pub fn extras(p: &Partition) -> Vec<String> {
    let mut out = BTreeSet::new();
    for t in &p.theorems {
        for e in &t.extra {
            out.insert(e.clone());
        }
    }
    out.into_iter().collect()
}
