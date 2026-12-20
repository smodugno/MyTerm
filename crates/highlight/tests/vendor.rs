//! Golden fixtures for the vendor rule sets (TERM-015 acceptance 1): every shipped built-in set highlights its
//! transcript as expected, and a line with no alarm/notice word stays plain. The expected role is the loudest span
//! (Error < Warning < Success < Address < Interface < Url < Muted, the table order), so a healthy line says `none`.

use myterm_highlight::{Highlighter, Role, RuleSet};

type VendorSet = fn() -> RuleSet;

const SETS: &[(&str, VendorSet)] = &[
    ("Junos", RuleSet::junos),
    ("FortiOS", RuleSet::fortios),
    ("PAN-OS", RuleSet::pan_os),
    ("Check Point", RuleSet::check_point),
];

fn corpus(name: &str) -> &'static str {
    match name {
        "Junos" => include_str!("corpus/junos.txt"),
        "FortiOS" => include_str!("corpus/fortios.txt"),
        "PAN-OS" => include_str!("corpus/panos.txt"),
        "Check Point" => include_str!("corpus/check_point.txt"),
        other => panic!("no fixture for {other}"),
    }
}

fn expected(label: &str) -> Option<Role> {
    if label == "none" {
        None
    } else {
        Some(Role::parse(label).unwrap_or_else(|| panic!("unknown role label {label:?}")))
    }
}

#[test]
fn vendor_fixtures_highlight_as_expected() {
    for (name, make) in SETS {
        let set = make();
        assert!(!set.is_empty(), "{name}: no rules");
        assert!(
            set.len() <= myterm_highlight::MAX_RULES,
            "{name}: too many rules"
        );
        let highlighter = Highlighter::new(std::iter::once(set));
        for (label, line) in corpus(name)
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| line.split_once('\t').expect("fixture `role<TAB>text`"))
        {
            let mut spans = Vec::new();
            highlighter.spans(line, &mut spans);
            let loudest = spans.iter().map(|s| s.role).min();
            assert_eq!(
                loudest,
                expected(label),
                "{name} fixture mismatch on: {line}"
            );
        }
    }
}
