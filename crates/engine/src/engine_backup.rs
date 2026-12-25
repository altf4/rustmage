//! Backup retains the source's printed lower abilities in its stack packet.
use super::*;
use crate::cards::BackupGrants;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BackupSnapshot {
    printed: bool,
    keywords: Keywords,
    frozen: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl BackupSnapshot {
    pub(super) fn new(source: &ObjectView, original_template: bool) -> Self {
        let printed = original_template && source.printed_abilities_available();
        Self {
            printed,
            keywords: if printed {
                source.abilities.as_ref().map_or_else(
                    || source.card.keywords().intersection(source.keywords),
                    |abilities| abilities.printed_keywords,
                )
            } else {
                Keywords::NONE
            },
            frozen: false,
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl SpellView {
    pub(super) fn is_backup(&self) -> bool {
        self.backup.is_some()
    }

    /// A source that departs before announcement contributes its last known
    /// characteristics. A source that departs after it contributes nothing new.
    pub(super) fn remember_pending_backup_source(&mut self, before: &ObjectView) {
        if self.backup.as_ref().is_none_or(|snapshot| snapshot.frozen) {
            return;
        }
        let printed = self.acquired_trigger_definition.is_none()
            && self
                .attachment_trigger
                .as_ref()
                .is_none_or(|grant| !grant.granted)
            && self.source.is_some_and(|source| source.card == before.card)
            && self.source_ability_origin
                == before
                    .temporary_copy
                    .as_ref()
                    .map(|copy| copy.active_origin);
        **self.backup.as_mut().or_rollback("backup") = BackupSnapshot::new(before, printed);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn freeze_backup_abilities(&self, item: &mut SpellView) {
        if !item.is_backup() {
            return;
        }
        let source = item
            .source
            .or_rollback("Backup trigger has a source")
            .object;
        if self.on_battlefield(source.card) && self.object_ref(source.card) == source {
            item.remember_pending_backup_source(&self.object_view(source.card));
        }
        item.backup.as_mut().or_rollback("backup").frozen = true;
    }

    pub(super) fn grant_backup_abilities(&mut self, item: &SpellView, grants: BackupGrants) {
        let snapshot = item
            .backup
            .as_ref()
            .or_rollback("backup grant on a Backup trigger");
        debug_assert!(snapshot.frozen);
        if !snapshot.printed {
            return;
        }
        let Some(recipient) = item.targets.first().and_then(|bound| bound.object) else {
            return;
        };
        let source = item
            .source
            .or_rollback("Backup trigger has a source")
            .object;
        if recipient == source
            || !self.on_battlefield(recipient.card)
            || self.object_ref(recipient.card) != recipient
        {
            return;
        }
        let definition = item.trigger_definition();
        let keywords = grants.keywords.intersection(snapshot.keywords);
        if keywords == Keywords::NONE && grants.triggers.is_empty() && grants.activations.is_empty()
        {
            return;
        }
        // Backup is one continuous effect. Its keyword, triggered and
        // activated abilities share one acquisition timestamp.
        let timestamp = self.next_role_timestamp();
        self.record_keyword_grants_at(
            &[recipient.card],
            source,
            keywords,
            Keywords::NONE,
            timestamp,
            Some(self.state.turn),
        );
        for &ability in grants.triggers {
            let condition = definition.triggers()[usize::from(ability)].condition;
            assert!(
                !condition.is_granted() && condition.event() != TriggerCondition::Backup,
                "Backup grants only other ordinary printed triggers"
            );
            self.record_temporary_trigger(item, ability, recipient, timestamp);
        }
        for &ability in grants.activations {
            self.grant_printed_activation(recipient, definition, ability, timestamp);
        }
    }
}
