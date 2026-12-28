pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentEntryTapped(0, 1)],
    }],
    extras: &CardExtras {
        opponent_entry_tapped: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
