// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Creature(9, 10),
    keywords: Keywords::FLYING
        .union(Keywords::FIRST_STRIKE)
        .union(Keywords::VIGILANCE)
        .union(Keywords::LIFELINK),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellMinimumManaValue(4)],
    }],
    extras: &CardExtras {
        meld_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
