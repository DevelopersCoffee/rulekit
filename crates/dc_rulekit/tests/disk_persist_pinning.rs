//! Pins on-disk persistence behavior shared by [`dc_rulekit::RuleStore`] and
//! [`dc_rulekit::ProposalStore`] (pretty JSON write, parent directory creation).

use dc_rulekit::{
    Condition, ConditionNode, PluginRegistry, ProposalStore, Rule, RuleEvent, RuleSource, RuleStore,
};
use serde_json::json;
use std::fs;

fn always_rule(id: &str) -> Rule {
    let mut rule = Rule::new(id, "Pinning", RuleSource::Static);
    rule.conditions = ConditionNode::all(vec![ConditionNode::leaf(Condition {
        id: "c1".into(),
        plugin: "noop.when.always".into(),
        params: json!({}),
    })]);
    rule
}

struct AlwaysEval;
impl dc_rulekit::ConditionEvaluator for AlwaysEval {
    fn plugin_id(&self) -> &str {
        "noop.when.always"
    }
    fn evaluate(
        &self,
        _params: &serde_json::Value,
        _ctx: &dc_rulekit::EvalContext,
    ) -> dc_rulekit::Result<bool> {
        Ok(true)
    }
}

fn registry_with_always() -> PluginRegistry {
    let mut reg = PluginRegistry::new();
    reg.register_condition(Box::new(AlwaysEval));
    reg
}

#[test]
fn rule_store_persist_creates_nested_parent_dirs_and_writes_pretty_json() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested/deep/rules.json");

    let mut rule = always_rule("demo.app/nested-persist");
    rule.events.push(RuleEvent {
        id: "e1".into(),
        event_type: "demo.then.noop".into(),
        params: json!({ "x": 1 }),
    });

    {
        let mut store = RuleStore::with_file_path(&path);
        store.upsert(rule).unwrap();
    }
    assert!(path.is_file());

    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains('\n'), "expected pretty-printed JSON");
    let loaded: Vec<Rule> = serde_json::from_str(&text).unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].id, "demo.app/nested-persist");
}

#[test]
fn rule_store_load_from_disk_on_missing_file_yields_empty_store() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("does-not-exist-yet.json");
    let store = RuleStore::load_from_disk(&path).unwrap();
    assert!(store.is_empty());
}

#[test]
fn proposal_store_persist_creates_nested_parent_dirs_and_writes_pretty_json() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested/proposals/pending.json");
    let reg = registry_with_always();

    let mut proposals = ProposalStore::with_file_path(&path);
    let rule = always_rule("demo.app/proposal-persist");
    proposals.propose(rule, &reg).unwrap();

    assert!(path.is_file());
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains('\n'), "expected pretty-printed JSON");
    let parsed: Vec<dc_rulekit::RuleProposal> = serde_json::from_str(&text).unwrap();
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].rule.id, "demo.app/proposal-persist");
}

#[test]
fn proposal_store_load_from_disk_on_missing_file_yields_empty_store() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing-proposals.json");
    let store = ProposalStore::load_from_disk(&path).unwrap();
    assert_eq!(
        store.get("any").unwrap_err().to_string(),
        "proposal not found: any"
    );
}
