//! Lexical scan of Lean sources in one work directory.
//!
//! Uses the lean-trust-scan lexer so comments and strings stay opaque.
//! This is not a kernel `#print axioms` footprint.

use lean_trust_scan::{lex, TokenKind};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const COMMANDS: &[&str] = &[
    "theorem",
    "lemma",
    "def",
    "axiom",
    "opaque",
    "example",
    "structure",
    "class",
    "inductive",
    "abbrev",
    "namespace",
    "section",
    "end",
    "variable",
    "universe",
    "mutual",
    "macro",
    "elab",
    "syntax",
    "instance",
];

const MODIFIERS: &[&str] = &[
    "private",
    "protected",
    "noncomputable",
    "scoped",
    "local",
    "partial",
    "unsafe",
    "nonrec",
    "meta",
    "public",
];

/// One declaration found in the paper tree.
#[derive(Clone, Debug)]
pub struct Decl {
    /// File path relative to the work root, `/` separators.
    pub file: String,
    /// Declaration kind: theorem, lemma, def, axiom, ...
    pub kind: String,
    /// Short name as written.
    pub name: String,
    /// True when `@[megatheorem]` or `@[megatheorem_corollary]` precedes it.
    pub megatheorem_tag: bool,
    /// Dotted names and identifiers referenced in the body.
    pub refs: BTreeSet<String>,
    /// True when a `sorry` token appears in the body.
    pub has_sorry: bool,
}

/// Lexical census of one work directory.
#[derive(Clone, Debug, Default)]
pub struct TreeScan {
    /// Declarations in file order.
    pub decls: Vec<Decl>,
    /// Names tagged `@[megatheorem]` or `@[megatheorem_corollary]`.
    pub tagged_megatheorems: BTreeSet<String>,
    /// `axiom` declaration names.
    pub axiom_decls: BTreeSet<String>,
    /// Lean files scanned.
    pub files: Vec<String>,
}

/// Walk `Papers/` (or the work root) for `.lean` files and scan them.
pub fn scan_work_tree(root: &Path) -> Result<TreeScan, String> {
    let mut files = Vec::new();
    collect_lean(root, root, &mut files)?;
    files.sort();
    let mut scan = TreeScan::default();
    for rel in &files {
        let src = fs::read_to_string(root.join(rel)).map_err(|e| format!("{rel}: {e}"))?;
        scan_source(rel, &src, &mut scan);
        scan.files.push(rel.clone());
    }
    Ok(scan)
}

fn collect_lean(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name == ".git" || name == ".lake" || name == "target" {
            continue;
        }
        let meta = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if meta.is_dir() {
            collect_lean(root, &path, out)?;
        } else if meta.is_file() && name.ends_with(".lean") {
            out.push(rel_path(root, &path));
        }
    }
    Ok(())
}

fn rel_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Scan one Lean source into `scan`.
pub fn scan_source_into(file: &str, src: &str, scan: &mut TreeScan) {
    scan_source(file, src, scan);
}

fn scan_source(file: &str, src: &str, scan: &mut TreeScan) {
    let lexed = lex(src);
    let tokens = lexed.tokens;
    let mut i = 0;
    let mut pending_mega = false;
    while i < tokens.len() {
        if is_punct(&tokens[i], '@') && i + 1 < tokens.len() && is_punct(&tokens[i + 1], '[') {
            if let Some((tag, next)) = read_attr(&tokens, i) {
                if tag == "megatheorem" || tag == "megatheorem_corollary" {
                    pending_mega = true;
                }
                i = next;
                continue;
            }
        }
        if tokens[i].kind == TokenKind::Ident && MODIFIERS.contains(&tokens[i].text) {
            i += 1;
            continue;
        }
        if tokens[i].kind == TokenKind::Ident && COMMANDS.contains(&tokens[i].text) {
            let kind = tokens[i].text.to_string();
            i += 1;
            if i >= tokens.len() || tokens[i].kind != TokenKind::Ident {
                pending_mega = false;
                continue;
            }
            let (name, after_name) = read_dotted(&tokens, i);
            i = after_name;
            let body_end = find_next_command(&tokens, i);
            let (refs, has_sorry) = collect_refs(&tokens[i..body_end]);
            if kind == "axiom" {
                scan.axiom_decls.insert(name.clone());
            }
            if pending_mega {
                scan.tagged_megatheorems.insert(name.clone());
            }
            if matches!(
                kind.as_str(),
                "theorem" | "lemma" | "def" | "abbrev" | "axiom"
            ) {
                scan.decls.push(Decl {
                    file: file.to_string(),
                    kind,
                    name,
                    megatheorem_tag: pending_mega,
                    refs,
                    has_sorry,
                });
            }
            pending_mega = false;
            i = body_end;
            continue;
        }
        pending_mega = false;
        i += 1;
    }
}

