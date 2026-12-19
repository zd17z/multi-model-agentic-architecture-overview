//! Runs the merge gate on two synthetic changes: one in scope, one not.

use merge_gate::{decide, Card, Change, Decision, Policy, Risk};
use std::collections::BTreeMap;

fn main() {
    let card = Card {
        id: "T-012".into(),
        risk: Risk::Low,
        touches: vec!["src/search/".into(), "tests/search.rs".into()],
    };
    let policy = Policy {
        auto_merge_up_to: Some(Risk::Low),
        always_human: vec!["factory/tools/".into()],
        ratchet_baseline: BTreeMap::from([("unwrap".into(), 3)]),
    };
    let scenarios = [
        (
            "worker stays inside the card",
            vec!["src/search/rank.rs", "tests/search.rs"],
        ),
        (
            "worker edits a file it was not given",
            vec!["src/search/rank.rs", "src/billing/invoice.rs"],
        ),
    ];
    for (name, files) in scenarios {
        let change = Change {
            changed_files: files.iter().map(|s| s.to_string()).collect(),
            verdict: "pass".into(),
            banned_after: BTreeMap::from([("unwrap".into(), 3)]),
        };
        println!("{} — {name}", card.id);
        match decide(&card, &change, &policy) {
            Decision::Merge => println!("  MERGE\n"),
            Decision::NeedsPerson(why) => println!("  NEEDS A PERSON: {}\n", why.join("; ")),
            Decision::Reject(why) => println!("  REJECT: {}\n", why.join("; ")),
        }
    }
}
