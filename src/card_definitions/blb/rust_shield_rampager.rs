// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::OFFSPRING_COPY],
    keywords: Keywords::NO_POWER_LE_TWO_BLOCKERS,
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        offspring_copy: Some(Card(5250)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
