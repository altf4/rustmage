pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesOfColor(4)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Green]),
            ManaCost::with_symbols(2, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