fn is_punct(tok: &lean_trust_scan::Token<'_>, c: char) -> bool {
    tok.kind == TokenKind::Punct(c)
}

fn read_attr(tokens: &[lean_trust_scan::Token<'_>], start: usize) -> Option<(String, usize)> {
    // @ [ ident ... ]
    let mut i = start + 2;
    if i >= tokens.len() || tokens[i].kind != TokenKind::Ident {
        return None;
    }
    let tag = tokens[i].text.to_string();
    i += 1;
    while i < tokens.len() && !is_punct(&tokens[i], ']') {
        i += 1;
    }
    if i < tokens.len() && is_punct(&tokens[i], ']') {
        Some((tag, i + 1))
    } else {
        None
    }
}

fn read_dotted(tokens: &[lean_trust_scan::Token<'_>], start: usize) -> (String, usize) {
    let mut name = tokens[start].text.to_string();
    let mut i = start + 1;
    while i + 1 < tokens.len()
        && is_punct(&tokens[i], '.')
        && tokens[i + 1].kind == TokenKind::Ident
    {
        name.push('.');
        name.push_str(tokens[i + 1].text);
        i += 2;
    }
    (name, i)
}

fn find_next_command(tokens: &[lean_trust_scan::Token<'_>], start: usize) -> usize {
    let mut i = start;
    while i < tokens.len() {
        if is_punct(&tokens[i], '@') {
            i += 1;
            continue;
        }
        if tokens[i].kind == TokenKind::Ident && MODIFIERS.contains(&tokens[i].text) {
            i += 1;
            continue;
        }
        if tokens[i].kind == TokenKind::Ident && COMMANDS.contains(&tokens[i].text) {
            return i;
        }
        i += 1;
    }
    tokens.len()
}

fn collect_refs(tokens: &[lean_trust_scan::Token<'_>]) -> (BTreeSet<String>, bool) {
    let mut refs = BTreeSet::new();
    let mut has_sorry = false;
    let mut i = 0;
    while i < tokens.len() {
        if tokens[i].kind == TokenKind::Ident {
            if tokens[i].text == "sorry" {
                has_sorry = true;
            }
            let (name, next) = read_dotted(tokens, i);
            refs.insert(tokens[i].text.to_string());
            if name.contains('.') {
                refs.insert(name);
            }
            i = next;
            continue;
        }
        i += 1;
    }
    (refs, has_sorry)
}

/// Find a declaration by short name. Ambiguous names return the first.
pub fn find_decl<'a>(scan: &'a TreeScan, name: &str) -> Option<&'a Decl> {
    scan.decls.iter().find(|d| d.name == name)
}

/// Lexical transitive refs of `name` through paper-local theorem/lemma/def names.
pub fn lexical_closure(scan: &TreeScan, name: &str) -> BTreeSet<String> {
    let local: BTreeMap<&str, &Decl> = scan.decls.iter().map(|d| (d.name.as_str(), d)).collect();
    let mut seen = BTreeSet::new();
    let mut stack = vec![name.to_string()];
    let mut out = BTreeSet::new();
    while let Some(cur) = stack.pop() {
        if !seen.insert(cur.clone()) {
            continue;
        }
        let Some(decl) = local.get(cur.as_str()) else {
            continue;
        };
        if decl.has_sorry {
            out.insert("sorryAx".into());
        }
        for r in &decl.refs {
            out.insert(r.clone());
            let short = r.rsplit('.').next().unwrap_or(r);
            if local.contains_key(short) && short != cur {
                stack.push(short.to_string());
            }
        }
    }
    out
}

/// Collect every regular file under `root` as `(relpath, bytes)`.
pub fn collect_files(root: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut files = Vec::new();
    collect_all(root, root, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

fn collect_all(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let name = entry.file_name();
        let name_s = name.to_string_lossy();
        if name_s == ".git" || name_s == ".lake" || name_s == "target" {
            continue;
        }
        let meta = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if meta.is_dir() {
            collect_all(root, &path, out)?;
        } else if meta.is_file() {
            let bytes = fs::read(&path).map_err(|e| e.to_string())?;
            out.push((rel_path(root, &path), bytes));
        }
    }
    Ok(())
}

/// Fixture / work path helper.
pub fn work_path(rel: &str) -> PathBuf {
    PathBuf::from(rel)
}
