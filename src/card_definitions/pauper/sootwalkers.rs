pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesOfColor(1)],
    }],
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(2, &[ChoiceColor::Black, ChoiceColor::Red]),
            ManaCost::with_symbols(2, &[ChoiceColor::Red; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
