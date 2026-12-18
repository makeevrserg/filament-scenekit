use crate::model::FindingSeverity;
use godot::builtin::{GString, VarDictionary};
use godot::classes::Node;
use godot::obj::Gd;
use sk_godot_scriptvalue::util::{VarDictionaryExt, insert_entry};
use std::cmp::Ordering;

pub(crate) fn build_finding(
    severity: FindingSeverity,
    node: &Gd<Node>,
    code: &str,
    message: GString,
    hint: GString,
) -> VarDictionary {
    let mut finding = VarDictionary::new();
    insert_entry(
        &mut finding,
        "severity",
        GString::from(&severity.to_string()),
    );
    insert_entry(&mut finding, "node", node.clone());
    insert_entry(&mut finding, "code", GString::from(code));
    insert_entry(&mut finding, "message", message);
    insert_entry(&mut finding, "hint", hint);
    finding
}

fn compute_severity_rank(finding: &VarDictionary) -> i64 {
    let low = FindingSeverity::Low.to_string();
    let severity = finding.resolve_entry("severity", GString::from(&low));
    let text = severity.stringify().to_string();
    if text == FindingSeverity::High.to_string() {
        return 0;
    }
    if text == FindingSeverity::Med.to_string() {
        return 1;
    }
    2
}

pub(crate) fn compare_findings(left: &VarDictionary, right: &VarDictionary) -> Ordering {
    let left_rank = compute_severity_rank(left);
    let right_rank = compute_severity_rank(right);
    if left_rank != right_rank {
        return left_rank.cmp(&right_rank);
    }
    let left_code = left.resolve_entry("code", GString::new()).stringify();
    let right_code = right.resolve_entry("code", GString::new()).stringify();
    left_code.to_string().cmp(&right_code.to_string())
}
