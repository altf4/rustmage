// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    extras: &CardExtras {
        has_improvise: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
