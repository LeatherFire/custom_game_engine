//! UI15 · Önizleme ve uygulama aynı belgeyi ve erişim kurallarını okur.
use super::{rule::Rule, *};

pub(super) struct Preview {
    pub rows: Vec<Member>,
    pub status: Status,
    pub missing_parent: bool,
}

impl Level {
    pub(super) fn rule_preview(&self, rule: &Rule) -> Preview {
        let matches = rule.matches(&self.current.doc);
        let missing_parent = matches.is_none();
        let mut status = Status::default();
        let rows = matches
            .unwrap_or_default()
            .into_iter()
            .map(|i| {
                let row = member(self, i);
                status.count(row);
                row
            })
            .collect();
        Preview {
            rows,
            status,
            missing_parent,
        }
    }

    pub(super) fn apply_rule(&mut self, rule: &Rule, add: bool) -> Option<Preview> {
        if self.simulation
            || self.in_studio()
            || self.distributing()
            || self.reviewing
            || !rule.valid()
        {
            return None;
        }
        let preview = self.rule_preview(rule);
        if preview.status.available != 0 {
            let ids = preview
                .rows
                .iter()
                .filter(|m| m.available())
                .map(|m| self.current.doc.nodes[m.index].id.clone())
                .collect();
            self.apply_members(ids, add);
            self.sets.recalled = true;
        }
        Some(preview)
    }
}
