//! A self-contained model of the framework's merge gate.
//!
//! The real gate runs inside a throwaway Git worktree; this example keeps the
//! same decision rules but takes its inputs as plain data, so it runs anywhere
//! and every rule is covered by a test. Nothing here talks to a model: the
//! gate is deterministic, so the same change always gets the same verdict.

use std::collections::BTreeMap;

/// How much a task card is allowed to change without a person confirming.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Risk {
    Low,
    Medium,
    High,
}

/// One unit of work, written before any agent starts.
#[derive(Clone, Debug)]
pub struct Card {
    pub id: String,
    pub risk: Risk,
    /// Path prefixes this card may change. Anything else is out of scope.
    pub touches: Vec<String>,
}

/// What a worker agent produced, plus the verifier's written verdict.
#[derive(Clone, Debug)]
pub struct Change {
    pub changed_files: Vec<String>,
    /// First line of the verifier's evidence file: `pass` or `fail: <why>`.
    pub verdict: String,
    /// Count of each banned pattern after the change, e.g. `{"unwrap": 3}`.
    pub banned_after: BTreeMap<String, u32>,
}

/// Project-wide policy, kept in version control and edited only by people.
#[derive(Clone, Debug)]
pub struct Policy {
    /// Highest risk the gate may merge on its own at the current trust level.
    pub auto_merge_up_to: Option<Risk>,
    /// Paths that always need a person, whatever the risk.
    pub always_human: Vec<String>,
    /// Banned-pattern counts recorded on main. They may only go down.
    pub ratchet_baseline: BTreeMap<String, u32>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Merge,
    NeedsPerson(Vec<String>),
    Reject(Vec<String>),
}

fn inside(path: &str, prefixes: &[String]) -> bool {
    prefixes.iter().any(|p| {
        let p = p.trim_end_matches('/');
        !p.is_empty() && (path == p || path.starts_with(&format!("{p}/")))
    })
}

/// Runs every check and returns one decision. Hard failures reject the change;
/// trust limits only escalate it to a person.
pub fn decide(card: &Card, change: &Change, policy: &Policy) -> Decision {
    let mut failures = Vec::new();

    // 1. The verifier must have written an explicit pass.
    if change.verdict.trim() != "pass" {
        failures.push(format!("verify: {}", change.verdict.trim()));
    }

    // 2. Bounds: every changed file must sit inside the card's declared scope.
    for f in &change.changed_files {
        if !inside(f, &card.touches) {
            failures.push(format!("bounds: {f} is outside {}", card.id));
        }
    }

    // 3. Ratchet: no banned pattern may become more common than on main.
    for (pattern, &after) in &change.banned_after {
        let before = policy.ratchet_baseline.get(pattern).copied().unwrap_or(0);
        if after > before {
            failures.push(format!("ratchet: {pattern} went from {before} to {after}"));
        }
    }

    if !failures.is_empty() {
        return Decision::Reject(failures);
    }

    // 4. Trust: allowed risk and protected paths decide who merges.
    let mut reasons = Vec::new();
    if policy.auto_merge_up_to.is_none_or(|max| card.risk > max) {
        reasons.push(format!("risk {:?} is above the automatic limit", card.risk));
    }
    for f in &change.changed_files {
        if inside(f, &policy.always_human) {
            reasons.push(format!("{f} always needs a person"));
        }
    }
    if reasons.is_empty() {
        Decision::Merge
    } else {
        Decision::NeedsPerson(reasons)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card() -> Card {
        Card {
            id: "T-012".into(),
            risk: Risk::Low,
            touches: vec!["src/search/".into(), "tests/search.rs".into()],
        }
    }
    fn policy() -> Policy {
        Policy {
            auto_merge_up_to: Some(Risk::Low),
            always_human: vec!["factory/tools/".into()],
            ratchet_baseline: BTreeMap::from([("unwrap".into(), 3)]),
        }
    }
    fn change(files: &[&str]) -> Change {
        Change {
            changed_files: files.iter().map(|s| s.to_string()).collect(),
            verdict: "pass".into(),
            banned_after: BTreeMap::from([("unwrap".into(), 3)]),
        }
    }

    #[test]
    fn in_scope_verified_change_merges() {
        assert_eq!(
            decide(
                &card(),
                &change(&["src/search/rank.rs", "tests/search.rs"]),
                &policy()
            ),
            Decision::Merge
        );
    }

    #[test]
    fn out_of_scope_file_is_rejected() {
        let d = decide(
            &card(),
            &change(&["src/search/rank.rs", "src/billing/invoice.rs"]),
            &policy(),
        );
        assert_eq!(
            d,
            Decision::Reject(vec![
                "bounds: src/billing/invoice.rs is outside T-012".into()
            ])
        );
    }

    #[test]
    fn prefix_must_match_a_whole_folder() {
        let d = decide(&card(), &change(&["src/search-old/rank.rs"]), &policy());
        assert!(matches!(d, Decision::Reject(_)));
    }

    #[test]
    fn missing_pass_is_rejected() {
        let mut c = change(&["src/search/rank.rs"]);
        c.verdict = "fail: ranking test times out".into();
        assert_eq!(
            decide(&card(), &c, &policy()),
            Decision::Reject(vec!["verify: fail: ranking test times out".into()])
        );
    }

    #[test]
    fn ratchet_blocks_new_banned_patterns_but_allows_fewer() {
        let mut worse = change(&["src/search/rank.rs"]);
        worse.banned_after.insert("unwrap".into(), 4);
        assert!(matches!(
            decide(&card(), &worse, &policy()),
            Decision::Reject(_)
        ));
        let mut better = change(&["src/search/rank.rs"]);
        better.banned_after.insert("unwrap".into(), 1);
        assert_eq!(decide(&card(), &better, &policy()), Decision::Merge);
    }

    #[test]
    fn high_risk_or_protected_path_needs_a_person() {
        let mut c = card();
        c.risk = Risk::High;
        assert!(matches!(
            decide(&c, &change(&["src/search/rank.rs"]), &policy()),
            Decision::NeedsPerson(_)
        ));
        let mut wide = card();
        wide.touches.push("factory/tools/".into());
        assert_eq!(
            decide(&wide, &change(&["factory/tools/gate.rs"]), &policy()),
            Decision::NeedsPerson(vec!["factory/tools/gate.rs always needs a person".into()])
        );
    }

    #[test]
    fn zero_trust_level_merges_nothing_automatically() {
        let mut p = policy();
        p.auto_merge_up_to = None;
        assert!(matches!(
            decide(&card(), &change(&["src/search/rank.rs"]), &p),
            Decision::NeedsPerson(_)
        ));
    }
}
