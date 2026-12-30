// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FIRST_STRIKE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OpponentEntryTapped(CREATURE_KIND),
            StaticAbilityFragment::OpponentNonbasicLandsEnterTapped,
        ],
    }],
    ..CardRules::EMPTY
};
