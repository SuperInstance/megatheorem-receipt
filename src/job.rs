//! Job file naming the work and the theorems whose footprints are partitioned.

/// Parsed `MTR-JOB1` job.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    /// Work id.
    pub work: String,
    /// Named main theorem.
    pub main: String,
    /// Named theorems, including the main theorem.
    pub theorems: Vec<String>,
}

/// Why a job could not be parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JobError {
    /// Missing `MTR-JOB1` magic.
    BadMagic,
    /// A required field was absent or a line was unknown.
    Malformed(String),
}

impl core::fmt::Display for JobError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::BadMagic => f.write_str("job is not MTR-JOB1"),
            Self::Malformed(s) => write!(f, "job malformed: {s}"),
        }
    }
}

/// Parse a job file.
pub fn parse_job(text: &str) -> Result<Job, JobError> {
    let mut lines = text.lines();
    match lines.next() {
        Some("MTR-JOB1") => {}
        _ => return Err(JobError::BadMagic),
    }
    let mut work = None;
    let mut main = None;
    let mut theorems = Vec::new();
    for raw in lines {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("work ") {
            work = Some(rest.trim().to_string());
            continue;
        }
        if let Some(rest) = line.strip_prefix("main ") {
            main = Some(rest.trim().to_string());
            continue;
        }
        if let Some(rest) = line.strip_prefix("theorem ") {
            theorems.push(rest.trim().to_string());
            continue;
        }
        return Err(JobError::Malformed(line.to_string()));
    }
    let work = work.ok_or_else(|| JobError::Malformed("missing work".into()))?;
    let main = main.ok_or_else(|| JobError::Malformed("missing main".into()))?;
    if !theorems.iter().any(|t| t == &main) {
        theorems.insert(0, main.clone());
    }
    if theorems.is_empty() {
        return Err(JobError::Malformed("no theorems".into()));
    }
    Ok(Job {
        work,
        main,
        theorems,
    })
}

/// Render a canonical job.
pub fn render_job(job: &Job) -> String {
    let mut out = String::from("MTR-JOB1\n");
    out.push_str(&format!("work {}\n", job.work));
    out.push_str(&format!("main {}\n", job.main));
    for t in &job.theorems {
        out.push_str(&format!("theorem {t}\n"));
    }
    out
}
