//! Fold rule: Refuse dominates Inconclusive dominates CouldNotLook dominates Accept.
//! Optional CouldNotLook stages are recorded and excluded from the fold.

use honest_core::Verdict;

/// Fold required stage verdicts. Refuse wins, then Inconclusive, then CouldNotLook.
pub fn fold(stages: &[Verdict]) -> Verdict {
    let mut saw_inconclusive = false;
    let mut saw_could_not_look = false;
    for v in stages {
        match v {
            Verdict::Refuse { .. } => return *v,
            Verdict::Inconclusive => saw_inconclusive = true,
            Verdict::CouldNotLook => saw_could_not_look = true,
            Verdict::Accept => {}
        }
    }
    if saw_inconclusive {
        Verdict::Inconclusive
    } else if saw_could_not_look {
        Verdict::CouldNotLook
    } else {
        Verdict::Accept
    }
}

/// Stable label for a verdict.
pub fn verdict_label(v: Verdict) -> &'static str {
    v.code()
}
